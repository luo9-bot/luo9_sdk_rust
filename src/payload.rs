use serde::Deserialize;
use serde_json::{Map, Value};

// ── 消息类型 ────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub enum MsgType {
    #[serde(rename = "private")]
    Private,
    #[serde(rename = "group")]
    Group,
    #[serde(other)]
    Other,
}

/// 消息发送者信息
#[derive(Debug, Clone, Deserialize)]
pub struct Sender {
    #[serde(default)]
    pub user_id: u64,
    #[serde(default)]
    pub nickname: String,
    #[serde(default)]
    pub card: String,
    #[serde(default)]
    pub sex: String,
    #[serde(default)]
    pub age: u32,
    #[serde(default)]
    pub area: String,
    #[serde(default)]
    pub level: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub title: String,
}

/// 匿名信息
#[derive(Debug, Clone, Deserialize)]
pub struct Anonymous {
    pub id: u64,
    pub name: String,
    pub flag: String,
}

/// 消息载荷
///
/// 所有新字段都使用 `#[serde(default)]` 以保持向后兼容：
/// - 新版宿主 + 旧版 SDK：新字段被忽略
/// - 旧版宿主 + 新版 SDK：新字段使用默认值
#[derive(Debug, Clone, Deserialize)]
pub struct MessagePayload {
    pub message_type: MsgType,
    pub user_id: u64,
    pub group_id: Option<u64>,
    pub message: String,
    /// 完整原始事件：保留宿主已上报、本 SDK 尚未建模的字段（含 message 数组原文）。
    #[serde(default)]
    pub raw_event: Value,
    /// 其余未知顶层字段：宿主新增字段不必等 SDK 升版就能读到。
    #[serde(flatten)]
    pub extra: Map<String, Value>,
    // ── 新增字段（向后兼容）──
    #[serde(default)]
    pub time: u64,
    #[serde(default)]
    pub self_id: u64,
    #[serde(default)]
    pub message_id: u64,
    #[serde(default)]
    pub message_seq: Option<u64>,
    #[serde(default)]
    pub real_id: Option<u64>,
    #[serde(default)]
    pub real_seq: Option<String>,
    #[serde(default)]
    pub sub_type: SubType,
    #[serde(default)]
    pub font: u32,
    #[serde(default)]
    pub sender: Option<Sender>,
    #[serde(default)]
    pub anonymous: Option<Anonymous>,
    #[serde(default)]
    pub message_format: String,
    /// 原始消息段（图片 URL 和 NapCat 扩展字段不再依赖 raw_message）。
    #[serde(default)]
    pub segments: Vec<crate::segment::Segment>,
    #[serde(default)]
    pub signed_message_id: Option<i64>,
    #[serde(default)]
    pub target_id: Option<u64>,
    #[serde(default)]
    pub post_type: String,
}

// ── 元事件类型 ──────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub enum MetaEventType {
    #[serde(rename = "lifecycle")]
    Lifecycle,
    #[serde(rename = "heartbeat")]
    Heartbeat,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Status {
    pub good: bool,
    pub online: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MetaEventPayload {
    /// 完整原始事件：保留尚未建模的元事件字段。
    #[serde(default)]
    pub raw_event: Value,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
    pub interval: Option<u64>,
    pub meta_event_type: MetaEventType,
    pub sub_type: SubType,
    pub self_id: u64,
    pub status: Option<Status>,
    pub time: u64,
}

// ── 通知类型 ────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub enum NoticeType {
    #[serde(rename = "friend_add")]
    FriendAdd,
    #[serde(rename = "friend_recall")]
    FriendRecall,
    #[serde(rename = "group_admin")]
    GroupAdmin,
    #[serde(rename = "group_ban")]
    GroupBan,
    #[serde(rename = "group_increase")]
    GroupIncrease,
    #[serde(rename = "group_decrease")]
    GroupDecrease,
    #[serde(rename = "group_card")]
    GroupCard,
    #[serde(rename = "group_recall")]
    GroupRecall,
    #[serde(rename = "group_upload")]
    GroupUpload,
    #[serde(rename = "group_title")]
    GroupTitle,
    #[serde(rename = "honor")]
    Honor,
    #[serde(rename = "essence")]
    Essence,
    #[serde(rename = "poke")]
    Poke,
    #[serde(rename = "lucky_king")]
    LuckyKing,
    #[serde(rename = "group_msg_emoji_like")]
    GroupMsgEmojiLike,
    #[serde(rename = "notify")]
    Notify,
    #[serde(other)]
    Unknown,
}

