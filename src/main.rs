// use serde::Deserialize;
// use std::time::Duration as StdDuration;
// use reqwest;
// use tokio;

// // Структура для парсинга JSON, возвращаемого сервером.
// #[derive(Deserialize, Debug)]
// struct PrintData {
//     message: String,
//     // Добавьте нужные поля, если формат JSON другой.
// }

// #[tokio::main]
// async fn main() -> Result<(), Box<dyn std::error::Error>> {
//     loop {
//         // Выполняем HTTP GET запрос к серверу. Измените URL на нужный вам.
//         let response = reqwest::get("https://iman.nexgroup.uz/driver.json").await?;

//         if response.status().is_success() {
//             // Десериализация JSON-ответа в структуру PrintData.
//             let data: PrintData = response.json().await?;
//             println!("Получены данные: {:?}", data.message);
//         } else {
//             eprintln!("Сервер вернул ошибку: {}", response.status());
//         }

//         // Задержка в 10 секунд.
//         tokio::time::sleep(StdDuration::from_secs(10)).await;
//     }
// }


extern crate winapi;
use std::ffi::OsStr;
use std::iter::once;
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use winapi::ctypes::c_void;
use winapi::shared::minwindef::DWORD;
use encoding_rs::IBM866;
use winapi::um::winspool::{
    OpenPrinterW, ClosePrinter, StartDocPrinterW, EndDocPrinter, StartPagePrinter,
    EndPagePrinter, WritePrinter
};
use winapi::um::winspool::DOC_INFO_1W;

/// Преобразует строку в вектор UTF-16 символов с завершающим нулём.
fn to_wstring(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(once(0)).collect()
}

/// Отправляет на принтер сырые данные (raw data) с использованием Windows Printing API.
/// В данном случае отправляются ESC/POS-команды:
///  • ESC @ (0x1B 0x40) – инициализация принтера,
///  • текстовый контент,
///  • LF (перевод строки),
///  • команда резки бумаги (например, GS V B 0x00: 0x1D 0x56 0x42 0x00).
fn print_raw_data(printer_name: &str, data: &[u8]) -> Result<(), String> {
    let printer_name_w = to_wstring(printer_name);
    let mut hprinter = ptr::null_mut();

    unsafe {
        // Открываем принтер по его имени.
        if OpenPrinterW(printer_name_w.as_ptr() as *mut u16, &mut hprinter, ptr::null_mut()) == 0 {
            return Err(format!("OpenPrinterW не удалось открыть принтер \"{}\"", printer_name));
        }

        // Готовим структуру с информацией о документе.
        let doc_name = to_wstring("ESC/POS Test Document");
        let data_type = to_wstring("RAW");
        let doc_info = DOC_INFO_1W {
            pDocName: doc_name.as_ptr() as *mut u16,
            pOutputFile: ptr::null_mut(),
            pDatatype: data_type.as_ptr() as *mut u16,
        };

        // Запускаем задание печати.
        let job_id = StartDocPrinterW(hprinter, 1, &doc_info as *const DOC_INFO_1W as *mut _);
        if job_id == 0 {
            ClosePrinter(hprinter);
            return Err("StartDocPrinterW не удалось начать задание печати".into());
        }

        // Начинаем печать страницы.
        if StartPagePrinter(hprinter) == 0 {
            EndDocPrinter(hprinter);
            ClosePrinter(hprinter);
            return Err("StartPagePrinter не удалось начать печать страницы".into());
        }

        // Отправляем сырые данные на принтер.
        let mut bytes_written: DWORD = 0;
        if WritePrinter(hprinter, data.as_ptr() as *mut c_void, data.len() as DWORD, &mut bytes_written)
            == 0
        {
            EndPagePrinter(hprinter);
            EndDocPrinter(hprinter);
            ClosePrinter(hprinter);
            return Err("WritePrinter не удалось отправить данные на принтер".into());
        }

        // Завершаем страницу и задание печати.
        EndPagePrinter(hprinter);
        EndDocPrinter(hprinter);
        ClosePrinter(hprinter);
    }
    Ok(())
}

fn main() {
    // Укажите точное имя принтера, как оно отображается в системе (например, "PrinterPOS-80").
    let printer_name = "PrinterPOS-80";

    // Составляем набор ESC/POS-команд.
    let mut data: Vec<u8> = Vec::new();
    // Инициализация принтера: ESC @ (0x1B, 0x40)
    data.extend_from_slice(&[0x1B, 0x40]);

    // Добавляем текст для печати.
    let (encoded, _, _) = IBM866.encode("Привет, xPrinter!\n");

    data.extend_from_slice(&encoded);
    // Команда резки бумаги: GS V B 0x00 (0x1D, 0x56, 0x42, 0x00)
    // data.extend_from_slice(&[0x1D, 0x56, 0x42, 0x00]);
    match print_raw_data(printer_name, &data) {
        Ok(()) => println!("Печать завершена успешно!"),
        Err(e) => println!("Ошибка печати: {}", e),
    }
}
