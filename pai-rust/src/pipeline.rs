use crate::{
    analyzer::JointAnalyzer,
    config::*,
    error::*,
    pose::PoseDetector,
    types::*,
    video::VideoProcessor,
    visualizer::{Visualizer, VideoOutputWriter},
};
use indicatif::{ProgressBar, ProgressStyle};
use log::info;
use std::path::Path;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

pub struct ProcessingPipeline {
    video_processor: VideoProcessor,
    pose_detector: PoseDetector,
    joint_analyzer: JointAnalyzer,
    exercise_config: ExerciseConfig,
    output_video: bool,
    output_path: Option<String>,
}

impl ProcessingPipeline {
    pub fn new<P: AsRef<Path>>(
        video_path: P,
        pose_config: &PoseConfig,
        exercise_config: ExerciseConfig,
    ) -> Result<Self> {
        let video_processor = VideoProcessor::new(video_path)?;
        let fps = video_processor.metadata().fps;

        Ok(Self {
            video_processor,
            pose_detector: PoseDetector::new(pose_config)?,
            joint_analyzer: JointAnalyzer::new(fps),
            exercise_config,
            output_video: false,
            output_path: None,
        })
    }

    /// Enable video export with output path
    pub fn with_video_export<P: AsRef<Path>>(mut self, output_path: P) -> Self {
        self.output_video = true;
        self.output_path = Some(output_path.as_ref().to_string_lossy().to_string());
        self
    }

    pub fn process(&mut self) -> Result<AnalysisResult> {
        let metadata = self.video_processor.metadata().clone();
        let total_frames = metadata.total_frames;

        // Setup progress bar
        let pb = ProgressBar::new(total_frames as u64);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("[{elapsed_precise}] {bar:40.cyan/blue} {pos}/{len} frames ({eta})")
                .unwrap()
                .progress_chars("=>-")
        );

        let mut frames_with_pose = 0;
        let mut frames_without_pose = 0;
        let mut all_landmarks = Vec::new();
        let mut all_frames = Vec::new();

        // Setup video export if enabled
        let mut video_writer = if self.output_video {
            let output_path = self.output_path.as_ref()
                .unwrap_or(&"data/output/annotated_video.mp4".to_string());
            Some(VideoOutputWriter::new(
                output_path,
                metadata.width,
                metadata.height,
                metadata.fps,
            )?)
        } else {
            None
        };

        let visualizer = if self.output_video {
            Some(Visualizer::new(metadata.width, metadata.height))
        } else {
            None
        };

        // Process each frame
        for result in self.video_processor.frames() {
            let (frame_num, frame) = result?;

            if let Some(mut landmarks) = self.pose_detector.detect(&frame)? {
                landmarks.timestamp = frame_num as f64 / metadata.fps;

                self.joint_analyzer.add_frame(landmarks.landmarks.clone(), frame_num);
                
                // Store for video export
                if self.output_video {
                    all_frames.push(frame.clone());
                    all_landmarks.push(landmarks.clone());
                }
                
                frames_with_pose += 1;
            } else {
                // Store frame even without landmarks
                if self.output_video {
                    all_frames.push(frame.clone());
                    all_landmarks.push(PoseLandmarks {
                        frame_number: frame_num,
                        timestamp: frame_num as f64 / metadata.fps,
                        landmarks: Vec::new(),
                    });
                }
                frames_without_pose += 1;
            }

            pb.inc(1);
        }

        pb.finish_with_message("Processing complete!");

        // Export annotated video if enabled
        if let (Some(mut writer), Some(viz)) = (video_writer.as_mut(), visualizer.as_ref()) {
            info!("Exporting annotated frames...");
            let export_pb = ProgressBar::new(all_frames.len() as u64);
            export_pb.set_style(
                ProgressStyle::default_bar()
                    .template("[{elapsed_precise}] {bar:40.green/blue} {pos}/{len} frames")
                    .unwrap()
                    .progress_chars("=>-")
            );

            for (i, frame) in all_frames.iter().enumerate() {
                let landmarks = if !all_landmarks[i].landmarks.is_empty() {
                    Some(&all_landmarks[i])
                } else {
                    None
                };

                // Create annotated frame
                let annotated = viz.annotate_frame(frame, landmarks);
                let dynamic_img = image::DynamicImage::ImageRgba8(annotated);

                writer.write_frame(&dynamic_img, landmarks, &[])?;
                export_pb.inc(1);
            }

            export_pb.finish_with_message("Export complete!");
            writer.finish()?;
        }

        // Perform analysis
        info!("Analyzing joint angles and movement patterns...");
        let analysis = self.analyze(&metadata, frames_with_pose, frames_without_pose)?;

        Ok(analysis)
    }

    fn analyze(
        &self,
        metadata: &VideoMetadata,
        frames_with_pose: usize,
        frames_without_pose: usize,
    ) -> Result<AnalysisResult> {
        let mut joint_angles = HashMap::new();
        let mut angle_statistics = HashMap::new();

        // Calculate angles for each primary joint
        for &joint_name in &self.exercise_config.primary_joints {
            if let Some(joint_def) = JOINT_DEFINITIONS.iter().find(|j| j.name == joint_name) {
                let angles = self.joint_analyzer.get_joint_angle_series(joint_def)?;
                let stats = AngleStatistics {
                    mean: angles.iter().map(|&v| v as f64).sum::<f64>() / angles.len() as f64,
                    min: angles.iter().cloned().fold(f32::INFINITY, f32::min) as f64,
                    max: angles.iter().cloned().fold(f32::NEG_INFINITY, f32::max) as f64,
                    std_dev: 0.0, // TODO: Implement proper std dev calculation
                    range_of_motion: (angles.iter().cloned().fold(f32::NEG_INFINITY, f32::max) 
                                      - angles.iter().cloned().fold(f32::INFINITY, f32::min)) as f64,
                };

                joint_angles.insert(joint_name.to_string(), angles);
                angle_statistics.insert(joint_name.to_string(), stats);
            }
        }

        // Detect repetitions (placeholder)
        let reps = Vec::new();

        // Calculate symmetry (placeholder)
        let symmetry_scores = HashMap::new();

        Ok(AnalysisResult {
            video_metadata: metadata.clone(),
            frames_with_pose,
            frames_without_pose,
            detection_rate: frames_with_pose as f64 / metadata.total_frames as f64,
            reps,
            joint_angles,
            angle_statistics,
            symmetry_scores,
            exercise_type: self.exercise_config.name.clone(),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResult {
    pub video_metadata: VideoMetadata,
    pub frames_with_pose: usize,
    pub frames_without_pose: usize,
    pub detection_rate: f64,
    pub reps: Vec<RepInfo>,
    pub joint_angles: HashMap<String, Vec<f32>>,
    pub angle_statistics: HashMap<String, AngleStatistics>,
    pub symmetry_scores: HashMap<String, f32>,
    pub exercise_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AngleStatistics {
    pub mean: f64,
    pub min: f64,
    pub max: f64,
    pub std_dev: f64,
    pub range_of_motion: f64,
}