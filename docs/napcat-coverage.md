# NapCat / OneBot 消息覆盖

本文说明 **luo9_sdk（Rust）** 能建模、能编码什么；哪些能力生效取决于宿主是否把数据转发过来。

## 消息段

| 场景 | SDK 行为 |
|---|---|
| 常见段（text / at / image / reply / face / record / video / file / json / forward / node / music / dice / rps） | `segment` 模块提供 `Segment` 构造器与 `to_cq()`；接收侧由 `MessagePayload.segments` 强类型解析 |
| 其它 OneBot v11 段 | 不必新增枚举变体：`Segment::new(kind, data)`，`data` 是任意 JSON |
| 未知 / 未来的段类型 | `kind` 与嵌套 `data` 原样保留；发送用 `MsgBuilder::raw_segment(kind, data)`，按 CQ 码编码 |
| 收消息的两种形态 | `MessagePayload::message_segments()`：有 `segments` 用 `segments`，否则用 `from_cq(&message)` 反解——旧宿主不用升级 |
| 未知顶层字段 | 五类载荷都带 `#[serde(flatten)] extra`：宿主新增字段不必等 SDK 升版 |
| 原始事件 | `MessagePayload / MetaEventPayload / NoticePayload / RequestPayload / SentPayload` 都有 `raw_event`（缺省 `null`） |

## 事件与动作

SDK 只声明它认识的事件类型；未知 `notice_type` / `request_type` 落到 `Unknown`，未建模字段进 `extra` 或 `raw_event`。
**段编码不等于动作 API**：群成员管理、群文件、请求审批、账号资料等仍需要宿主显式实现。

## 覆盖清单

- [x] 标准段与任意段类型保留（`segment::tests`，含未知段往返）
- [x] 未知顶层字段保留（`payload::identity_tests::every_payload_keeps_unknown_extension_fields`）
- [x] 消息数组与 CQ 字符串两条来源都能成段（`message_segments()`）
- [x] `MsgBuilder::raw_segment` 把任意段编码成 CQ（`message::tests::arbitrary_napcat_segments_can_be_appended`）
- [ ] 与真实 NapCat 版本联调：图片、语音、视频、文件、合并转发、JSON/XML 卡片、扩展通知
- [ ] 把宿主侧事件样本固化成 fixture

单测只验证 SDK 本地的序列化与编码；真正的兼容性需要「宿主 + 真实 NapCat 版本」的联调。
