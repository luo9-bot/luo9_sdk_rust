# 更新日志

## [0.8.0-beta.6] - 2026-12-28

### 新增
- 统一日志接口：新增 `luo9_sdk::log` 模块（`LogLevel`、`LogRecord`、`log::info` / `warn` / `error` / `debug` / `trace`）与 `log_trace!` / `log_debug!` / `log_info!` / `log_warn!` / `log_error!` 宏。
- 日志以 `{"level":"...","source":"...","message":"..."}` 发布到 `luo9_log` topic，由宿主并入统一日志管线（控制台、WebUI 日志页与日志文件）；发布失败静默忽略，不影响插件运行。

## [0.8.0-beta.5] - 2026-12-10

### 新增
- 五类载荷（Message / MetaEvent / Notice / Request / Sent）统一带 `raw_event` 与 `extra`：整份原始事件与宿主新增字段都能读到。
- `MsgBuilder::segment` / `MsgBuilder::raw_segment`：任意 OneBot/NapCat 段（含 SDK 未建模的段类型）都能发出去，按 CQ 码编码。
- `docs/napcat-coverage.md`：消息段与事件的覆盖矩阵，以及和真实 NapCat 联调的清单。

### 变更
- 消息段统一为 `MessagePayload.segments`（强类型 `segment::Segment`）；CQ 原文仍由 `message` 提供，不引入 `message_segments` 平行数组。

## [0.8.0-beta.2]

### 新增
- 完善消息发送者身份访问接口：支持稳定 QQ 身份、昵称与群名片展示。
- 为 AI 场景提供统一的 `[QQ:|昵称]` 身份标签。


本文档记录了 luo9_sdk 的所有重要更改。

格式基于 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.0.0/)，
版本号遵循 [语义化版本](https://semver.org/lang/zh-CN/)。

## [0.5.1] - 2026-05-01

更新核心动态库文件

## [0.5.0] - 2026-05-01

### 新增
- **消息总线 (bus) 扩展**：支持多订阅者和阻塞等待
  - `Bus::init()` 初始化总线
  - `Topic::subscribe()` 订阅主题，支持多个订阅者
  - `Topic::publish()` / `publish_fmt()` 发布消息
  - `Topic::pop()` 非阻塞获取消息
  - `Topic::wait_pop()` 阻塞等待消息