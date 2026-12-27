use std::fmt;

/// Điều đã hỏng, theo cách người dùng có thể xử lý. Chi tiết kỹ thuật chỉ để ghi log.
#[derive(Debug)]
pub enum Error {
    NotFound(String),
    Unreadable(String),
    ReadOnly(String),
    DiskFull(String),
    NewerVersion,
    Other(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        use std::io::ErrorKind::*;
        let text = error.to_string();
        match error.kind() {
            NotFound => Error::NotFound(text),
            PermissionDenied | ReadOnlyFilesystem => Error::ReadOnly(text),
            StorageFull | QuotaExceeded => Error::DiskFull(text),
            _ => Error::Other(text),
        }
    }
}
