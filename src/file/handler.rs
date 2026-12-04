use csv::Writer;
use serde::{Serialize, de};
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use super::error::FileError;
use crate::log::{LogType, logging};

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
    pub data: Option<T>,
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
            data: None,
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
                logging(
                    format!(
                        "Can't load file from {} due to: {}",
                        self.path.display(),
                        err
                    )
                    .as_str(),
                    LogType::ERROR,
                );
                return Err(FileError::from(err));
            }
        }
    }
}

pub struct JsonFile<'a, T> {
    pub base_file: BaseFile<'a, T>,
}

impl<'a, T: de::DeserializeOwned + Serialize> JsonFile<'a, T> {
    pub fn new(path: &'a Path) -> Self {
        Self {
            base_file: BaseFile::<T>::new(path),
        }
    }

    pub fn parse(&mut self) -> Result<(), FileError> {
        if self.base_file.data.is_none() {
            let content = self.base_file.is_content_loaded()?;
            let parsed: T = serde_json::from_str(content)?;
            self.base_file.data = Some(parsed);
        }
        Ok(())
    }
}

impl<'a, T: Serialize> Saveable for JsonFile<'a, T> {
    fn save(&self, path: &Path) -> Result<(), FileError> {
        let mut file: File = File::create(path)?;
        match self.base_file.data.as_ref() {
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
    pub base_file: BaseFile<'a, Vec<T>>,
}

impl<'a, T: de::DeserializeOwned + Serialize> CSVFile<'a, T> {
    pub fn new(path: &'a Path) -> Self {
        Self {
            base_file: BaseFile::new(path),
        }
    }

    pub fn parse(&mut self) -> Result<(), FileError> {
        if self.base_file.data.is_none() {
            let content = self.base_file.is_content_loaded()?;
            let mut parsed = csv::Reader::from_reader(content.as_bytes());

            let mut entries = Vec::new();
            for result in parsed.deserialize::<T>() {
                match result {
                    Ok(entry) => entries.push(entry),
                    Err(error) => {
                        return Err(FileError::from(error));
                    }
                }
            }
            self.base_file.data = Some(entries);
        }
        Ok(())
    }
}

impl<'a, T: Serialize> Saveable for CSVFile<'a, T> {
    fn save(&self, path: &Path) -> Result<(), FileError> {
        let entries = self.base_file.data.as_ref().ok_or_else(|| {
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::PathBuf;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Record {
        id: u32,
        name: String,
    }

    fn temp_file_path(suffix: &str) -> PathBuf {
        std::env::temp_dir().join(format!("file_mod_test_{suffix}"))
    }

    #[test]
    fn json_file_parse_and_save_succeeds() {
        let input_path = temp_file_path("in.json");
        let output_path = temp_file_path("out.json");

        fs::write(&input_path, r#"{"id": 42, "name": "sensor_a"}"#).unwrap();

        let mut json_file = JsonFile::<Record>::new(&input_path);
        json_file.parse().expect("JSON should parse successfully");

        assert_eq!(
            json_file.base_file.data,
            Some(Record {
                id: 42,
                name: "sensor_a".to_string(),
            })
        );

        json_file
            .save(&output_path)
            .expect("JSON should save successfully");

        let saved_content = fs::read_to_string(&output_path).unwrap();
        let reparsed: Record = serde_json::from_str(&saved_content).unwrap();
        assert_eq!(
            reparsed,
            Record {
                id: 42,
                name: "sensor_a".to_string(),
            }
        );

        let _ = fs::remove_file(input_path);
        let _ = fs::remove_file(output_path);
    }

    #[test]
    fn csv_file_parse_and_save_succeeds() {
        let input_path = temp_file_path("in.csv");
        let output_path = temp_file_path("out.csv");

        fs::write(&input_path, "id,name\n1,Arabi\n2,Arabi\n").unwrap();

        let mut csv_file = CSVFile::<Record>::new(&input_path);
        csv_file.parse().expect("CSV should parse successfully");

        assert_eq!(
            csv_file.base_file.data,
            Some(vec![
                Record {
                    id: 1,
                    name: "Arabi".to_string(),
                },
                Record {
                    id: 2,
                    name: "Arabi".to_string(),
                },
            ])
        );

        csv_file
            .save(&output_path)
            .expect("CSV should save successfully");

        let mut reader = csv::Reader::from_path(&output_path).unwrap();
        let entries: Vec<Record> = reader.deserialize().map(|r| r.unwrap()).collect();
        assert_eq!(
            entries,
            vec![
                Record {
                    id: 1,
                    name: "Arabi".to_string(),
                },
                Record {
                    id: 2,
                    name: "Arabi".to_string(),
                },
            ]
        );

        let _ = fs::remove_file(input_path);
        let _ = fs::remove_file(output_path);
    }

    #[test]
    fn missing_file_returns_io_error() {
        let missing_path = temp_file_path("not_exist.json");
        let mut json_file = JsonFile::<Record>::new(&missing_path);

        let err = json_file.parse().unwrap_err();
        assert!(matches!(err, FileError::Io(_)));
    }

    #[test]
    fn invalid_json_returns_json_error() {
        let bad_json_path = temp_file_path("invalid_json.json");
        fs::write(&bad_json_path, r#"{"id": "not_a_number", "name": 123}"#).unwrap();

        let mut json_file = JsonFile::<Record>::new(&bad_json_path);
        let err = json_file.parse().unwrap_err();
        assert!(matches!(err, FileError::Json(_)));

        let _ = fs::remove_file(bad_json_path);
    }

    #[test]
    fn invalid_csv_returns_csv_error() {
        let bad_csv_path = temp_file_path("invalid_csv.csv");
        fs::write(&bad_csv_path, r#"{"id": "not_a_number", "name": 123}"#).unwrap();

        fs::write(&bad_csv_path, "id,name\nnot_a_number,Arabi\n2,Arabi\n").unwrap();

        let mut csv_file = CSVFile::<Record>::new(&bad_csv_path);

        let err = csv_file.parse().unwrap_err();
        assert!(matches!(err, FileError::Csv(_)));

        let _ = fs::remove_file(bad_csv_path);
    }

    #[test]
    fn save_before_parse_returns_error() {
        let input = temp_file_path("unused.json");
        let output = temp_file_path("should_not_write.json");

        let json_file = JsonFile::<Record>::new(&input);
        let err = json_file.save(&output).unwrap_err();
        assert!(matches!(err, FileError::Io(_)));

        let _ = fs::remove_file(output);
    }
}
