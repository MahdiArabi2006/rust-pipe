mod message_proccessing;
mod file;

use crate::file::handler::{FileHandler, BaseFile};

use std::path::Path;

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
