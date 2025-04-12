use serde::Deserialize;
use reqwest;

// Структура для парсинга JSON-ответа.
// Если вам нужно, чтобы структура использовалась вне модуля, делаем её публичной.
#[derive(Deserialize, Debug)]
pub struct PrintData {
    // Если поле понадобится за пределами модуля, объявите его как pub.
    pub message: String,
    // Можно добавить и другие поля, если формат JSON изменится.
}

// Асинхронная функция, которая выполняет HTTP GET запрос,
// десериализует ответ и возвращает данные типа PrintData.
pub async fn get_print_data() -> Result<PrintData, Box<dyn std::error::Error>> {
    let response = reqwest::get("https://iman.nexgroup.uz/driver.json").await?;
    if response.status().is_success() {
        // Если статус ответа успешный, пытаемся десериализовать JSON.
        let data: PrintData = response.json().await?;
        Ok(data)
    } else {
        // Если статус ответа неудачный, возвращаем ошибку.
        Err(format!("Сервер вернул ошибку: {}", response.status()).into())
    }
}