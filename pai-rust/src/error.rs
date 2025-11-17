use thiserror::Error;

#[derive(Error, Debug)]
pub enum PaiError {
    #[error("Video file not found: {0}")]
    VideoNotFound(String),

    #[error("Failed to open video: {0}")]
    VideoOpenError(String),

    #[error("Pose detection failed: {0}")]
    PoseDetectionError(String),

    #[error("Invalid joint definition: {0}")]
    InvalidJoint(String),

    #[error("Insufficient landmarks: expected {expected}, got {actual}")]
    InsufficientLandmarks { expected: usize, actual: usize },

    #[error("Export failed: {0}")]
    ExportError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    SerdeError(#[from] serde_json::Error),

    #[error("CSV error: {0}")]
    CsvError(#[from] csv::Error),
}

pub type Result<T> = std::result::Result<T, PaiError>;
