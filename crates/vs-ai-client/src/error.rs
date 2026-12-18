//! Why a request was not sent, or failed.

use std::fmt;

use crate::provider::{Kind, Provider};

#[derive(Debug, Clone, PartialEq)]
pub enum AiError {
    // ---- not sent
    /// AI is off in settings.
    Off,
    /// The organization turned AI off.
    OffByPolicy,
    /// The organization does not allow this provider.
    NotAllowed(Kind),
    /// No provider or model is chosen.
    NotConnected,
    /// The person has not agreed to send text to this provider yet.
    NeedsConsent(Box<Provider>),
    /// More text than the model takes. Never cut silently.
    TooLong {
        tokens: u64,
        limit: u64,
        model: String,
    },
    /// The request would pass the daily cap, in đồng.
    OverCap {
        spent: f64,
        cost: f64,
        cap: f64,
    },
    /// There is a cap but no price to count with.
    NoPrice {
        model: String,
    },
    NoKey(Kind),
    BadUrl,
    // ---- sent, or tried to
    BadKey,
    /// No program answers at a local address.
    NoLocalModel(Kind),
    /// No connection to the provider.
    Offline(String),
    NoSuchModel(String),
    Billing(String),
    Busy,
    Server {
        status: u16,
        message: String,
    },
    /// The answer was not in the expected form.
    BadAnswer(String),
    Storage(String),
    /// Connecting in one step did not finish; says why.
    SignIn(String),
    /// The program is not on this computer.
    NoProgram(Kind),
    /// The program is there but not signed in.
    SignedOut(Kind),
    /// The program said why it could not answer.
    Program(String),
    /// The account's plan cannot be used by other apps.
    NotEligible(Kind),
}

impl AiError {
    pub fn code(&self) -> &'static str {
        match self {
            AiError::Off => "ai_off",
            AiError::OffByPolicy => "ai_off_by_policy",
            AiError::NotAllowed(_) => "provider_not_allowed",
            AiError::NotConnected => "not_connected",
            AiError::NeedsConsent(_) => "needs_consent",
            AiError::TooLong { .. } => "too_long",
            AiError::OverCap { .. } => "over_daily_cap",
            AiError::NoPrice { .. } => "no_price",
            AiError::NoKey(_) => "no_key",
            AiError::BadUrl => "bad_url",
            AiError::BadKey => "bad_key",
            AiError::NoLocalModel(_) => "no_local_model",
            AiError::Offline(_) => "offline",
            AiError::NoSuchModel(_) => "no_such_model",
            AiError::Billing(_) => "billing",
            AiError::Busy => "busy",
            AiError::Server { .. } => "server_error",
            AiError::BadAnswer(_) => "bad_answer",
            AiError::Storage(_) => "storage",
            AiError::SignIn(_) => "sign_in",
            AiError::NoProgram(_) => "no_program",
            AiError::SignedOut(_) => "signed_out",
            AiError::Program(_) => "program_error",
            AiError::NotEligible(_) => "not_eligible",
        }
    }

    /// Message for the person, in Vietnamese.
    pub fn message_vi(&self) -> String {
        match self {
            AiError::Off => "AI đang tắt. Bật trong Cài đặt AI.".into(),
            AiError::OffByPolicy => "Tổ chức của bạn đã tắt tính năng AI.".into(),
            AiError::NotAllowed(k) => format!(
                "Tổ chức của bạn không cho dùng {}. Hãy chọn một mô hình được phép trong Cài đặt AI.",
                k.label()
            ),
            AiError::NotConnected => "Chưa kết nối mô hình. Mở Cài đặt AI để kết nối.".into(),
            AiError::NeedsConsent(p) => {
                format!(
                    "Cần bạn đồng ý trước khi gửi nội dung tới {}.",
                    p.kind.label()
                )
            }
            AiError::TooLong {
                tokens,
                limit,
                model,
            } => format!(
                "Nội dung dài khoảng {} token, vượt giới hạn {} token của mô hình {model}. Hãy làm theo từng chương hoặc chọn mô hình khác.",
                group(*tokens as f64),
                group(*limit as f64)
            ),
            AiError::OverCap { spent, cost, cap } => format!(
                "Vượt trần chi phí hôm nay: đã dùng {} ₫, yêu cầu này khoảng {} ₫, trần {} ₫. Hãy nâng trần trong Cài đặt AI hoặc dùng mô hình trên máy.",
                group(*spent),
                group(*cost),
                group(*cap)
            ),
            AiError::NoPrice { model } => format!(
                "Bạn đã đặt trần chi phí nhưng chưa nhập giá của mô hình {model}, nên không tính được. Nhập giá trong Cài đặt AI hoặc bỏ trần."
            ),
            AiError::NoKey(k) => format!(
                "Chưa có khóa API của {}. Nhập khóa trong Cài đặt AI.",
                k.label()
            ),
            AiError::BadUrl => {
                "Địa chỉ không hợp lệ. Địa chỉ ngoài máy phải bắt đầu bằng https://.".into()
            }
            AiError::BadKey => "Khóa không hợp lệ hoặc đã bị thu hồi.".into(),
            AiError::NoLocalModel(k) => format!(
                "Không tìm thấy mô hình trên máy: {} chưa chạy hoặc chưa tải mô hình nào.",
                k.label()
            ),
            AiError::Offline(host) => {
                format!("Không kết nối được tới {host}. Kiểm tra mạng rồi thử lại.")
            }
            AiError::NoSuchModel(m) => format!(
                "Nhà cung cấp không có mô hình {m}, hoặc tài khoản của bạn không dùng được."
            ),
            AiError::Billing(m) => {
                format!("Tài khoản ở nhà cung cấp hết tiền hoặc hết hạn mức. {m}")
            }
            AiError::Busy => {
                "Nhà cung cấp đang quá tải hoặc bạn gửi quá nhanh. Đợi một lát rồi thử lại.".into()
            }
            AiError::Server { status, message } => {
                format!("Nhà cung cấp báo lỗi {status}. {message}")
            }
            AiError::BadAnswer(m) => format!("Câu trả lời của mô hình không đọc được ({m})."),
            AiError::Storage(m) | AiError::SignIn(m) => m.clone(),
            AiError::NoProgram(_) => "Chưa tìm thấy Claude Code trên máy. Cài Claude Code theo hướng dẫn, rồi bấm Kiểm tra lại.".into(),
            AiError::SignedOut(Kind::ChatGpt) => "Phiên đăng nhập ChatGPT đã hết. Bấm Tiếp tục với ChatGPT để đăng nhập lại.".into(),
            AiError::SignedOut(_) => "Claude Code chưa đăng nhập. Bấm Đăng nhập, vào tài khoản Claude của bạn trên trang mở ra, rồi bấm Kiểm tra lại.".into(),
            AiError::Program(m) => format!("Claude Code báo lỗi: {m}"),
            AiError::NotEligible(_) => "Tài khoản ChatGPT này chưa dùng được gói trong ứng dụng khác. Cần gói Plus hoặc Pro, và tổ chức (nếu có) phải cho phép.".into(),
        }
    }
}

impl fmt::Display for AiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message_vi())
    }
}

impl std::error::Error for AiError {}

/// A whole number with dots between thousands, as Vietnamese writes it.
pub fn group(n: f64) -> String {
    let digits = format!("{:.0}", n.max(0.0));
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    out
}
