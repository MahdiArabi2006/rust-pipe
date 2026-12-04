use crate::config::rabbitmq::RabbitmqConfig;
use crate::log::{LogType, logging};
use crate::message::message::handle_incoming_message;
use crate::rabbit_mq::error::RabbitmqError;
use futures_lite::StreamExt;
use lapin::{
    Connection, ConnectionProperties,
    options::{BasicAckOptions, BasicNackOptions, BasicQosOptions, QueueDeclareOptions},
    types::FieldTable,
};

pub async fn run(config: RabbitmqConfig) -> Result<(), RabbitmqError> {
    let connection = Connection::connect(&config.url, ConnectionProperties::default())
        .await
        .map_err(|e| RabbitmqError::Connection(e.to_string()))?;

    let channel = connection
        .create_channel()
        .await
        .map_err(|e| RabbitmqError::Channel(e.to_string()))?;

    channel
        .basic_qos(16, BasicQosOptions::default())
        .await
        .map_err(|e| RabbitmqError::Channel(e.to_string()))?;

    channel
        .queue_declare(
            &config.queue,
            QueueDeclareOptions {
                durable: true,
                ..QueueDeclareOptions::default()
            },
            FieldTable::default(),
        )
        .await
        .map_err(|e| RabbitmqError::QueueDeclare(e.to_string()))?;

    let mut consumer = channel
        .basic_consume(
            &config.queue,
            &config.consumer_tag,
            Default::default(),
            FieldTable::default(),
        )
        .await
        .map_err(|e| RabbitmqError::Consume(e.to_string()))?;

    while let Some(delivery_res) = consumer.next().await {
        let delivery = match delivery_res {
            Ok(d) => d,
            Err(e) => {
                logging(
                    format!("RabbitMQ delivery error: {}", e).as_str(),
                    LogType::ERROR,
                );
                continue;
            }
        };

        let raw_message = match String::from_utf8(delivery.data.clone()) {
            Ok(s) => s,
            Err(e) => {
                let err = RabbitmqError::from(e);
                logging(format!("{}", err).as_str(), LogType::ERROR);
                let _ = delivery
                    .nack(BasicNackOptions {
                        requeue: false,
                        ..BasicNackOptions::default()
                    })
                    .await;
                continue;
            }
        };

        logging(
            format!("Received message: {raw_message}").as_str(),
            LogType::INFO,
        );

        match handle_incoming_message(&raw_message).await {
            Ok(()) => {
                if let Err(e) = delivery.ack(BasicAckOptions::default()).await {
                    logging(
                        format!("Failed to ack RabbitMQ message: {}", e).as_str(),
                        LogType::ERROR,
                    );
                }
            }
            Err(err) => {
                let requeue = !err.is_permanent();
                logging(
                    format!(
                        "Error processing RabbitMQ message (requeue={}): {}",
                        requeue, err
                    )
                    .as_str(),
                    LogType::ERROR,
                );
                if let Err(e) = delivery
                    .nack(BasicNackOptions {
                        requeue,
                        ..BasicNackOptions::default()
                    })
                    .await
                {
                    logging(
                        format!("Failed to nack RabbitMQ message: {}", e).as_str(),
                        LogType::ERROR,
                    );
                }
            }
        }
    }

    Ok(())
}
