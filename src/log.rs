//! 统一日志接口：插件把结构化日志发布到 `luo9_log`，由宿主统一输出与展示。
//!
//! 线协议是一条 JSON：`{"level":"info","source":"模块路径","message":"文本"}`。
//! 发布失败（例如总线尚未初始化）会被静默忽略，日志不能反过来让插件失败。

use serde::{Deserialize, Serialize};

/// 插件日志 topic：插件 → 宿主
pub const TOPIC_LOG: &str = "luo9_log";

/// 日志级别，序列化为小写字符串，与宿主 tracing 级别对齐
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    /// 线协议里使用的小写级别名
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Trace => "trace",
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

/// 一条统一日志记录，宿主按同一结构解析
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogRecord {
    pub level: LogLevel,
    pub source: String,
    pub message: String,
}

impl LogRecord {
    pub fn new(level: LogLevel, source: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            level,
            source: source.into(),
            message: message.into(),
        }
    }
}

/// 发布一条结构化日志；总线未初始化或发布失败时静默忽略
pub fn emit(level: LogLevel, source: &str, message: &str) {
    let Ok(payload) = serde_json::to_string(&LogRecord::new(level, source, message)) else {
        return;
    };
    let _ = crate::bus::Bus::topic(TOPIC_LOG).publish(&payload);
}

/// 发布 TRACE 级日志
pub fn trace(source: &str, message: &str) {
    emit(LogLevel::Trace, source, message);
}

/// 发布 DEBUG 级日志
pub fn debug(source: &str, message: &str) {
    emit(LogLevel::Debug, source, message);
}

/// 发布 INFO 级日志
pub fn info(source: &str, message: &str) {
    emit(LogLevel::Info, source, message);
}

/// 发布 WARN 级日志
pub fn warn(source: &str, message: &str) {
    emit(LogLevel::Warn, source, message);
}

/// 发布 ERROR 级日志
pub fn error(source: &str, message: &str) {
    emit(LogLevel::Error, source, message);
}

/// 以调用点模块路径为来源发布 TRACE 级日志
#[macro_export]
macro_rules! log_trace {
    ($($arg:tt)*) => {
        $crate::log::trace(module_path!(), &format!($($arg)*))
    };
}

/// 以调用点模块路径为来源发布 DEBUG 级日志
#[macro_export]
macro_rules! log_debug {
    ($($arg:tt)*) => {
        $crate::log::debug(module_path!(), &format!($($arg)*))
    };
}

/// 以调用点模块路径为来源发布 INFO 级日志
#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {
        $crate::log::info(module_path!(), &format!($($arg)*))
    };
}

/// 以调用点模块路径为来源发布 WARN 级日志
#[macro_export]
macro_rules! log_warn {
    ($($arg:tt)*) => {
        $crate::log::warn(module_path!(), &format!($($arg)*))
    };
}

/// 以调用点模块路径为来源发布 ERROR 级日志
#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => {
        $crate::log::error(module_path!(), &format!($($arg)*))
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn record_serializes_to_agreed_wire_format() {
        let record = LogRecord::new(LogLevel::Warn, "plugin_x::mod", "磁盘快满了");
        let json = serde_json::to_string(&record).expect("日志记录应能序列化");
        assert_eq!(
            json,
            r#"{"level":"warn","source":"plugin_x::mod","message":"磁盘快满了"}"#
        );
        let parsed: LogRecord = serde_json::from_str(&json).expect("线协议应能反序列化");
        assert_eq!(parsed, record);
    }

    #[test]
    fn every_level_uses_lowercase_name() {
        assert_eq!(LogLevel::Trace.as_str(), "trace");
        assert_eq!(LogLevel::Debug.as_str(), "debug");
        assert_eq!(LogLevel::Info.as_str(), "info");
        assert_eq!(LogLevel::Warn.as_str(), "warn");
        assert_eq!(LogLevel::Error.as_str(), "error");
    }

    #[test]
    fn emit_publishes_record_on_shared_bus() {
        crate::bus::Bus::init().expect("测试初始化总线不应失败");
        let topic = crate::bus::Bus::topic(TOPIC_LOG);
        let sub_id = topic.subscribe_independent().expect("应能订阅日志 topic");
        info("sdk_log_test", "统一日志联调");

        let deadline = Instant::now() + Duration::from_secs(2);
        let mut received = None;
        while Instant::now() < deadline {
            if let Some(payload) = topic.pop(sub_id) {
                let record: LogRecord =
                    serde_json::from_str(&payload).expect("总线载荷应为日志记录");
                if record.source == "sdk_log_test" && record.message == "统一日志联调" {
                    received = Some(record);
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = topic.unsubscribe(sub_id);
        let record = received.expect("订阅者应收到 SDK 发布的日志");
        assert_eq!(record.level, LogLevel::Info);
    }

    #[test]
    fn macro_uses_call_site_module_path() {
        crate::bus::Bus::init().expect("测试初始化总线不应失败");
        let topic = crate::bus::Bus::topic(TOPIC_LOG);
        let sub_id = topic.subscribe_independent().expect("应能订阅日志 topic");
        crate::log_info!("宏日志 {}", 7);

        let deadline = Instant::now() + Duration::from_secs(2);
        let mut received = None;
        while Instant::now() < deadline {
            if let Some(payload) = topic.pop(sub_id) {
                let record: LogRecord =
                    serde_json::from_str(&payload).expect("总线载荷应为日志记录");
                if record.message == "宏日志 7" {
                    received = Some(record);
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = topic.unsubscribe(sub_id);
        let record = received.expect("订阅者应收到宏发布的日志");
        assert_eq!(record.level, LogLevel::Info);
        assert_eq!(record.source, module_path!());
    }
}
