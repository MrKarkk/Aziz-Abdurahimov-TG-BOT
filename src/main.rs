use teloxide::{prelude::*, types::{ParseMode, ChatAction, InlineKeyboardButton, InlineKeyboardMarkup}};
use std::collections::HashSet;
use std::sync::Arc;
use serde_json::json;
use dotenv::dotenv;
use std::env;
use log::{info, error, warn};

mod schedule;
mod google_calendar_client;
mod lib_course_for_react;
mod request_handler;
mod logger;


#[derive(Clone)]
struct Config {
    promt_yandexgpt_v3: String,
    skills: String,
    model: String,
    yandex_api_key: String,
    github_link: String,
    site_link: String,
    verified: HashSet<u64>,
    schedule_chat_id: i64,
}

enum Command {
    Start,
    Help,
    Schedule,
    AllShedule,
    Cover(String),
    TodayEvents,
    AddEvent(String),
    Courses,
}



async fn message_handler(bot: Bot, msg: Message, cfg: Arc<Config>) -> ResponseResult<()> {
    if let Some(text) = msg.text() {
        let user_id = msg.from().map(|u| u.id.0).unwrap_or(0);
        if !cfg.verified.contains(&user_id) {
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
            let vacancy = text.strip_prefix("/cover").unwrap_or("").trim().to_string();
            Command::Cover(vacancy)
        } else if text.starts_with("/today_events") {
            Command::TodayEvents
        } else if text.starts_with("/add_event") {
            let event_details = text.strip_prefix("/add_event").unwrap_or("").trim().to_string();
            Command::AddEvent(event_details)
        } else if text.starts_with("/course") {
            Command::Courses
        } else {
            bot.send_message(msg.chat.id, "<b>Неизвестная команда!</b>")
            .parse_mode(teloxide::types::ParseMode::Html)
            .await?;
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
                if vacancy.is_empty() {
                    bot.send_message(msg.chat.id, "Укажите описание вакансии: /cover <описание>").await?;
                    return Ok(());
                }
                bot.send_chat_action(msg.chat.id, ChatAction::Typing).await?;
                let bot_clone = bot.clone();
                let chat_id = msg.chat.id;
                let typing_task = tokio::spawn(async move {
                    loop {
                        let _ = bot_clone.send_chat_action(chat_id, ChatAction::Typing).await;
                        tokio::time::sleep(tokio::time::Duration::from_secs(4)).await;
                    }
                });
                let response = request_handler::handle_request(
                    "https://llm.api.cloud.yandex.net/foundationModels/v1/completion",
                    json!({
                        "modelUri": cfg.model,
                        "messages": [
                            {
                                "role": "system", 
                                "text": "Ты профессиональный HR и карьерный консультант."
                            },
                            {
                                "role": "user", 
                                "text": format!(
                                    "Данные пользователя:\n{}\n\nОписание вакансии:\n{}\n\n{} Подпись «С уважением, Азиз. GitHub: {}. Сайт: {}»",
                                    cfg.skills, vacancy, cfg.promt_yandexgpt_v3, cfg.github_link, cfg.site_link
                                )
                            }
                        ]
                    }),
                    &format!("Api-Key {}", cfg.yandex_api_key)
                ).await;
                typing_task.abort();
                bot.send_message(msg.chat.id, match response {
                    Ok(res) => res["result"]["alternatives"][0]["message"]["text"].as_str().unwrap_or("Нет ответа от AI").to_string(),
                    Err(e) => format!("Ошибка: {}", e),
                }).await?;
            }
            Command::Courses => {
                match lib_course_for_react::read_json_file().map_err(|e| e.to_string()) {
                    Ok(sections) => {
                        let mut rows: Vec<Vec<InlineKeyboardButton>> = Vec::new();
                        for (i, section) in sections.iter().enumerate() {
                            let title = section.section_titles.iter()
                                .map(|(k, v)| format!("{}: {}", k, v))
                                .collect::<Vec<_>>()
                                .join(", ");
                            rows.push(vec![InlineKeyboardButton::callback(title, format!("sec:{}", i))]);
                        }
                        bot.send_message(msg.chat.id, "Выберите раздел курса:")
                            .reply_markup(InlineKeyboardMarkup::new(rows))
                            .await?;
                    }
                    Err(e) => {
                        bot.send_message(msg.chat.id, format!("Ошибка загрузки курса: {}", e)).await?;
                    }
                }
            }
        }
    }

    Ok(())
}