/// 群文件信息
#[derive(Debug, Clone, Deserialize)]
pub struct FileInfo {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub busid: i64,
}

/// 群荣誉类型
#[derive(Debug, Clone, Deserialize)]
pub enum HonorType {
    #[serde(rename = "talkative")]
    Talkative,
    #[serde(rename = "performer")]
    Performer,
    #[serde(rename = "emotion")]
    Emotion,
}

/// 通知载荷
///
/// 所有新字段都使用 `#[serde(default)]` 以保持向后兼容。
#[derive(Debug, Clone, Deserialize)]
pub struct NoticePayload {
    pub notice_type: NoticeType,
    #[serde(default)]
    pub sub_type: SubType,
    #[serde(default)]
    pub user_id: u64,
    #[serde(default)]
    pub group_id: Option<u64>,
    #[serde(default)]
    pub time: u64,
    // ── 新增字段（向后兼容）──
    #[serde(default)]
    pub operator_id: Option<u64>,
    #[serde(default)]
    pub target_id: Option<u64>,
    #[serde(default)]
    pub message_id: Option<u64>,
    #[serde(default)]
    pub file: Option<FileInfo>,
    #[serde(default)]
    pub duration: Option<u64>,
    #[serde(default)]
    pub card_new: Option<String>,
    #[serde(default)]
    pub card_old: Option<String>,
    #[serde(default)]
    pub honor_type: Option<HonorType>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub flag: Option<String>,
    #[serde(default)]
    pub comment: Option<String>,
    /// 完整原始事件：保留未知的通知类型与扩展字段。
    #[serde(default)]
    pub raw_event: Value,
    /// 其余未知顶层字段：宿主新增的通知字段不必等 SDK 升版就能读到。
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

// ── 请求类型 ────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub enum RequestType {
    #[serde(rename = "friend")]
    Friend,
    #[serde(rename = "group")]
    Group,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub enum GroupRequestSubType {
    #[serde(rename = "add")]
    Add,
    #[serde(rename = "invite")]
    Invite,
    #[default]
    #[serde(other)]
    Unknown,
}

/// 请求载荷
#[derive(Debug, Clone, Deserialize)]
pub struct RequestPayload {
    /// 完整原始事件：保留请求事件的扩展字段。
    #[serde(default)]
    pub raw_event: Value,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
    pub request_type: RequestType,
    #[serde(default)]
    pub user_id: u64,
    #[serde(default)]
    pub group_id: Option<u64>,
    #[serde(default)]
    pub comment: String,
    #[serde(default)]
    pub flag: String,
    #[serde(default)]
    pub sub_type: GroupRequestSubType,
    #[serde(default)]
    pub time: u64,
    #[serde(default)]
    pub self_id: u64,
}

// ── 子类型 ──────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize, Default)]
pub enum SubType {
    // Lifecycle
    #[serde(rename = "enable")]
    Enable,
    #[serde(rename = "disable")]
    Disable,
    #[serde(rename = "connect")]
    Connect,
    // Message
    #[serde(rename = "friend")]
    Friend,
    #[serde(rename = "group")]
    GroupTemp,
    #[serde(rename = "group_self")]
    GroupSelf,
    #[serde(rename = "other")]
    Other,
    #[serde(rename = "normal")]
    Normal,
    #[serde(rename = "anonymous")]
    Anonymous,
    #[serde(rename = "notice")]
    Notice,
    // Notice - 管理
    #[serde(rename = "set")]
    Set,
    #[serde(rename = "unset")]
    Unset,
    // Notice - 禁言
    #[serde(rename = "ban")]
    Ban,
    #[serde(rename = "lift_ban")]
    LiftBan,
    #[serde(rename = "unban")]
    Unban,
    // Notice - 成员
    #[serde(rename = "leave")]
    Leave,
    #[serde(rename = "kick")]
    Kick,
    #[serde(rename = "kick_me")]
    KickMe,
    #[serde(rename = "approve")]
    Approve,
    #[serde(rename = "invite")]
    Invite,
    #[serde(rename = "add")]
    Add,
    // Notice - 互动
    #[serde(rename = "poke")]
    Poke,
    #[serde(rename = "lucky_king")]
    LuckyKing,
    // Notice - 荣誉
    #[serde(rename = "talkative")]
    Talkative,
    #[serde(rename = "performer")]
    Performer,
    #[serde(rename = "emotion")]
    Emotion,
    #[serde(rename = "honor")]
    Honor,
    // Notice - 其他
    #[serde(rename = "input_status")]
    InputStatus,
    #[serde(rename = "title")]
    Title,
    #[serde(rename = "profile_like")]
    ProfileLike,
    #[serde(rename = "group_name")]
    GroupName,
    #[serde(rename = "gray_tip")]
    GrayTip,
    #[serde(rename = "disband")]
    Disband,
    // 默认值
    #[default]
    #[serde(other)]
    None,
}

// ── 发送回执载荷 ────────────────────────────────────────────────

/// 发送回执：核心调用 NapCat 发送成功后发布到 `luo9_sent`
///
/// JSON 形如 `{"Sent": {"group_id":..., "user_id":..., "message_id":..., "message":...}}`。
/// 插件用它把自己发出的内容与 message_id 关联起来（撤回等操作的前提）。
#[derive(Debug, Clone, Deserialize, Default)]
pub struct SentPayload {
    /// 完整原始事件：发送回执里宿主新增的字段。
    #[serde(default)]
    pub raw_event: Value,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
    #[serde(default)]
    pub group_id: Option<u64>,
    #[serde(default)]
    pub user_id: u64,
    #[serde(default)]
    pub message_id: u64,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub time: u64,
    #[serde(default)]
    pub signed_message_id: Option<i64>,
    #[serde(default)]
    pub message_format: String,
    #[serde(default)]
    pub segments: Vec<crate::segment::Segment>,
}

// ── 总线载荷 ────────────────────────────────────────────────────

/// 从总线 topic pop 出的 JSON 解析为此枚举
///
/// JSON 格式与 topic 对应关系：
/// - `luo9_message`     → `{"Message": { ... }}`
/// - `luo9_meta_event`  → `{"MetaEvent": { ... }}`
/// - `luo9_notice`      → `{"Notice": { ... }}`
/// - `luo9_request`     → `{"Request": { ... }}`
/// - `luo9_sent`        → `{"Sent": { ... }}`
#[derive(Debug, Deserialize)]
pub enum BusPayload {
    Message(MessagePayload),
    MetaEvent(MetaEventPayload),
    Notice(NoticePayload),
    Request(RequestPayload),
    Sent(SentPayload),
    ApiResponse(crate::napcat::ApiResponse),
}

impl Sender {
    /// 群内展示名称：优先使用群名片，其次使用 QQ 昵称。
    ///
    /// user_id 才是身份标识；昵称和群名片都只是可变的展示属性。
    pub fn display_name(&self) -> &str {
        if !self.card.is_empty() {
            &self.card
        } else if !self.nickname.is_empty() {
            &self.nickname
        } else {
            "群友"
        }
    }

