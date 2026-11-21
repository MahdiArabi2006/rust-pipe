use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

use super::error::FileError;

fn file_to_string(path: &Path) -> Result<String, io::Error> {
    let mut file: File = File::open(path)?;
    let mut content: String = String::new();
    file.read_to_string(&mut content)?;
    Ok(content)
}

pub trait FileHandler {
    fn load_content(&mut self) -> Result<(), io::Error>;
    fn save(&self, path: &Path) -> Result<(), io::Error>;
}

pub struct BaseFile<'a> {
    pub path: &'a Path,
    pub content: Option<String>,
    pub extention: Option<&'a str>,
}

impl<'a> BaseFile<'a> {
    pub fn new(path: &'a Path) -> Self {
        let extention = match path.extension() {
            Some(s) => s.to_str(),
            None => None,
        };

        Self {
            path,
            extention: extention,
            content: None,
        }
    }
}

impl<'a> FileHandler for BaseFile<'a> {
    fn load_content(&mut self) -> Result<(), io::Error> {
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
                return Err(err);
            }
        }
    }
    fn save(&self, path: &Path) -> Result<(), io::Error> {
        let mut file: File = match File::create(path) {
            Ok(f) => f,
            Err(err) => {
                println!("Can't save to {} due to {}", path.display(), err);
                return Err(err);
            }
        };
        if let Some(cont) = self.content.as_ref() {
            match writeln!(&mut file, "{}", cont) {
                Ok(_) => return Ok(()),
                Err(error) => {
                    println!("Can't save to {} due to {}", path.display(), error);
                    return Err(error);
                }
            };
        } else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "there is no content to save",
            ));
        }
    }
}

struct _JsonFile<'a> {
    base_file: BaseFile<'a>,
}

struct _CSVFile<'a> {
    base_file: BaseFile<'a>,
}

struct _TXTFile<'a> {
    base_file: BaseFile<'a>,
}
