use std::{fs, io, io::Write, path::PathBuf};

pub(crate) fn read(name: &str) -> io::Result<String> {
    fs::read_to_string(path(name)?)
}

pub(crate) fn write(name: &str, value: &str) -> io::Result<()> {
    let path = path(name)?;
    let directory = path.parent().ok_or(io::ErrorKind::NotFound)?;
    fs::create_dir_all(directory)?;
    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    file.write_all(value.as_bytes())?;
    file.persist(path)?;
    Ok(())
}

fn path(name: &str) -> io::Result<PathBuf> {
    let data = dirs::data_dir().ok_or(io::ErrorKind::NotFound)?;
    Ok(data.join("Orbita").join(name))
}
