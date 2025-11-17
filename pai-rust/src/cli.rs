use clap::{Parser, ValueEnum};

#[derive(Parser)]
#[command(name = "pai")]
#[command(about = "Personal AI Exercise Analyzer - Rust Edition", long_about = None)]
#[command(version)]
pub struct Cli {
    /// Path to input video file
    #[arg(value_name = "VIDEO")]
    pub video_path: String,

    /// Type of exercise being performed
    #[arg(short, long, value_enum, default_value = "squat")]
    pub exercise: ExerciseType,

    /// Output directory for results
    #[arg(short, long, default_value = "data/output")]
    pub output_dir: String,

    /// Path to RTMPose ONNX model
    #[arg(short, long, default_value = "models/rtmpose-s.onnx")]
    pub model_path: String,

    /// Minimum confidence threshold for pose detection (0.0-1.0)
    #[arg(long, default_value = "0.5")]
    pub min_confidence: f32,

    /// Skip video output generation (faster processing)
    #[arg(long)]
    pub no_video: bool,

    /// Enable GPU acceleration (requires CUDA)
    #[arg(long)]
    pub gpu: bool,

    /// Verbose logging
    #[arg(short, long)]
    pub verbose: bool,
}

#[derive(Debug, Clone, ValueEnum)]
pub enum ExerciseType {
    Squat,
    BicepCurl,
    Pushup,
    Skullcrusher,
}

impl ExerciseType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ExerciseType::Squat => "squat",
            ExerciseType::BicepCurl => "bicep_curl",
            ExerciseType::Pushup => "pushup",
            ExerciseType::Skullcrusher => "skullcrusher",
        }
    }
}