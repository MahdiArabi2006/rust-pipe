use rdkafka::config::ClientConfig;
use rdkafka::consumer::{Consumer, StreamConsumer};
use rdkafka::message::Message;

use crate::config::kafka::Config;
use crate::kafka::error::ConsumerError;
use crate::log::{LogType, logging};
use crate::message::handle_incoming_message;

pub async fn run(config: &Config) -> Result<(), ConsumerError> {
    let mut client_config = ClientConfig::new();
    //TODO : change hard code configuration
    client_config
        .set("bootstrap.servers", &config.brokers)
        .set("group.id", &config.group_id)
        .set("auto.offset.reset", &config.auto_offset_reset)
        .set(
            "enable.auto.commit",
            if config.enable_auto_commit {
                "true"
            } else {
                "false"
            },
        );

    let consumer: StreamConsumer = client_config.create()?;
    let topics_refrenses: Vec<&str> = config.topics.iter().map(|t| t.as_str()).collect();
    consumer.subscribe(&topics_refrenses)?;

    loop {
        let message = consumer.recv().await?;
        let payload = message.payload().unwrap_or(&[]);
        let raw_message = std::str::from_utf8(payload)?;
        match handle_incoming_message(raw_message).await {
            Ok(()) => {
                if let Err(error) =
                    consumer.commit_message(&message, rdkafka::consumer::CommitMode::Async)
                {
                    logging(
                        format!("Failed to commit offset: {error}").as_str(),
                        LogType::ERROR,
                    );
                }
            }
            Err(err) => {
                if err.is_permanent() {
                    if let Err(error) =
                        consumer.commit_message(&message, rdkafka::consumer::CommitMode::Async)
                    {
                        logging(
                            format!("Failed to commit offset: {error}").as_str(),
                            LogType::ERROR,
                        );
                    }
                    logging(
                        format!("something went wrong during handling message: {err}").as_str(),
                        LogType::ERROR,
                    )
                }
            }
        }

        logging(
            format!("Received message: {raw_message}").as_str(),
            LogType::INFO,
        );
    }
}