    /// 返回稳定的 AI 身份标签，例如 [QQ:123456|小明]。
    pub fn identity_label(&self) -> String {
        format!("[QQ:{}|{}]", self.user_id, self.display_name())
    }
}

impl MessagePayload {
    /// 原始 OneBot 消息 ID；兼容旧核心只上报正整数的行为。
    pub fn onebot_message_id(&self) -> Option<i64> {
        self.signed_message_id
            .or_else(|| i64::try_from(self.message_id).ok())
    }
    pub fn plain_text(&self) -> String {
        self.message_segments()
            .iter()
            .filter(|segment| segment.kind == "text")
            .filter_map(|segment| segment.data.get("text").and_then(serde_json::Value::as_str))
            .collect()
    }
    pub fn is_at(&self, qq: u64) -> bool {
        self.message_segments().iter().any(|segment| {
            segment.kind == "at"
                && segment.data.get("qq").is_some_and(|value| {
                    value.as_str().is_some_and(|id| id == qq.to_string())
                        || value.as_u64() == Some(qq)
                })
        })
    }

    /// 新核心优先读取 segments，旧核心/字符串格式按 CQ 解析。
    pub fn message_segments(&self) -> std::borrow::Cow<'_, [crate::segment::Segment]> {
        if self.segments.is_empty() {
            std::borrow::Cow::Owned(crate::segment::from_cq(&self.message))
        } else {
            std::borrow::Cow::Borrowed(&self.segments)
        }
    }

    /// 消息发送者的稳定 QQ 身份。
    pub fn sender_id(&self) -> u64 {
        self.sender
            .as_ref()
            .map(|sender| sender.user_id)
            .filter(|&id| id != 0)
            .unwrap_or(self.user_id)
    }

    /// 消息入口提供的发送者展示名称。
    ///
    /// 群名片优先于昵称；不要把返回值作为身份 key。
    pub fn sender_display_name(&self) -> &str {
        self.sender
            .as_ref()
            .map(Sender::display_name)
            .unwrap_or("群友")
    }

