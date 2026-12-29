#[derive(Debug, uniffi::Error)]
pub enum KotoJpError {
    Database { msg: String },
    Json { msg: String },
    Io { msg: String },
    InvalidInput { msg: String },
}

impl std::fmt::Display for KotoJpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let msg = match self {
            Self::Database { msg }
            | Self::Json { msg }
            | Self::Io { msg }
            | Self::InvalidInput { msg } => msg,
        };
        f.write_str(msg)
    }
}

impl std::error::Error for KotoJpError {}

impl From<rusqlite::Error> for KotoJpError {
    fn from(err: rusqlite::Error) -> Self {
        let code = match &err {
            rusqlite::Error::SqliteFailure(e, _) => format!("{:?}", e.code),
            rusqlite::Error::QueryReturnedNoRows => "NoRows".into(),
            rusqlite::Error::InvalidColumnType(..) => "InvalidColumnType".into(),
            rusqlite::Error::InvalidColumnName(..) => "InvalidColumnName".into(),
            _ => "DbError".into(),
        };
        Self::Database {
            msg: format!("Không thể truy cập dữ liệu học tập ({code}). Vui lòng thử lại."),
        }
    }
}

impl From<serde_json::Error> for KotoJpError {
    fn from(err: serde_json::Error) -> Self {
        let cat = match err.classify() {
            serde_json::error::Category::Io => "Io",
            serde_json::error::Category::Syntax => "Syntax",
            serde_json::error::Category::Data => "Data",
            serde_json::error::Category::Eof => "Eof",
        };
        Self::Json {
            msg: format!("Định dạng tệp dữ liệu không hợp lệ ({cat})."),
        }
    }
}

impl From<std::io::Error> for KotoJpError {
    fn from(err: std::io::Error) -> Self {
        let kind = format!("{:?}", err.kind());
        Self::Io {
            msg: format!("Không thể đọc hoặc ghi tệp dữ liệu ({kind})."),
        }
    }
}
