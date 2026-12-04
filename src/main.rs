mod config;
mod file;
mod kafka;
mod log;
mod message;
mod minio;
mod rabbit_mq;
mod error;
use tokio::{self, runtime::Runtime};

fn main() {
    let _ = dotenvy::dotenv();
    env_logger::init();
    let rt = Runtime::new().unwrap();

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
        let kafka_handle = tokio::spawn(async move {
            match kafka::consumer::run(kafka_config).await {
                Ok(()) => (),
                Err(error) => log::logging(
                    format!("Kafka Consumer Error: {}", error).as_str(),
                    log::LogType::ERROR,
                ),
            };
        });

        let rabbitmq_handle = tokio::spawn(async move {
            match rabbit_mq::consumer::run(rabbitmq_config).await {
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
