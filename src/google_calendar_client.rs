use chrono::{DateTime, Local, NaiveDateTime, TimeZone, Utc};
use log::{error, info};
use reqwest::Client;
use serde::Deserialize;
use serde_json::{json, Value};
use std::env;


pub struct NewEvent {
    pub title: String,
    pub description: Option<String>,
    pub location: Option<String>,
    pub start: NaiveDateTime, // локальное время
    pub end: NaiveDateTime,   // локальное время
}

pub struct CalendarEvent {
    pub title: String,
    pub start: String,
    pub end: String,
    pub description: Option<String>,
    pub location: Option<String>,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
}

/// Запускает OAuth 2.0 flow: открывает браузер, ждёт код, обменивает на refresh_token.
/// Запускайте ОДИН РАЗ вручную: `oauth_flow().await`, затем сохраните refresh_token в .env.
///
/// Пример вызова из main.rs (только при первом запуске):
/// ```
/// google_calendar_client::oauth_flow().await.unwrap();
/// ``` 


// pub async fn oauth_flow() -> Result<(), String> {
//     let client_id = get_env("GOOGLE_CLIENT_ID")?;
//     let redirect_uri = get_env("GOOGLE_REDIRECT_URI")?;

//     let scope = urlencoding::encode("https://www.googleapis.com/auth/calendar").into_owned();
//     let redirect_encoded = urlencoding::encode(&redirect_uri).into_owned();
//     let auth_url = format!(
//         "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope={}&access_type=offline&prompt=consent",
//         client_id, redirect_encoded, scope
//     );

//     info!("\n[Google OAuth] Открываем браузер для авторизации...");
//     info!("[Google OAuth] Если браузер не открылся, перейдите по ссылке:\n{}\n", auth_url);

//     // Пытаемся открыть браузер автоматически
//     let _ = open::that(&auth_url);

//     info!("[Google OAuth] После авторизации скопируйте параметр 'code' из адресной строки.");
//     info!("[Google OAuth] Введите code: ");
//     let mut code = String::new();
//     std::io::stdin().read_line(&mut code).map_err(|e| e.to_string())?;
//     let code = code.trim().to_string();

//     // Обмениваем code на токены
//     let token = exchange_code_for_token(&code).await?;

//     match token.refresh_token {
//         Some(rt) => {
//             info!("\n✅ Успешно! Добавьте в .env файл:");
//             info!("GOOGLE_REFRESH_TOKEN={}", rt);
//         }
//         None => {
//             info!("⚠️  refresh_token не получен. Убедитесь, что в URL был параметр access_type=offline и prompt=consent.");
//         }
//     }

//     Ok(())
// }

// async fn exchange_code_for_token(code: &str) -> Result<TokenResponse, String> {
//     let client_id = get_env("GOOGLE_CLIENT_ID")?;
//     let client_secret = get_env("GOOGLE_CLIENT_SECRET")?;
//     let redirect_uri = get_env("GOOGLE_REDIRECT_URI")?;

//     let client = Client::new();
//     let res = client
//         .post("https://oauth2.googleapis.com/token")
//         .form(&[
//             ("code", code),
//             ("client_id", &client_id),
//             ("client_secret", &client_secret),
//             ("redirect_uri", &redirect_uri),
//             ("grant_type", "authorization_code"),
//         ])
//         .send()
//         .await
//         .map_err(|e| format!("Ошибка запроса токена: {}", e))?;

//     let body: TokenResponse = res
//         .json()
//         .await
//         .map_err(|e| format!("Ошибка парсинга токена: {}", e))?;

//     Ok(body)
// }

async fn get_access_token() -> Result<String, String> {
    let client_id = get_env("GOOGLE_CLIENT_ID")?;
    let client_secret = get_env("GOOGLE_CLIENT_SECRET")?;
    let refresh_token = get_env("GOOGLE_REFRESH_TOKEN")?;

    let client = Client::new();
    let res = client
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
            ("refresh_token", refresh_token.as_str()),
            ("grant_type", "refresh_token"),
        ])
        .send()
        .await
        .map_err(|e| format!("Ошибка обновления токена: {}", e))?;

    if !res.status().is_success() {
        let err_text = res.text().await.unwrap_or_default();
        error!("Не удалось обновить access_token: {}", err_text);
        return Err(format!("Ошибка получения access_token: {}", err_text));
    }

    let body: TokenResponse = res
        .json()
        .await
        .map_err(|e| format!("Ошибка парсинга access_token: {}", e))?;

    info!("Access token успешно обновлён");
    Ok(body.access_token)
}

