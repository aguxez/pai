mod analyzer;
mod cli;
mod config;
mod error;
mod exporter;
mod pipeline;
mod pose;
mod types;
mod video;
mod visualizer;

use clap::Parser;
use cli::{Cli, ExerciseType};
use config::*;
use error::*;
use exporter::DataExporter;
use pipeline::ProcessingPipeline;
use log::{info, error};
use std::time::Instant;

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Setup logging
    let log_level = if cli.verbose { "debug" } else { "info" };
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(log_level))
        .init();

    info!("PAI - Personal AI Exercise Analyzer (Rust)");
    info!("Video: {}", cli.video_path);
    info!("Exercise: {}", cli.exercise.as_str());

    // Validate input
    if !std::path::Path::new(&cli.video_path).exists() {
        error!("Video file not found: {}", cli.video_path);
        return Err(PaiError::VideoNotFound(cli.video_path));
    }

    if !std::path::Path::new(&cli.model_path).exists() {
        error!("Model file not found: {}", cli.model_path);
        return Err(PaiError::PoseDetectionError(format!(
            "Model not found: {}. Please download RTMPose model first.",
            cli.model_path
        )));
    }

    // Configure pose detection
    let pose_config = PoseConfig {
        model_path: cli.model_path.clone(),
        min_confidence: cli.min_confidence,
        use_gpu: cli.gpu,
    };

    // Configure exercise
    let exercise_config = match cli.exercise {
        ExerciseType::Squat => exercise_config_squat(),
        ExerciseType::BicepCurl => exercise_config_bicep_curl(),
        ExerciseType::Pushup => exercise_config_pushup(),
        ExerciseType::Skullcrusher => exercise_config_skullcrusher(),
    };

    // Create processing pipeline
    info!("Initializing processing pipeline...");
    let start = Instant::now();

    let mut pipeline = ProcessingPipeline::new(
        &cli.video_path,
        &pose_config,
        exercise_config,
    )?;

    // Enable video export if requested
    if !cli.no_video {
        let video_output = format!("{}/annotated_frames", cli.output_dir);
        pipeline = pipeline.with_video_export(&video_output);
        info!("Video export enabled: {}", video_output);
    }

    // Process video
    info!("Processing video frames...");
    let result = pipeline.process()?;

    let elapsed = start.elapsed();
    info!("Processing completed in {:.2}s", elapsed.as_secs_f64());
    
    // Drop pipeline early to avoid ONNX Runtime mutex cleanup issues on macOS
    drop(pipeline);

    // Export results
    info!("Exporting results to: {}", cli.output_dir);
    let exporter = DataExporter::new(&cli.output_dir)?;

    // TODO: Export landmarks if we stored them
    // exporter.export_landmarks_csv(&landmarks, "landmarks.csv")?;

    exporter.export_angles_csv(&result, "angles.csv")?;
    exporter.export_analysis_json(&result, "analysis.json")?;
    exporter.export_summary_report(&result, "report.txt")?;

    // Print summary
    println!("\n{}", "=".repeat(50));
    println!("PROCESSING COMPLETE!");
    println!("{}", "=".repeat(50));
    println!("Total frames: {}", result.video_metadata.total_frames);
    println!("Frames with pose: {}", result.frames_with_pose);
    println!("Detection rate: {:.1}%", result.detection_rate * 100.0);
    println!("Reps detected: {}", result.reps.len());

    if !result.reps.is_empty() {
        let avg_duration: f64 = result.reps.iter()
            .map(|r| r.duration_seconds)
            .sum::<f64>() / result.reps.len() as f64;
        println!("Average rep duration: {:.2}s", avg_duration);
    }

    println!("\nOutput files:");
    println!("  - {}/angles.csv", cli.output_dir);
    println!("  - {}/analysis.json", cli.output_dir);
    println!("  - {}/report.txt", cli.output_dir);

    if !cli.no_video {
        println!("  - {}/annotated_video.mp4", cli.output_dir);
    }

    // Force immediate exit without cleanup to avoid macOS ONNX Runtime mutex bug
    // All data has been successfully saved at this point
    unsafe {
        libc::_exit(0);
    }
}
