use rdkafka::config::ClientConfig;
use rdkafka::consumer::{Consumer, StreamConsumer};
use rdkafka::message::Message;

use crate::config::kafka::KafkaConfig;
use crate::error::PipelineError;
use crate::kafka::error::Kafka_Error;
use crate::log::{LogType, logging};
use crate::message::error::MessageError;
use crate::message::message::handle_incoming_message;
use crate::minio::handler::MinioHandler;
use std::sync::Arc;

pub async fn run(
    config: KafkaConfig,
    minio_handler: Arc<MinioHandler>,
) -> Result<(), PipelineError> {
    let mut client_config = ClientConfig::new();
    //TODO : change hard code configuration
    client_config
        .set("bootstrap.servers", config.brokers.into_inner())
        .set("group.id", config.group_id.into_inner())
        .set("auto.offset.reset", config.auto_offset_reset.as_str())
        .set(
            "enable.auto.commit",
            if config.enable_auto_commit.get() {
                "true"
            } else {
                "false"
            },
        );

    let consumer: StreamConsumer = client_config.create().map_err(Kafka_Error::from)?;
    let topics = config.topics.into_inner();
    let topics_refrenses: Vec<&str> = topics.iter().map(|t| t.as_str()).collect();
    consumer
        .subscribe(&topics_refrenses)
        .map_err(Kafka_Error::from)?;

    loop {
        let message = consumer.recv().await.map_err(Kafka_Error::from)?;
        let payload = message
            .payload()
            .ok_or_else(|| MessageError::EmptyPayload)?;
        let raw_message = std::str::from_utf8(payload).map_err(MessageError::from)?;
        match handle_incoming_message(raw_message, &minio_handler).await {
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