async fn callback_handler(bot: Bot, q: CallbackQuery, cfg: Arc<Config>) -> ResponseResult<()> {
    bot.answer_callback_query(&q.id).await?;

    let data = match &q.data {
        Some(d) => d.clone(),
        None => return Ok(()),
    };
    let (chat_id, msg_id) = match &q.message {
        Some(m) => (m.chat.id, m.id),
        None => return Ok(()),
    };

    if let Some(idx_str) = data.strip_prefix("sec:") {
        let si: usize = idx_str.parse().unwrap_or(0);
        match lib_course_for_react::read_json_file().map_err(|e| e.to_string()) {
            Ok(sections) => {
                if let Some(section) = sections.get(si) {
                    let section_title = section.section_titles.iter()
                        .map(|(k, v)| format!("{}: {}", k, v))
                        .collect::<Vec<_>>()
                        .join(", ");

                    let mut rows: Vec<Vec<InlineKeyboardButton>> = Vec::new();
                    for (li, lesson) in section.lessons.iter().enumerate() {
                        let lesson_title = lesson.lesson_titles.iter()
                            .map(|(k, v)| format!("{}: {}", k, v))
                            .collect::<Vec<_>>()
                            .join(", ");
                        let display = if lesson_title.len() > 60 {
                            format!("{}...", &lesson_title[..57])
                        } else {
                            lesson_title
                        };
                        rows.push(vec![InlineKeyboardButton::callback(display, format!("les:{}:{}", si, li))]);
                    }
                    bot.send_message(chat_id, format!("Раздел: {}\n\nВыберите урок:", section_title))
                        .reply_markup(InlineKeyboardMarkup::new(rows))
                        .await?;
                    bot.delete_message(chat_id, msg_id).await?;
                }
            }
            Err(e) => {
                bot.send_message(chat_id, format!("Ошибка: {}", e)).await?;
            }
        }
    } else if let Some(rest) = data.strip_prefix("les:") {
        let parts: Vec<&str> = rest.splitn(2, ':').collect();
        if parts.len() == 2 {
            let si: usize = parts[0].parse().unwrap_or(0);
            let li: usize = parts[1].parse().unwrap_or(0);

            let sections = match lib_course_for_react::read_json_file().map_err(|e| e.to_string()) {
                Ok(s) => s,
                Err(e) => {
                    bot.send_message(chat_id, format!("Ошибка: {}", e)).await?;
                    return Ok(());
                }
            };
            let section = match sections.get(si) {
                Some(s) => s,
                None => { bot.send_message(chat_id, "Раздел не найден").await?; return Ok(()); }
            };
            let lesson = match section.lessons.get(li) {
                Some(l) => l,
                None => { bot.send_message(chat_id, "Урок не найден").await?; return Ok(()); }
            };

            let section_title = section.section_titles.iter()
                .map(|(k, v)| format!("{}: {}", k, v)).collect::<Vec<_>>().join(", ");
            let lesson_title = lesson.lesson_titles.iter()
                .map(|(k, v)| format!("{}: {}", k, v)).collect::<Vec<_>>().join(", ");
            let header = format!("{}\n{}", section_title, lesson_title);
            let transcript = lesson.transcript.clone();

            bot.delete_message(chat_id, msg_id).await?;

            let bot_clone = bot.clone();
            let typing_task = tokio::spawn(async move {
                loop {
                    let _ = bot_clone.send_chat_action(chat_id, ChatAction::Typing).await;
                    tokio::time::sleep(tokio::time::Duration::from_secs(4)).await;
                }
            });

            let chars: Vec<char> = transcript.chars().collect();
            let total_chunks = (chars.len() + 2999) / 3000;

            for (i, chunk) in chars.chunks(3000).enumerate() {
                let chunk_text: String = chunk.iter().collect();
                let mut prompt_text = if total_chunks > 1 {
                    format!("{}\n(Часть {}/{})\n\n{}", header, i + 1, total_chunks, chunk_text)
                } else {
                    format!("{}\n\nТекст:\n{}", header, chunk_text)
                };

                prompt_text.push_str("Кратко опиши тему урока (1–3 предложения), без деталей, только суть. Подробно перечисли, что конкретно разобрали в уроке: какие конструкции / возможности (с пояснениями), какие примеры показали, какие нюансы или особенности упоминались. (это самая важная часть — она заменяет просмотр видео). Сформулируй только критически важные вещи: правила, ограничения, частые ошибки, где это применяется в React. (без очевидных вещей и “воды”). Дай конкретные рекомендации: что стоит попробовать написать самому, какие моменты могут быть сложными, на чем чаще всего “спотыкаются”. ТРЕБОВАНИЯ: Пиши просто и по делу, убирай всё лишнее, не пересказывай дословно текст — объясняй, делай так, чтобы я понял без видео.");

                let response = request_handler::handle_request(
                    "https://llm.api.cloud.yandex.net/foundationModels/v1/completion",
                    json!({
                        "modelUri": cfg.model,
                        "messages": [
                            {
                                "role": "system", 
                                "text": "Ты — опытный преподаватель курса по React.js. Твоя задача — помочь студенту понять материал. Объясняй простым языком, приводи аналогии, выделяй самое важное. НЕ ПЕРЕВОДИ, А ОБЪЯСНЯЙ."
                            },
                            {
                                "role": "user", 
                                "text": prompt_text
                            }
                        ]
                    }),
                    &format!("Api-Key {}", cfg.yandex_api_key)
                ).await;

                match response {
                    Ok(res) => {
                        let response_text = res["result"]["alternatives"][0]["message"]["text"]
                            .as_str()
                            .unwrap_or("Нет ответа от AI")
                            .to_string();
                        let resp_chars: Vec<char> = response_text.chars().collect();
                        for resp_chunk in resp_chars.chunks(4000) {
                            let part: String = resp_chunk.iter().collect();
                            bot.send_message(chat_id, part).await?;
                        }
                    }
                    Err(e) => {
                        error!("Ошибка запроса к AI (урок {}/{}): {}", si, li, e);
                        bot.send_message(chat_id, format!("Ошибка: {}", e)).await?;
                    }
                }
            }
            typing_task.abort();
        }
    }

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().expect("Не удалось загрузить .env файл");
    logger::setup_logger()?;

    info!("—------------------------------");
    info!("Запускаем бота...");

    let token_tg: String = env::var("TOKEN_TG").unwrap_or_else(|_| {
        error!("TOKEN_TG не найден в .env");
        "".to_string()
    });
    let bot = Bot::new(token_tg);
    info!("Телеграмм ТОКЕН инициализирован");

    let cfg = Config {
        promt_yandexgpt_v3: env::var("PROMT_YANDEXGPT_V3").unwrap_or_else(|_| {
            error!("PROMT_YANDEXGPT_V3 не найден в .env");
            "".to_string()
        }),
        skills: env::var("SKILLS").unwrap_or_else(|_| {
            error!("SKILLS не найден в .env");
            "".to_string()
        }),
        model: env::var("MODEL_GPT").unwrap_or_else(|_| {
            error!("MODEL_GPT не найден в .env");
            "".to_string()
        }),
        yandex_api_key: env::var("YANDEX_API_KEY").unwrap_or_else(|_| {
            error!("YANDEX_API_KEY не найден в .env");
            "".to_string()
        }),
        github_link: env::var("GITHUB_LINK").unwrap_or_else(|_| {
            error!("GITHUB_LINK не найден в .env");
            "".to_string()
        }),
        site_link: env::var("SITE_LINK").unwrap_or_else(|_| {
            error!("SITE_LINK не найден в .env");
            "".to_string()
        }),
        verified: env::var("ID_TG")
            .unwrap_or_else(|_| {
                error!("ID_TG не найден в .env");
                "".to_string()
            })
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect(),
        schedule_chat_id: env::var("SCHEDULE_CHAT_ID")
            .unwrap_or_else(|_| {
                error!("SCHEDULE_CHAT_ID не найден в .env");
                "5870295662".to_string()
            })
            .parse()
            .unwrap_or(5870295662),
    };

    let cfg = Arc::new(cfg);
    let cfg_msg = cfg.clone();
    let cfg_cb = cfg.clone();

    tokio::spawn(schedule::tokio_cron_scheduler(bot.clone(), ChatId(cfg.schedule_chat_id)));

    let handler = dptree::entry()
        .branch(Update::filter_message().endpoint(move |bot: Bot, msg: Message| {
            let cfg = cfg_msg.clone();
            async move { message_handler(bot, msg, cfg).await }
        }))
        .branch(Update::filter_callback_query().endpoint(move |bot: Bot, q: CallbackQuery| {
            let cfg = cfg_cb.clone();
            async move { callback_handler(bot, q, cfg).await }
        }));

    Dispatcher::builder(bot, handler)
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;

    Ok(())
}
