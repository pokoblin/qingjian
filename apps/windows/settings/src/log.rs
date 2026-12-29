//! 设置程序自己的文件日志：`%LOCALAPPDATA%\Qingjian\logs\settings.<YYYY-MM-DD>.log`，与 Server / DLL 同目录。
//! exe 是 GUI 子系统没有控制台，`eprintln!` 的字全丢；`[general] log_level` 是 off（缺省）时不写。
//! 与 DLL 一样开文件追加一行、失败吞掉，只留最近 7 天（命名与清理在 `qingjian_platform::logs::daily`）。

use std::fmt::Display;
use std::io::Write;
use std::sync::atomic::{AtomicU32, Ordering};

use qingjian_platform::logs::daily::{self, KEEP_DAYS};
use qingjian_platform::{Config, LogLevel};

const PREFIX: &str = "settings";

/// 上次写日志的日子（自 1970 起的天数）；换了天才清一次旧文件。
static LAST_DAY: AtomicU32 = AtomicU32::new(0);

pub(crate) fn warn(message: impl Display) {
    write("WARN", &message.to_string());
}

pub(crate) fn error(message: impl Display) {
    write("ERROR", &message.to_string());
}

/// 这里一次运行写不了几条，每条都现读配置，刚改的级别立刻算数；配置读不了按缺省的 off。
fn enabled() -> bool {
    qingjian_platform::dirs::config_path()
        .and_then(|path| Config::load(&path).ok())
        .is_some_and(|config| config.general.log_level != LogLevel::Off)
}

fn write(level: &str, message: &str) {
    if !enabled() {
        return;
    }
    let Some(dir) = qingjian_platform::dirs::log_dir() else {
        return;
    };
    let now = jiff::ZonedDateTime::now();
    let (year, month, day) = (
        i64::from(now.year()),
        u32::from(now.month().unsigned_abs()),
        u32::from(now.day().unsigned_abs()),
    );
    let today = daily::days_from_civil(year, month, day);
    if LAST_DAY.swap(today, Ordering::Relaxed) != today {
        let _ = std::fs::create_dir_all(&dir);
        daily::prune(&dir, PREFIX, today, KEEP_DAYS);
    }
    let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join(daily::file_name(PREFIX, year, month, day)))
    else {
        return;
    };
    let _ = writeln!(
        file,
        "{} {level} [pid {}] {}",
        now.strftime("%Y-%m-%d %H:%M:%S%.3f"),
        std::process::id(),
        qingjian_platform::logs::secrets::mask(message)
    );
}
