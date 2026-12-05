use super::*;

#[test]
fn restores_exact_text_after_reopening_the_database() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("clipx/history.db");
    let text = "  Olá 🪐\r\nsegunda linha\n";

    {
        let mut storage = Storage::open(&path).unwrap();

        storage.save_text(text).unwrap();
    }

    let storage = Storage::open(&path).unwrap();

    assert_eq!(storage.load().unwrap(), VecDeque::from([text.to_owned()]));

    let counts: (i64, i64) = storage
        .connection
        .query_row("SELECT char_count, line_count FROM clips", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap();

    assert_eq!(counts, (text.chars().count() as i64, 2));
}

#[test]
fn uses_the_same_sha256_as_clipx_and_ignores_blank_text() {
    let directory = tempfile::tempdir().unwrap();
    let mut storage = Storage::open(&directory.path().join("history.db")).unwrap();

    for text in ["", "  ", "\n\t", "abc", "abc"] {
        storage.save_text(text).unwrap();
    }

    assert_eq!(storage.load().unwrap(), VecDeque::from(["abc".to_owned()]));

    let hash: String = storage
        .connection
        .query_row("SELECT content_hash FROM clips", [], |row| row.get(0))
        .unwrap();

    assert_eq!(
        hash,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn recopying_preserves_identity_pin_and_existing_classification() {
    let directory = tempfile::tempdir().unwrap();
    let mut storage = Storage::open(&directory.path().join("history.db")).unwrap();

    storage.save_text("primeiro").unwrap();
    storage.save_text("segundo").unwrap();

    storage
        .connection
        .execute(
            "UPDATE clips SET is_pinned = 1, type = 'code', language = 'python',
         updated_at = '2000-01-01 00:00:00' WHERE content = 'primeiro'",
            [],
        )
        .unwrap();

    let original: (i64, String) = storage
        .connection
        .query_row(
            "SELECT id, created_at FROM clips WHERE content = 'primeiro'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    storage.save_text("primeiro").unwrap();

    let updated: (i64, String, bool, String, String) = storage.connection.query_row(
        "SELECT id, created_at, is_pinned, type, language FROM clips WHERE content = 'primeiro'", [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
    ).unwrap();

    assert_eq!((updated.0, updated.1), original);
    assert!(updated.2);
    assert_eq!((updated.3.as_str(), updated.4.as_str()), ("code", "python"));
    assert_eq!(storage.load().unwrap()[0], "primeiro");
}

#[test]
fn prunes_only_unpinned_items_and_keeps_pinned_items_first() {
    let directory = tempfile::tempdir().unwrap();
    let mut storage = Storage::open(&directory.path().join("history.db")).unwrap();

    storage.save_text("fixado").unwrap();
    storage
        .connection
        .execute("UPDATE clips SET is_pinned = 1", [])
        .unwrap();

    for index in 0..=MAX_HISTORY {
        storage.save_text(&format!("texto {index}")).unwrap();
    }

    let items = storage.load().unwrap();

    assert_eq!(items.len(), MAX_HISTORY + 1);
    assert_eq!(items[0], "fixado");
    assert_eq!(items[1], "texto 500");
    assert!(!items.iter().any(|text| text == "texto 0"));
}

#[test]
fn migrates_the_original_clipx_schema_without_losing_rows() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("history.db");

    {
        let connection = Connection::open(&path).unwrap();

        connection
            .execute_batch(include_str!("schema.sql"))
            .unwrap();
        connection
            .execute(
                "INSERT INTO clips (content, content_hash, type, char_count, line_count)
             VALUES ('legado', 'hash-legado', 'text', 6, 1)",
                [],
            )
            .unwrap();
    }

    let mut storage = Storage::open(&path).unwrap();

    assert_eq!(storage.load().unwrap()[0], "legado");
    storage.save_text("novo").unwrap();
    drop(storage);

    let storage = Storage::open(&path).unwrap();

    assert_eq!(storage.load().unwrap().len(), 2);
    assert!(
        storage
            .connection
            .prepare("SELECT file_owner FROM clips")
            .is_ok()
    );
}

#[test]
fn a_failed_prune_rolls_back_the_insert() {
    let directory = tempfile::tempdir().unwrap();
    let mut storage = Storage::open(&directory.path().join("history.db")).unwrap();

    for index in 0..MAX_HISTORY {
        storage.save_text(&format!("texto {index}")).unwrap();
    }

    storage
        .connection
        .execute_batch(
            "CREATE TRIGGER reject_prune BEFORE DELETE ON clips
         BEGIN SELECT RAISE(ABORT, 'test failure'); END;",
        )
        .unwrap();

    assert!(storage.save_text("não deve persistir").is_err());

    let items = storage.load().unwrap();

    assert_eq!(items.len(), MAX_HISTORY);
    assert!(!items.iter().any(|text| text == "não deve persistir"));
}

#[test]
fn copying_again_moves_an_unpinned_text_to_the_front_even_in_a_fast_sequence() {
    let directory = tempfile::tempdir().unwrap();
    let mut storage = Storage::open(&directory.path().join("history.db")).unwrap();

    storage.save_text("primeiro").unwrap();
    storage.save_text("segundo").unwrap();
    storage.save_text("primeiro").unwrap();

    assert_eq!(
        storage.load().unwrap(),
        VecDeque::from(["primeiro".to_owned(), "segundo".to_owned()]),
    );
}

#[test]
fn counts_lines_like_python_splitlines() {
    for (text, expected) in [
        ("", 1),
        ("abc", 1),
        ("abc\n", 1),
        ("\n\n", 2),
        ("a\r\nb\r\n", 2),
        ("a\u{0085}b\u{2028}c\u{2029}", 3),
        ("a\u{000b}b\u{000c}c\u{001c}d\u{001d}e\u{001e}f", 6),
    ] {
        assert_eq!(line_count(text), expected, "{text:?}");
    }
}

#[test]
fn pin_delete_and_undo_survive_reopening_the_database() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("history.db");
    let mut storage = Storage::open(&path).unwrap();

    storage.save_text("  texto para restaurar 🪐\n").unwrap();

    let item = storage.load_items().unwrap().remove(0);

    storage.toggle_pin(item.id).unwrap();

    let pinned = storage.load_items().unwrap().remove(0);

    assert!(pinned.is_pinned);
    storage.delete(pinned.id).unwrap();
    assert!(storage.load_items().unwrap().is_empty());
    storage.restore(&pinned).unwrap();
    drop(storage);

    let storage = Storage::open(&path).unwrap();
    let restored = storage.load_items().unwrap().remove(0);

    assert_eq!(restored.id, item.id);
    assert_eq!(restored.content, item.content);
    assert_eq!(restored.created_at, item.created_at);
    assert!(restored.is_pinned);
}

#[test]
fn touching_a_deleted_item_does_not_resurrect_it() {
    let directory = tempfile::tempdir().unwrap();
    let mut storage = Storage::open(&directory.path().join("history.db")).unwrap();

    storage.save_text("removido").unwrap();

    let id = storage.load_items().unwrap()[0].id;

    storage.delete(id).unwrap();
    storage.touch(id).unwrap();

    assert!(storage.load_items().unwrap().is_empty());
}

#[test]
fn undo_does_not_duplicate_text_that_was_copied_again() {
    let directory = tempfile::tempdir().unwrap();
    let mut storage = Storage::open(&directory.path().join("history.db")).unwrap();

    storage.save_text("texto").unwrap();

    let original = storage.load_items().unwrap().remove(0);

    storage.delete(original.id).unwrap();
    storage.save_text("texto").unwrap();
    storage.restore(&original).unwrap();

    assert_eq!(storage.load_items().unwrap().len(), 1);
}