pub async fn get_today_events() -> Result<String, String> {
    let access_token = get_access_token().await?;
    let calendar_id = get_env("GOOGLE_CALENDAR_ID").unwrap_or_else(|_| "primary".to_string());
    let timezone = get_env("TIMEZONE").unwrap_or_else(|_| "UTC".to_string());

    // Начало и конец сегодняшнего дня в UTC
    let now = Local::now();
    let start_of_day = now
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    let end_of_day = now
        .date_naive()
        .and_hms_opt(23, 59, 59)
        .unwrap();

    let time_min = Local
        .from_local_datetime(&start_of_day)
        .unwrap()
        .with_timezone(&Utc)
        .to_rfc3339();
    let time_max = Local
        .from_local_datetime(&end_of_day)
        .unwrap()
        .with_timezone(&Utc)
        .to_rfc3339();

    let client = Client::new();
    let url = format!(
        "https://www.googleapis.com/calendar/v3/calendars/{}/events",
        urlencoding::encode(&calendar_id)
    );

    let res = client
        .get(&url)
        .bearer_auth(&access_token)
        .query(&[
            ("timeMin", time_min.as_str()),
            ("timeMax", time_max.as_str()),
            ("singleEvents", "true"),
            ("orderBy", "startTime"),
            ("timeZone", &timezone),
        ])
        .send()
        .await
        .map_err(|e| format!("Ошибка запроса событий: {}", e))?;

    if !res.status().is_success() {
        let err = res.text().await.unwrap_or_default();
        error!("Google Calendar API ошибка: {}", err);
        return Err(format!("Ошибка Google Calendar: {}", err));
    }

    let body: Value = res
        .json()
        .await
        .map_err(|e| format!("Ошибка парсинга событий: {}", e))?;

    let items = body["items"].as_array();

    match items {
        None => {
            info!("Событий на сегодня нет");
            Ok("📅 На сегодня событий нет.".to_string())
        }
        Some(arr) if arr.is_empty() => {
            info!("Событий на сегодня нет");
            Ok("📅 На сегодня событий нет.".to_string())
        }
        Some(arr) => {
            let mut result = format!(
                "📅 События на сегодня ({}) \n\n",
                now.format("%d.%m.%Y")
            );

            for item in arr {
                let title = item["summary"].as_str().unwrap_or("Без названия");

                // Событие может быть на весь день (date) или с временем (dateTime)
                let start = item["start"]["dateTime"]
                    .as_str()
                    .or_else(|| item["start"]["date"].as_str())
                    .unwrap_or("—");
                let end = item["end"]["dateTime"]
                    .as_str()
                    .or_else(|| item["end"]["date"].as_str())
                    .unwrap_or("—");

                let start_fmt = format_datetime(start);
                let end_fmt = format_datetime(end);

                result.push_str(&format!("🔹 {}\n", title));
                result.push_str(&format!("🕐 {} — {}\n", start_fmt, end_fmt));

                if let Some(loc) = item["location"].as_str() {
                    result.push_str(&format!("📍 {}\n", loc));
                }
                if let Some(desc) = item["description"].as_str() {
                    result.push_str(&format!("📝 {}\n", desc));
                }
                result.push('\n');
            }

            info!("Получено {} событий на сегодня", arr.len());
            Ok(result)
        }
    }
}

