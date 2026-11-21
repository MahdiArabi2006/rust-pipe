use std::path::Path;
use crate::file::handler::{FileHandler, BaseFile};

enum MessageContent {
    Paylod,
    FilePath(String),
}

fn message_proccessing(message: MessageContent) {
    match message {
        MessageContent::Paylod => (),
        MessageContent::FilePath(path) => {
            let mut base: BaseFile<'_> = BaseFile::new(Path::new(&path));
            base.load_content();
            // TODO : what ever you wanna do with this file
        }
    }
}