enum MessageContent {
    Paylod,
    FilePath(String),
}

fn message_proccessing(message: MessageContent) {
    match message {
        MessageContent::Paylod => (),
        MessageContent::FilePath(_path) => {

            // TODO : what ever you wanna do with this file
        }
    }
}
