use crate::file::handler::{BaseFile, FileHandler};
use std::path::Path;

enum MessageContent {
    Paylod,
    FilePath(String),
}

fn message_proccessing(message: MessageContent) {
    match message {
        MessageContent::Paylod => (),
        MessageContent::FilePath(path) => {

            // TODO : what ever you wanna do with this file
        }
    }
}
