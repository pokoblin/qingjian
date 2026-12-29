use serde::{Deserialize, Serialize};

use crate::i18n::tr;

/// 运行日志级别。缺省不写；info 不含用户敲的内容；debug 会把敲的拼音与上屏的文字记进日志，只在配合排查问题时开。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    /// 不写。
    #[default]
    Off,

    /// 只记启动、加载、错误与配置变化。
    Info,

    /// 逐键、逐次上屏都记。
    Debug,
}

impl LogLevel {
    /// 全部取值，设置界面按这个顺序列出。
    pub const ALL: [Self; 3] = [Self::Off, Self::Info, Self::Debug];

    /// 界面上的名字。
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => tr("log_level.off"),
            Self::Info => tr("log_level.info"),
            Self::Debug => tr("log_level.debug"),
        }
    }

    /// 配置文件里的写法，也是 `tracing` 过滤器认的写法。
    pub fn key(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Info => "info",
            Self::Debug => "debug",
        }
    }
}
