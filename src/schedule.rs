use chrono::Datelike;
use chrono::offset::Local;
use tokio_cron_scheduler::{Job, JobScheduler};
use teloxide::{Bot, prelude::Requester, types::ChatId};


const SCHEDULE_MONDAY: &str = "
1 — 📚 Программирование на языке Java\n   • Тип: лекция\n   • Преподаватель: Муродов М.К.\n\n
2 — 💻 Программирование на языке Java\n   • Тип: практика\n   • Преподаватель: Муродос М.К.";
const SCHEDULE_TUESDAY: &str = "
1 — 🔎 Тахлили системави\n   • Тип: лекция\n   • Преподаватель: Шокирова М.М.\n\n\
2 — 🔎 Тахлили системави\n   • Тип: кмро\n   • Преподаватель: Шокирова М.М.\n\n\
3 — 🌐 Программирование на языке серверов\n   • Тип: лекция\n   • Преподаватель: Баховадинув Ч.Х.\n\n\
4 — 💻 Программирование на языке серверов\n   • Тип: практика\n   • Преподаватель: Баховадинув Ч.Х.";
const SCHEDULE_WEDNESDAY: &str = "
1 — 📊 Технология UML\n   • Тип: лекция\n   • Преподаватель: Курбонова Ш.Р.\n\n\
2 — 📊 Технология UML\n   • Тип: кмро\n   • Преподаватель: Курбонова Ш.Р.\n\n\
3 — 🐍 Программирование на Python\n   • Тип: лекция\n   • Преподаватель: Шарипов Х.Б.\n\n\
4 — 💻 Программирование на Python\n   • Тип: практика\n   • Преподаватель: Шарипов Х.Б.";
const SCHEDULE_THURSDAY: &str = "
1 — 🌐 Программирование на языке серверов\n   • Тип: кмро\n   • Преподаватель: Баховадинув Ч.Х.\n\n\
2 — 🌐 Программирование на языке серверов\n   • Тип: лекция\n   • Преподаватель: Баховадинув Ч.Х.\n\n\
3 — 💾 Программирование на VBA\n   • Тип: кмро\n   • Преподаватель: Ахмедова Г.Т.\n\n\
4 — 💾 Программирование на VBA\n   • Тип: кмро\n   • Преподаватель: Ахмедова Г.Т.\n\n\
5 — ⚙️ Операционные системы\n   • Тип: лекция\n   • Преподаватель: Пулотов Б.Б.";
const SCHEDULE_FRIDAY: &str = "
1 — 🕊️ Соати тарбияви\n   • Преподаватель: Шарипов Х.Б.\n\n\
2 — 🐍 Программирование на Python\n   • Тип: кмро\n   • Преподаватель: Шарипов Х.Б.\n\n\
3 — 🐍 Программирование на Python\n   • Тип: кмро\n   • Преподаватель: Шарипов Х.Б.\n\n\
4 — 📚 Программирование на языке Java\n   • Тип: кмро\n   • Преподаватель: Муродос М.К.";

enum Day {
        Monday,
        Tuesday,
        Wednesday,
        Thursday,
        Friday,
        Saturday,
        Sunday,
}

pub fn get_schedule() -> String {
        let today: chrono::DateTime<Local> = Local::now();
        let day_of_week: chrono::Weekday = today.weekday();

        let day: Day = match day_of_week {
                chrono::Weekday::Mon => Day::Monday,
                chrono::Weekday::Tue => Day::Tuesday,
                chrono::Weekday::Wed => Day::Wednesday,
                chrono::Weekday::Thu => Day::Thursday,
                chrono::Weekday::Fri => Day::Friday,
                chrono::Weekday::Sat => Day::Saturday,
                chrono::Weekday::Sun => Day::Sunday,
        };

        match day {
                Day::Monday => SCHEDULE_MONDAY.into(),
                Day::Tuesday => SCHEDULE_TUESDAY.into(),
                Day::Wednesday => SCHEDULE_WEDNESDAY.into(),
                Day::Thursday => SCHEDULE_THURSDAY.into(),
                Day::Friday => SCHEDULE_FRIDAY.into(),
                Day::Saturday => "Сегодня выходной".into(),
                Day::Sunday => "Сегодня выходной".into(),
        }
}

pub fn get_all_schedules() -> String {
        format!(
                "Понедельник:\n{}\n\nВторник:\n{}\n\nСреда:\n{}\n\nЧетверг:\n{}\n\nПятница:\n{}",
                SCHEDULE_MONDAY, SCHEDULE_TUESDAY, SCHEDULE_WEDNESDAY, SCHEDULE_THURSDAY, SCHEDULE_FRIDAY
        )
}

pub async fn tokio_cron_scheduler(bot: Bot, chat_id: ChatId) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let sched = JobScheduler::new().await?; // Создаем новый планировщик задач
        sched.add(
                Job::new_async("0 0 10, 12 * * *", move |_uuid, _l| {
                        let bot = bot.clone();
                        let chat_id = chat_id.clone();
                        Box::pin(async move {
                                let schedule = get_schedule(); // Получаем расписание на сегодня
                                if let Err(e) = bot.send_message(chat_id, schedule).await {
                                        eprintln!("Ошибка отправки расписания: {}", e);
                                }
                        }) // Код задачи, которая будет выполняться по расписанию
                })? // Добавляем задачу, которая будет выполняться каждый день в 10:00 и 12:00
        ).await?;
        sched.start().await?;
        // Держим планировщик живым
        loop {
                tokio::time::sleep(tokio::time::Duration::from_secs(3600)).await; // Спим час, чтобы не занимать ресурсы
        }
}