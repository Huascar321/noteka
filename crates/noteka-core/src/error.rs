use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub type Result<T> = std::result::Result<T, CoreError>;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    ValidationError,
    NotFound,
    RevisionConflict,
    WorkspaceBusy,
    StorageError,
    UnsupportedWorkspaceVersion,
    UnsupportedDocumentFormat,
    UnsupportedTemplateFormat,
    InvalidBackup,
    DestinationNotEmpty,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CoreError {
    pub code: ErrorCode,
    pub message: String,
    pub details: Value,
}

impl CoreError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            details: json!({}),
        }
    }
    pub fn validation(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::ValidationError, message)
    }
    pub fn exit_code(&self) -> i32 {
        match self.code {
            ErrorCode::ValidationError
            | ErrorCode::DestinationNotEmpty
            | ErrorCode::InvalidBackup => 2,
            ErrorCode::NotFound => 3,
            ErrorCode::RevisionConflict | ErrorCode::WorkspaceBusy => 4,
            ErrorCode::StorageError => 5,
            ErrorCode::UnsupportedWorkspaceVersion
            | ErrorCode::UnsupportedDocumentFormat
            | ErrorCode::UnsupportedTemplateFormat => 6,
        }
    }
}
impl From<rusqlite::Error> for CoreError {
    fn from(error: rusqlite::Error) -> Self {
        match error {
            rusqlite::Error::SqliteFailure(ref e, _)
                if e.code == rusqlite::ErrorCode::OperationInterrupted =>
            {
                let mut error = Self::new(
                    ErrorCode::StorageError,
                    "The SQLite operation was interrupted.",
                );
                error.details = json!({"sqlite_interrupt":true});
                error
            }
            rusqlite::Error::SqliteFailure(ref e, _)
                if matches!(
                    e.code,
                    rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked
                ) =>
            {
                Self::new(
                    ErrorCode::WorkspaceBusy,
                    "The workspace is busy. Try again.",
                )
            }
            rusqlite::Error::QueryReturnedNoRows => Self::new(
                ErrorCode::NotFound,
                "The resource was not found in this workspace.",
            ),
            _ => Self::new(
                ErrorCode::StorageError,
                "The SQLite operation could not be completed.",
            ),
        }
    }
}
impl From<std::io::Error> for CoreError {
    fn from(_: std::io::Error) -> Self {
        Self::new(
            ErrorCode::StorageError,
            "Could not access local storage.",
        )
    }
}
impl From<serde_json::Error> for CoreError {
    fn from(_: serde_json::Error) -> Self {
        Self::validation("Invalid JSON or unsupported fields.")
    }
}
