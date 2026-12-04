mod config;
mod error;
mod file;
mod kafka;
mod log;
mod message;
mod minio;
mod rabbit_mq;
use tokio::{self, runtime::Runtime};
use std::sync::Arc;

fn main() {
    let _ = dotenvy::dotenv();
    env_logger::init();
    let rt = Runtime::new().unwrap();

    let minio_config = match config::minio::MinioConfig::from_env() {
        Ok(conf) => conf,
        Err(err) => panic!("minio config errro: {}", err),
    };
    let minio_handler = Arc::new(minio::handler::MinioHandler::new(&minio_config));

    let kafka_config = match config::kafka::Config::from_value(
        "localhost:9092".to_string(),
        "pipleine-consumer".to_string(),
        vec!["test".to_string()],
        "earliest".to_string(),
        false,
    ) {
        Ok(conf) => conf,
        Err(err) => panic!("kafka config errro: {}", err),
    };

    let rabbitmq_config = match config::rabbitmq::RabbitmqConfig::from_env() {
        Ok(conf) => conf,
        Err(err) => panic!("rabbitmq config errro: {}", err),
    };

    rt.block_on(async move {
        let kafka_minio = Arc::clone(&minio_handler);
        let kafka_handle = tokio::spawn(async move {
            match kafka::consumer::run(kafka_config, kafka_minio).await {
                Ok(()) => (),
                Err(error) => log::logging(
                    format!("Kafka Consumer Error: {}", error).as_str(),
                    log::LogType::ERROR,
                ),
            };
        });

        let rabbitmq_minio = Arc::clone(&minio_handler);
        let rabbitmq_handle = tokio::spawn(async move {
            match rabbit_mq::consumer::run(rabbitmq_config, rabbitmq_minio).await {
                Ok(_) => (),
                Err(error) => log::logging(
                    format!("RabbitMQ Consumer Error: {}", error).as_str(),
                    log::LogType::ERROR,
                ),
            }
        });
        let _ = tokio::join!(kafka_handle, rabbitmq_handle);
    });
}
