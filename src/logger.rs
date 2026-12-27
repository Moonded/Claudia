use chrono::Local;
use colored::Colorize;
use std::fmt::Display;

pub fn log(message: impl Display) {
    let timestamp = Local::now().format("%H:%M:%S%.3f");

    println!(
        "[{}] [{}] {}",
        format!("{}", timestamp).dimmed(),
        "INFO".green().bold(),
        message
    );
}

pub fn error(message: impl Display) {
    let timestamp = Local::now().format("%H:%M:%S%.3f");

    eprintln!(
        "[{}] [{}] {}",
        format!("{}", timestamp).dimmed(),
        "ERROR".red().bold(),
        message
    );
}

#[macro_export]
macro_rules! log {
    ($($arg:tt)*) => {
        $crate::logger::log(format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {
        $crate::logger::error(format_args!($($arg)*))
    };
}
