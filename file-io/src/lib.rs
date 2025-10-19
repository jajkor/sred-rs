use core::fmt;
use std::error::Error;
use std::fmt::Display;
use std::fs::{self, File};
use std::io::prelude::*;
use std::path::Path;
use std::error;

#[derive(Debug)]
pub enum FileError {
    IoError(std::io::Error),
    PathNotFound,
    EmptyFile,
}

impl Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FileError::IoError(e) => write!(f, "IO error: {}", e),
            FileError::EmptyFile => write!(f, "File is empty"),
            FileError::PathNotFound => write!(f, "Error: Path not found"),
        }
    }
}

impl Error for FileError {
    fn source(&self) -> Option<&dyn Error::Error + 'static> {
        match *self {
            FileError::IoError(ref e) => Some(e),
            FileError::EmptyFile => None,
            FileError::PathNotFound => None,
        }
    }
}

pub fn read_file(path: &Path) -> Result<Vec<u8>, FileError> {
    let data = fs::read(path).map_err(FileError::IoError)?;

    if data.is_empty() {
        return Err(FileError::EmptyFile);
    }

    Ok(data)
}

pub fn write_file(text: &[u8], filepath: &Path) -> Result<(), FileError> {
    let mut file = File::create(filepath).map_err(FileError::IoError)?;

    if let Err(e) = file.write_all(text) {
        return Err(FileError::IoError(e));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_read_empty_file_returns_error() {
        let temp_file = NamedTempFile::new().unwrap();

        let result = read_file(temp_file.path());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), FileError::EmptyFile));
    }

    #[test]
    fn test_read_nonempty_file_succeeds() {
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"test data").unwrap();

        let result = read_file(temp_file.path());

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), b"test data");
    }

    #[test]
    fn test_read_nonexistant_file_succeeds() {
        let result = read_file(Path::new("non_existant_file.txt"));

        assert!(result.is_err());
    }

    #[test]
    fn test_write_then_read_roundtrip() {
        let temp_file = NamedTempFile::new().unwrap();
        let test_data = b"test content";

        write_file(test_data, temp_file.path()).unwrap();
        let read_result = read_file(temp_file.path()).unwrap();

        assert_eq!(read_result, test_data);
    }

    #[test]
    fn test_write_empty_file_succeeds() {
        let temp_file = NamedTempFile::new().unwrap();
        let path = temp_file.path();

        let result = write_file(b"", path);
        assert!(result.is_ok());
    }
}
