//! 按天滚动的日志文件，写第一条时才建目录与文件：运行日志关着时磁盘上什么都不留。

use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::fmt::MakeWriter;

pub struct LazyLogFile {
    dir: PathBuf,

    keep_days: usize,

    /// 建不出来记 `None`，之后不再试。
    appender: OnceLock<Option<RollingFileAppender>>,
}

impl LazyLogFile {
    pub fn new(dir: PathBuf, keep_days: usize) -> Self {
        Self {
            dir,
            keep_days,
            appender: OnceLock::new(),
        }
    }

    fn open(&self) -> Option<RollingFileAppender> {
        std::fs::create_dir_all(&self.dir).ok()?;
        RollingFileAppender::builder()
            .rotation(Rotation::DAILY)
            .filename_prefix("ime")
            .filename_suffix("log")
            .max_log_files(self.keep_days)
            .build(&self.dir)
            .ok()
    }
}

impl<'a> MakeWriter<'a> for LazyLogFile {
    type Writer = Box<dyn Write + 'a>;

    fn make_writer(&'a self) -> Self::Writer {
        match self.appender.get_or_init(|| self.open()) {
            Some(appender) => Box::new(appender.make_writer()),
            None => Box::new(std::io::sink()),
        }
    }
}
