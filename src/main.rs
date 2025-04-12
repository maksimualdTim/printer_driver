#![windows_subsystem = "windows"]

mod functions;

use log::{error, info};
use simplelog::*;
use std::fs::File;
use std::time::Duration as StdDuration;
use tokio;

#[tokio::main]
async fn main() {
    // Инициализируем логирование: логи будут записываться в файл service.log.
    // Обратите внимание, что файл пересоздаётся при запуске (можно изменить поведение на append, если нужно).
    WriteLogger::init(
        LevelFilter::Info,
        ConfigBuilder::new()
            .set_time_format_str("%Y-%m-%d %H:%M:%S")
            .build(),
        File::create("service.log").expect("Невозможно создать файл лога"),
    )
    .expect("Ошибка инициализации логирования.");

    info!("Production версия сервиса запущена.");

    loop {
        match functions::get_print_data().await {
            Ok(data) => {
                info!("Получены данные: {:?}", data.message);
            }
            Err(e) => {
                error!("Ошибка при получении данных: {:?}", e);
            }
        }

        tokio::time::sleep(StdDuration::from_secs(10)).await;
    }
}