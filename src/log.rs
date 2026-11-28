use log::{debug, error, info, trace, warn};

pub enum LogType {
    DEBUG,
    ERROR,
    INFO,
    TRACE,
    WARN,
}

pub fn logging(message: &str, log_type: LogType) {
    match log_type {
        LogType::DEBUG => debug!("{message}"),
        LogType::ERROR => error!("{message}"),
        LogType::INFO => info!("{message}"),
        LogType::TRACE => trace!("{message}"),
        LogType::WARN => warn!("{message}"),
    }
}
