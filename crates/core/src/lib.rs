//! Xử lý ảnh của MauPhim: đọc ảnh, áp thông số, xuất JPEG. Không có giao diện, không dùng mạng.

pub mod areas;
pub mod auto;
pub mod best;
pub mod colours;
pub mod crop;
pub mod curves;
pub mod detail;
pub mod develop;
pub mod edits;
mod error;
pub mod export;
pub mod film;
pub mod focus;
pub mod folder;
pub mod heal;
pub mod lang;
pub mod lens;
pub mod looks;
pub mod marks;
pub mod measure;
pub mod photo;
pub mod seen;

pub use error::Error;
pub type Result<T> = std::result::Result<T, Error>;