    /// 生成可直接用于 AI 上下文的稳定身份标签。
    pub fn sender_identity_label(&self) -> String {
        match &self.sender {
            Some(sender) if sender.user_id != 0 => sender.identity_label(),
            _ => format!("[QQ:{}|{}]", self.user_id, self.sender_display_name()),
        }
    }
}

impl BusPayload {
    /// 从 JSON 字符串解析总线载荷
    pub fn parse(json: &str) -> Option<Self> {
        serde_json::from_str(json).ok()
    }
}

#[cfg(test)]
mod identity_tests {
    use super::*;

    #[test]
    fn structured_segments_and_unknown_event_fields_are_preserved() {
        let payload: MessagePayload = serde_json::from_str(
            r#"{
            "message_type": "group",
            "user_id": 42,
            "group_id": 7,
            "message": "[CQ:text,text=hello]",
            "segments": [
                {"type": "text", "data": {"text": "hello"}},
                {"type": "future_napcat_segment", "data": {"opaque": {"x": 1}}}
            ],
            "raw_event": {"future_event_field": {"nested": true}},
            "future_top_level_field": {"keep": true}
        }"#,
        )
        .expect("payload should parse");
        assert_eq!(payload.segments.len(), 2);
        assert_eq!(payload.segments[1].kind, "future_napcat_segment");
        assert_eq!(payload.segments[1].data["opaque"]["x"], 1);
        assert_eq!(payload.raw_event["future_event_field"]["nested"], true);
        assert_eq!(payload.extra["future_top_level_field"]["keep"], true);
    }

    #[test]
    fn every_payload_keeps_unknown_extension_fields() {
        let meta: MetaEventPayload = serde_json::from_str(
            r#"{"meta_event_type":"heartbeat","sub_type":"","self_id":1,"time":2,
                "raw_event":{"future":1},"future_meta_field":"x"}"#,
        )
        .expect("meta event should parse");
        assert_eq!(meta.raw_event["future"], 1);
        assert_eq!(meta.extra["future_meta_field"], "x");

        let request: RequestPayload = serde_json::from_str(
            r#"{"request_type":"friend","user_id":3,"comment":"hi","flag":"f",
                "raw_event":{"future":2},"future_request_field":true}"#,
        )
        .expect("request should parse");
        assert_eq!(request.raw_event["future"], 2);
        assert_eq!(request.extra["future_request_field"], true);

        let notice: NoticePayload = serde_json::from_str(
            r#"{"notice_type":"poke","user_id":4,"raw_event":{"future":3},
                "future_notice_field":[]}"#,
        )
        .expect("notice should parse");
        assert_eq!(notice.raw_event["future"], 3);
        assert!(notice.extra["future_notice_field"].is_array());
    }

    #[test]
    fn sender_prefers_group_card_over_nickname() {
        let sender = Sender {
            user_id: 10001,
            nickname: "小明".into(),
            card: "群里小明".into(),
            sex: String::new(),
            age: 0,
            area: String::new(),
            level: String::new(),
            role: String::new(),
            title: String::new(),
        };
        assert_eq!(sender.display_name(), "群里小明");
        assert_eq!(sender.identity_label(), "[QQ:10001|群里小明]");
    }

    #[test]
    fn same_nickname_keeps_distinct_qq_identity() {
        let a = Sender {
            user_id: 10001,
            nickname: "小明".into(),
            card: String::new(),
            sex: String::new(),
            age: 0,
            area: String::new(),
            level: String::new(),
            role: String::new(),
            title: String::new(),
        };
        let mut b = a.clone();
        b.user_id = 10002;
        assert_eq!(a.display_name(), b.display_name());
        assert_ne!(a.identity_label(), b.identity_label());
        assert_eq!(a.identity_label(), "[QQ:10001|小明]");
        assert_eq!(b.identity_label(), "[QQ:10002|小明]");
    }

    #[test]
    fn message_sender_falls_back_to_top_level_user_id() {
        let payload: MessagePayload = serde_json::from_str(
            r#"{
            "message_type": "group",
            "user_id": 10003,
            "group_id": 20003,
            "message": "你好"
        }"#,
        )
        .expect("test payload should parse");
        assert_eq!(payload.sender_id(), 10003);
        assert_eq!(payload.sender_display_name(), "群友");
        assert_eq!(payload.sender_identity_label(), "[QQ:10003|群友]");
    }
}
