use csv::Writer;
use serde::{Serialize, de};
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use super::error::FileError;

fn file_to_string(path: &Path) -> Result<String, io::Error> {
    let mut file: File = File::open(path)?;
    let mut content: String = String::new();
    file.read_to_string(&mut content)?;
    Ok(content)
}

pub trait Saveable {
    fn save(&self, path: &Path) -> Result<(), FileError>;
}

pub trait FileHandler {
    fn load_content(&mut self) -> Result<(), FileError>;
}

pub struct BaseFile<'a, T> {
    pub path: &'a Path,
    pub content: Option<String>,
    pub extention: Option<&'a str>,
    pub file: Option<T>,
}

impl<'a, T: Serialize> BaseFile<'a, T> {
    pub fn new(path: &'a Path) -> Self {
        let extention = match path.extension() {
            Some(s) => s.to_str(),
            None => None,
        };

        Self {
            path,
            extention: extention,
            content: None,
            file: None,
        }
    }

    fn is_content_loaded(&mut self) -> Result<&str, FileError> {
        if self.content.is_none() {
            self.load_content()?;
        }

        self.content.as_deref().ok_or(FileError::EmptyContent)
    }
}

impl<'a, T: Serialize> FileHandler for BaseFile<'a, T> {
    fn load_content(&mut self) -> Result<(), FileError> {
        match file_to_string(self.path) {
            Ok(content) => {
                self.content = Some(content);
                return Ok(());
            }
            Err(err) => {
                println!(
                    "Can't load file from {} due to: {}",
                    self.path.display(),
                    err
                );
                return Err(FileError::from(err));
            }
        }
    }
}

pub struct JsonFile<'a, T> {
    base_file: BaseFile<'a, T>,
}

impl<'a, T: de::DeserializeOwned + Serialize> JsonFile<'a, T> {
    pub fn new(path: &'a Path) -> Self {
        Self {
            base_file: BaseFile::<T>::new(path),
        }
    }

    pub fn parse(&mut self) -> Result<(), FileError> {
        if self.base_file.file.is_none() {
            let content = self.base_file.is_content_loaded()?;
            let parsed: T = serde_json::from_str(content)?;
            self.base_file.file = Some(parsed);
        }
        Ok(())
    }
}

impl<'a, T: Serialize> Saveable for JsonFile<'a, T> {
    fn save(&self, path: &Path) -> Result<(), FileError> {
        let mut file: File = File::create(path)?;
        match self.base_file.file.as_ref() {
            Some(data) => {
                serde_json::to_writer_pretty(&mut file, data)?;
                Ok(())
            }
            None => {
                return Err(FileError::Io(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "first load content and parse it",
                )));
            }
        }
    }
}

pub struct CSVFile<'a, T> {
    base_file: BaseFile<'a, Vec<T>>,
}

impl<'a, T: de::DeserializeOwned + Serialize> CSVFile<'a, T> {
    pub fn new(path: &'a Path) -> Self {
        Self {
            base_file: BaseFile::new(path),
        }
    }

    pub fn parse(&mut self) -> Result<(), FileError> {
        if self.base_file.file.is_none() {
            let content = self.base_file.is_content_loaded()?;
            let mut parsed = csv::Reader::from_reader(content.as_bytes());

            let mut entries = Vec::new();
            for result in parsed.deserialize::<T>() {
                match result {
                    Ok(entry) => entries.push(entry),
                    Err(error) => {
                        println!("there was an error during parsing an entry: {}", error)
                    }
                }
            }
            self.base_file.file = Some(entries);
        }
        Ok(())
    }
}

impl<'a, T: Serialize> Saveable for CSVFile<'a, T> {
    fn save(&self, path: &Path) -> Result<(), FileError> {
        let entries = self.base_file.file.as_ref().ok_or_else(|| {
            FileError::Io(io::Error::new(
                io::ErrorKind::InvalidInput,
                "first load content and parse CSV entries",
            ))
        })?;

        let file = File::create(path)?;
        let mut writer = Writer::from_writer(file);

        for entry in entries {
            writer.serialize(entry)?;
        }

        writer.flush()?;
        Ok(())
    }
}

struct _TXTFile<'a, T> {
    base_file: BaseFile<'a, T>,
}
