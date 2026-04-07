use std::fs::OpenOptions;


pub fn setup_logger() -> Result<(), fern::InitError> {
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(true)
        .open("bot.log")?;

    fern::Dispatch::new()
        .format(move |out, message, _record| {
            out.finish(format_args!(
                "[{}] {}",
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