mod config;
mod file;
mod kafka;
mod log;
mod message;
mod minio;
mod rabbit_mq;
use tokio::{self, runtime::Runtime};

fn main() {
    let _ = dotenvy::dotenv();
    env_logger::init();
    let rt = Runtime::new().unwrap();

    let config = match config::kafka::Config::from_value(
        "localhost:9092".to_string(),
        "pipleine-consumer".to_string(),
        vec!["test".to_string()],
        "earliest".to_string(),
        false,
    ) {
        Ok(conf) => conf,
        Err(_) => panic!("config errro"),
    };

    rt.block_on(async move {
        let handle = tokio::spawn(async move {
            match kafka::consumer::run(&config).await {
                Ok(()) => (),
                Err(error) => println!("{}", error),
            };
        });
        handle.await.unwrap();
    });
}
