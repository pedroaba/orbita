//! Explicitly fictional catalog; never loaded during normal startup.
use super::state::{Item, Provider};
pub(super) fn demo_items() -> Vec<Item> {
    [
        (1, "Documentos", None, true, true, 0, "2026-12-09"),
        (2, "Imagens", None, true, false, 0, "2026-12-08"),
        (3, "Projetos", Some(1), true, false, 0, "2026-12-07"),
        (4, "Pasta vazia", None, true, false, 0, "2026-11-29"),
        (5, "Planejamento.pdf", None, false, true, 2_520_000, "2026-12-09"),
        (6, "Orçamento.xlsx", Some(1), false, true, 148_000, "2026-12-08"),
        (7, "Apresentação.pptx", Some(3), false, false, 8_400_000, "2026-12-06"),
        (8, "Notas da semana.txt", None, false, false, 850, "2026-12-08"),
        (9, "Paisagem.png", Some(2), false, true, 4_800_000, "2026-11-30"),
        (10, "Referências com um nome bastante longo para conferir o comportamento da interface e dos detalhes.docx", None, false, false, 248_000, "2026-12-05"),
        (11, "Vídeo de apresentação.mp4", None, false, false, 84_000_000, "2026-12-01"),
        (12, "Código de exemplo.rs", Some(3), false, false, 4200, "2026-12-07"),
        (13, "Anotações — 日本語 e português.txt", None, false, false, 1536, "2026-11-28"),
        (14, "Arquivo.zip", None, false, false, 12_000_000, "2026-11-25"),
    ].into_iter().map(|(id,name,parent,directory,favorite,bytes,modified)| Item {
        id, name: name.into(), provider: Provider::OneDrive, parent, modified: modified.into(), bytes, directory, favorite,
    }).collect()
}
