use teloxide::{prelude::*};
use std::collections::HashSet;
use serde_json::json;
use dotenv::dotenv;
use std::env;
use log::{info, error, warn};
use std::fs::OpenOptions;
use teloxide::types::{ParseMode, ChatAction};


mod schedule;
mod google_calendar_client;


enum Command {
    Start,
    Help,
    Schedule,
    AllShedule,
    Cover(String),
    TodayEvents,
    AddEvent(String),
}

fn setup_logger() -> Result<(), fern::InitError> {
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(true)
        .open("bot.log")?;

    fern::Dispatch::new()
        .format(move |out, message, _record| {
            out.finish(format_args!(
                "[{}][] {}",
                chrono::Utc::now().format("%Y-%m-%d %H:%M:%S"),
                message
            ))
        })
        .level(log::LevelFilter::Info)
        .chain(std::io::stdout())
        .chain(fern::Output::file(file, "\n"))
        .apply()?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().expect("Не удалось загрузить .env файл");
    setup_logger()?;
    // Инициализация Google OAuth и получение токена доступа
    // google_calendar_client::oauth_flow().await.unwrap();

    info!("—------------------------------");
    info!("Запускаем бота...");

    let token_tg: String = env::var("TOKEN_TG").unwrap_or_else(|_| {
        error!("TOKEN_TG не найден в .env");
        "".to_string()
    });
    let bot = Bot::new(token_tg);
    info!("Телеграмм ТОКЕН инициализирован");

    teloxide::repl(bot, |bot: Bot, msg: Message| async move {
        let promt_yandexgpt_v3 = env::var("PROMT_YANDEXGPT_V3").unwrap_or_else(|_|{
            error!("PROMT_YANDEXGPT_V3 не найден в .env");
            "".to_string()
        });
        info!("Промт для Yandex GPT инициализирован");
        let skills = env::var("SKILLS").unwrap_or_else(|_|{
            error!("SKILLS не найден в .env");
            "".to_string()
        });
        info!("Навыки пользователя инициализированы");
        let model = env::var("MODEL_GPT").unwrap_or_else(|_|{
            error!("MODEL_GPT не найден в .env");
            "".to_string()
        });
        info!("Модель GPT инициализирована");
        let yandex_api_key = env::var("YANDEX_API_KEY").unwrap_or_else(|_|{
            error!("YANDEX_API_KEY не найден в .env");
            "".to_string()
        });
        info!("Yandex API Key инициализирован");
        let github_link = env::var("GITHUB_LINK").unwrap_or_else(|_|{
            error!("GITHUB_LINK не найден в .env");
            "".to_string()
        });
        info!("GitHub ссылка инициализирована");
        let site_link = env::var("SITE_LINK").unwrap_or_else(|_|{
            error!("SITE_LINK не найден в .env");
            "".to_string()
        });
        info!("Сайт ссылка инициализирована");
        let verified: HashSet<u64> = env::var("ID_TG")
            .unwrap_or_else(|_| {
                error!("ID_TG не найден в .env");
                "".to_string()
            })
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        info!("ID пользователей инициализированы");

        if let Some(text) = msg.text() {
            let user_id = msg.from().map(|u| u.id.0).unwrap_or(0);
            if !verified.contains(&user_id) {
                warn!("Пользователь {} не авторизован", user_id);
                bot.send_message(msg.chat.id, "Вы не авторизованы!").await?;
                return Ok(());
            }

            let command = if text.starts_with("/start") {
                Command::Start
            } else if text.starts_with("/help") {
                Command::Help
            } else if text.starts_with("/schedule") {
                Command::Schedule
            } else if text.starts_with("/all_schedule") {
                Command::AllShedule
            } else if text.starts_with("/cover") {

                let vacancy = text
                    .strip_prefix("/cover")
                    .unwrap_or("")
                    .trim()
                    .to_string();

                Command::Cover(vacancy)

            } else if text.starts_with("/today_events") {
                Command::TodayEvents
            } else if text.starts_with("/add_event") {
                let event_details = text
                    .strip_prefix("/add_event")
                    .unwrap_or("")
                    .trim()
                    .to_string();

                Command::AddEvent(event_details)
            }
            else {
                bot.send_message(msg.chat.id, "Неизвестная команда!").await?;
                return Ok(());
            };

            match command {
                Command::Start => {
                    bot.send_message(msg.chat.id, "Привет!").await?;
                }
                Command::Help => {
                    bot.send_message(msg.chat.id, "Доступные команды:\n/start - начать\n/help - помощь\n/schedule - показать расписание\n/all_schedule - показать все расписания").await?;
                }
                Command::Schedule => {
                    let schedule = schedule::get_schedule();
                    bot.send_message(msg.chat.id, schedule).await?;
                }
                Command::AllShedule => {
                    let all_schedule = schedule::get_all_schedules();
                    bot.send_message(msg.chat.id, all_schedule).await?;
                }
                Command::TodayEvents => {
                    bot.send_chat_action(msg.chat.id, ChatAction::Typing).await?;
                    let events = google_calendar_client::get_today_events().await
                        .unwrap_or_else(|e| e);
                    bot.send_message(msg.chat.id, events).await?;
                }
                Command::AddEvent(event_input) => {
                    bot.send_chat_action(msg.chat.id, ChatAction::Typing).await?;
                    match google_calendar_client::parse_add_event_command(&event_input) {
                        Ok(event) => {
                            let result = google_calendar_client::create_event(event).await
                                .unwrap_or_else(|e| e);
                            bot.send_message(msg.chat.id, result)
                                .parse_mode(ParseMode::MarkdownV2)
                                .await?;
                        }
                        Err(e) => { bot.send_message(msg.chat.id, e).await?; }
                    }
                }
                Command::Cover(vacancy) => {
                    bot.send_chat_action(msg.chat.id, ChatAction::Typing).await?;
                    let bot_clone = bot.clone();
                    let chat_id = msg.chat.id;
                    let typing_task = tokio::spawn(async move {
                        loop {
                            let _ = bot_clone.send_chat_action(chat_id, ChatAction::Typing).await;
                            tokio::time::sleep(tokio::time::Duration::from_secs(4)).await;
                        }
                    });
                    
                    let client = reqwest::Client::new();
                    let promt = format!("Данные пользователя:\n{}\n\nОписание вакансии:\n{}\n\n{} Подпись «С уважением, Азиз. GitHub: {}. Сайт: {}", skills, vacancy, promt_yandexgpt_v3, github_link, site_link);
                    let body: serde_json::Value = json!({
                        "modelUri": model,
                        "messages": [
                            {
                                "role": "system",
                                "text": "Ты профессиональный HR и карьерный консультант."
                            },
                            {
                                "role": "user",
                                "text": promt
                            }
                        ]
                    });
                    let first_20: String = vacancy.chars().take(20).collect();
                    info!("Отправляем запрос к Yandex GPT с промтом: {}", first_20);

                    let res = client
                        .post("https://llm.api.cloud.yandex.net/foundationModels/v1/completion")
                        .header("Authorization", format!("Api-Key {}", yandex_api_key))
                        .json(&body)
                        .send()
                        .await?;
                    typing_task.abort();
                    if res.status().is_success() {
                        let text_body = res.text().await?;
                        let json_response: serde_json::Value = match serde_json::from_str(&text_body) {
                            Ok(v) => v,
                            Err(_) => {
                                bot.send_message(msg.chat.id, "Ошибка парсинга JSON").await?;
                                return Ok(());
                            }
                        };
                        if let Some(generated_text) = json_response["result"]["alternatives"][0]["message"]["text"].as_str() {
                            bot.send_message(msg.chat.id, generated_text).await?;
                        } else {
                            bot.send_message(msg.chat.id, "Ошибка генерации ответа от Yandex GPT")
                                .await?;
                        }
                    } else {
                        bot.send_message(msg.chat.id, "Ошибка при запросе к Yandex GPT")
                            .await?;
                    }
                }
            }
        }

        Ok(())
    })
    .await;

    Ok(())
}