pub async fn create_event(event: NewEvent) -> Result<String, String> {
    let access_token = get_access_token().await?;
    let calendar_id = get_env("GOOGLE_CALENDAR_ID").unwrap_or_else(|_| "primary".to_string());
    let timezone = get_env("TIMEZONE").unwrap_or_else(|_| "UTC".to_string());

    // Форматируем даты в RFC3339 с часовым поясом
    let start_str = format!(
        "{}+05:00",
        event.start.format("%Y-%m-%dT%H:%M:%S")
    );
    let end_str = format!(
        "{}+05:00",
        event.end.format("%Y-%m-%dT%H:%M:%S")
    );

    let mut body = json!({
        "summary": event.title,
        "start": {
            "dateTime": start_str,
            "timeZone": timezone
        },
        "end": {
            "dateTime": end_str,
            "timeZone": timezone
        }
    });

    if let Some(desc) = &event.description {
        body["description"] = json!(desc);
    }
    if let Some(loc) = &event.location {
        body["location"] = json!(loc);
    }

    let client = Client::new();
    let url = format!(
        "https://www.googleapis.com/calendar/v3/calendars/{}/events",
        urlencoding::encode(&calendar_id)
    );

    let res = client
        .post(&url)
        .bearer_auth(&access_token)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Ошибка создания события: {}", e))?;

    if !res.status().is_success() {
        let err = res.text().await.unwrap_or_default();
        error!("Ошибка создания события: {}", err);
        return Err(format!("Ошибка Google Calendar: {}", err));
    }

    let response_body: Value = res
        .json()
        .await
        .map_err(|e| format!("Ошибка парсинга ответа: {}", e))?;

    let event_link = response_body["htmlLink"]
        .as_str()
        .unwrap_or("ссылка недоступна");

    info!("Событие '{}' успешно создано", event.title);
    Ok(format!(
        "✅ Событие *{}* создано!\n\n🔗 {}",
        event.title, event_link
    ))
}

// ─────────────────────────────────────────────
// Парсинг команды /add_event из одной строки
// ─────────────────────────────────────────────

/// Парсит строку команды в структуру NewEvent.
///
/// Формат команды:
/// `/add_event Название | 25.12.2025 10:00 | 25.12.2025 11:00 | Описание (опц.) | Место (опц.)`
///
/// Примеры:
/// `/add_event Встреча с командой | 25.12.2025 10:00 | 25.12.2025 11:30`
/// `/add_event Собеседование | 20.03.2026 14:00 | 20.03.2026 15:00 | Важное интервью | Офис Яндекс`
pub fn parse_add_event_command(input: &str) -> Result<NewEvent, String> {
    // Убираем префикс команды
    let raw = input
        .strip_prefix("/add_event")
        .unwrap_or(input)
        .trim();

    let parts: Vec<&str> = raw.split('|').map(|s| s.trim()).collect();

    if parts.len() < 3 {
        return Err(
            "❌ Неверный формат. Используйте:\n\
            `/add_event Название | ДД.ММ.ГГГГ ЧЧ:ММ | ДД.ММ.ГГГГ ЧЧ:ММ | Описание | Место`\n\
            Описание и Место — необязательны."
                .to_string(),
        );
    }

    let title = parts[0].to_string();
    if title.is_empty() {
        return Err("❌ Название события не может быть пустым.".to_string());
    }

    let fmt = "%d.%m.%Y %H:%M";
    let start = NaiveDateTime::parse_from_str(parts[1], fmt)
        .map_err(|_| format!("❌ Неверный формат даты начала: '{}'. Ожидается ДД.ММ.ГГГГ ЧЧ:ММ", parts[1]))?;
    let end = NaiveDateTime::parse_from_str(parts[2], fmt)
        .map_err(|_| format!("❌ Неверный формат даты конца: '{}'. Ожидается ДД.ММ.ГГГГ ЧЧ:ММ", parts[2]))?;

    if end <= start {
        return Err("❌ Время окончания должно быть позже времени начала.".to_string());
    }

    let description = parts.get(3).map(|s| s.to_string()).filter(|s| !s.is_empty());
    let location = parts.get(4).map(|s| s.to_string()).filter(|s| !s.is_empty());

    Ok(NewEvent {
        title,
        description,
        location,
        start,
        end,
    })
}

// ─────────────────────────────────────────────
// Вспомогательные функции
// ─────────────────────────────────────────────

fn get_env(key: &str) -> Result<String, String> {
    env::var(key).map_err(|_| {
        error!("{} не найден в .env", key);
        format!("{} не найден в .env", key)
    })
}

/// Форматирует RFC3339 дату в читаемый вид HH:MM или дату целого дня
fn format_datetime(dt_str: &str) -> String {
    // Если это просто дата (весь день), возвращаем её
    if dt_str.len() == 10 {
        return format!("весь день ({})", dt_str);
    }
    // Иначе парсим dateTime
    DateTime::parse_from_rfc3339(dt_str)
        .map(|dt| dt.with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_else(|_| dt_str.to_string())
}
