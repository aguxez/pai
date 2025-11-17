use crate::{error::*, pipeline::AnalysisResult};
use csv::Writer;
use serde_json;
use std::fs::File;
use std::path::{Path, PathBuf};

pub struct DataExporter {
    output_dir: PathBuf,
}

impl DataExporter {
    pub fn new<P: AsRef<Path>>(output_dir: P) -> Result<Self> {
        let path = output_dir.as_ref().to_path_buf();
        std::fs::create_dir_all(&path)?;

        Ok(Self { output_dir: path })
    }

    pub fn export_angles_csv(
        &self,
        result: &AnalysisResult,
        filename: &str,
    ) -> Result<()> {
        let path = self.output_dir.join(filename);
        let file = File::create(path)?;
        let mut writer = Writer::from_writer(file);

        // Header
        let mut header = vec!["frame".to_string(), "timestamp".to_string()];
        header.extend(result.joint_angles.keys().cloned());
        writer.write_record(&header)?;

        // Data rows
        let frame_count = result.joint_angles.values().next().map(|v| v.len()).unwrap_or(0);

        for frame_num in 0..frame_count {
            let mut row = vec![
                frame_num.to_string(),
                format!("{:.3}", frame_num as f64 / result.video_metadata.fps),
            ];

            for joint_name in result.joint_angles.keys() {
                if let Some(angles) = result.joint_angles.get(joint_name) {
                    if frame_num < angles.len() {
                        row.push(format!("{:.2}", angles[frame_num]));
                    } else {
                        row.push(String::new());
                    }
                }
            }

            writer.write_record(&row)?;
        }

        writer.flush()?;
        Ok(())
    }

    pub fn export_analysis_json(
        &self,
        result: &AnalysisResult,
        filename: &str,
    ) -> Result<()> {
        let path = self.output_dir.join(filename);
        let file = File::create(path)?;
        serde_json::to_writer_pretty(file, result)
            .map_err(|e| PaiError::ExportError(e.to_string()))?;
        Ok(())
    }

    pub fn export_summary_report(
        &self,
        result: &AnalysisResult,
        filename: &str,
    ) -> Result<()> {
        let path = self.output_dir.join(filename);
        let mut report = String::new();

        report.push_str(&"=".repeat(50));
        report.push_str("\nEXERCISE ANALYSIS REPORT\n");
        report.push_str(&"=".repeat(50));
        report.push_str("\n\n");

        // Video metadata
        report.push_str("VIDEO INFORMATION\n");
        report.push_str(&"-".repeat(20));
        report.push_str(&format!("\nDuration: {:.1}s\n", result.video_metadata.duration_seconds));
        report.push_str(&format!("FPS: {:.1}\n", result.video_metadata.fps));
        report.push_str(&format!("Resolution: {}x{}\n",
                                 result.video_metadata.width,
                                 result.video_metadata.height));
        report.push_str(&format!("Total Frames: {}\n\n", result.video_metadata.total_frames));

        // Detection stats
        report.push_str("DETECTION STATISTICS\n");
        report.push_str(&"-".repeat(20));
        report.push_str(&format!("\nFrames with pose: {}\n", result.frames_with_pose));
        report.push_str(&format!("Frames without pose: {}\n", result.frames_without_pose));
        report.push_str(&format!("Detection rate: {:.1}%\n\n", result.detection_rate * 100.0));

        // Reps
        report.push_str("REPETITION ANALYSIS\n");
        report.push_str(&"-".repeat(20));
        report.push_str(&format!("\nExercise: {}\n", result.exercise_type));
        report.push_str(&format!("Total Reps: {}\n", result.reps.len()));

        if !result.reps.is_empty() {
            let avg_duration: f64 = result.reps.iter()
                .map(|r| r.duration_seconds)
                .sum::<f64>() / result.reps.len() as f64;
            report.push_str(&format!("Average Duration: {:.2}s\n\n", avg_duration));
        }

        // Joint angles
        report.push_str("JOINT ANGLE STATISTICS\n");
        report.push_str(&"-".repeat(25));
        report.push_str("\n");

        for (joint_name, stats) in &result.angle_statistics {
            report.push_str(&format!("\n{}:\n", joint_name.to_uppercase()));
            report.push_str(&format!("  Mean: {:.1}°\n", stats.mean));
            report.push_str(&format!("  Min: {:.1}°\n", stats.min));
            report.push_str(&format!("  Max: {:.1}°\n", stats.max));
            report.push_str(&format!("  Range of Motion: {:.1}°\n", stats.range_of_motion));
            report.push_str(&format!("  Std Dev: {:.1}°\n", stats.std_dev));
        }

        std::fs::write(path, report)?;
        Ok(())
    }
}
