use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

fn file_to_string(path: &Path) -> Result<String, io::Error> {
    let mut file: File = File::open(path)?;
    let mut content: String = String::new();
    file.read_to_string(&mut content)?;
    Ok(content)
}

pub trait FileHandler {
    fn load_content(&mut self);
    fn save(&self, path: &Path);
}

struct BaseFile<'a> {
    path: &'a Path,
    content: Option<String>,
    extention: Option<&'a str>,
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
    fn load_content(&mut self) {
        match file_to_string(self.path) {
            Ok(content) => self.content = Some(content),
            Err(err) => {
                println!("Can't load file from {} due to: {}", self.path.display(), err);
            }
        }
    }
    fn save(&self, path: &Path) {
        let mut file: File = match File::create(path) {
            Ok(f) => f,
            Err(err) => {
                println!("Can't save to {} due to {}", path.display(), err);
                return;
            }
        };
        if let Some(cont) = self.content.as_ref() {
            match writeln!(&mut file, "{}", cont) {
                Ok(_) => (),
                Err(error) => println!("Can't save to {} due to {}", path.display(), error),
            };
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

fn main() {
    let mut base: BaseFile<'_> = BaseFile::new(Path::new("src/sample_submission.csv"));
    match base.extention {
        Some(ext) => println!("extension : {}", ext),
        None => println!("file has no extension"),
    };
    base.load_content();
    if let Some(content) = base.content.as_ref() {
        println!("content : \n{}", content)
    }
}
