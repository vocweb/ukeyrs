#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! すべての OS ブリッジが共有する純粋 Rust のベトナム語入力コアです。このクレートは OS・GUI・ネットワーク・ディスク・ログから独立しています。クライアント間で単語状態を共有せず、キー入力ループ内でセッション作成後に割り当てを行いません。
//! Lõi nhập tiếng Việt thuần Rust dùng chung cho mọi cầu nối hệ điều hành. Crate độc lập với hệ điều hành, GUI, mạng, đĩa và ghi log. Không giữ trạng thái từ dùng chung giữa các client và không cấp phát trong vòng lặp phím sau khi tạo phiên.

mod config;
mod converter;
mod encoding;
mod engine;
mod events;
mod history;
mod limits;
mod macros;
mod output;
mod session;
mod types;
mod zeroize;

pub use config::{CONFIG_SCHEMA_VERSION, ConfigError, TypingConfig};
pub use converter::{Conversion, ConvertOptions, convert};
pub use engine::marks::{CUSTOM_MARKS, CustomMethod, CustomMethodError};
pub use events::{HostCommand, HostEvent, KeyPolicy};
pub use limits::{
    LimitReason, LimitUnit, Limits, MAX_OUTPUT_BYTES, MAX_RAW_KEYS, MAX_TEMP_GRAPHEMES,
    MAX_TEMP_SCALARS, MAX_TEMP_UTF8_BYTES, MAX_TEMP_UTF16_UNITS, TextMetrics,
};
pub use macros::{MAX_MACRO_KEY_CHARS, MAX_MACRO_TEXT_CHARS, MAX_MACROS, MacroError, MacroTable};
pub use output::{CoreOutput, EventOutcome, SessionOutput};
pub use session::Session;
pub use types::{Charset, KeyInput, TypingMethod};

/// Rust コアと C 境界で共有する ABI バージョンです。
/// Phiên bản ABI dùng chung giữa lõi Rust và biên C.
pub const ABI_VERSION: u32 = 1;
