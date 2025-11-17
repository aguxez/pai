use crate::{error::*, types::*};
use image::{DynamicImage, Rgba, RgbaImage};
use imageproc::drawing::{draw_line_segment_mut, draw_filled_circle_mut};
use log::{info, warn};
use std::path::Path;

/// Visualizer for drawing pose landmarks and skeleton on frames
pub struct Visualizer {
    width: u32,
    height: u32,
}

impl Visualizer {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// Draw skeleton connections between landmarks
    pub fn draw_skeleton(
        &self,
        image: &mut RgbaImage,
        landmarks: &PoseLandmarks,
    ) {
        // COCO skeleton connections
        let connections = &[
            (15, 13), (13, 11), (16, 14), (14, 12), (11, 12),  // Arms and shoulders
            (5, 7), (7, 9), (6, 8), (8, 10),                    // Lower arms
            (5, 6),                                              // Upper arms
            (5, 11), (6, 12), (11, 12),                         // Torso
            (11, 13), (12, 14),                                 // Hips to knees
            (13, 15), (14, 16),                                 // Knees to ankles
        ];

        let line_color = Rgba([0, 255, 0, 255]); // Green lines

        for &(start_idx, end_idx) in connections {
            if start_idx < landmarks.landmarks.len() && end_idx < landmarks.landmarks.len() {
                let start = &landmarks.landmarks[start_idx];
                let end = &landmarks.landmarks[end_idx];

                // Only draw if both landmarks have sufficient confidence
                if start.confidence > 0.3 && end.confidence > 0.3 {
                    draw_line_segment_mut(
                        image,
                        (start.x, start.y),
                        (end.x, end.y),
                        line_color,
                    );
                }
            }
        }
    }

    /// Draw landmark points as circles
    pub fn draw_landmarks(
        &self,
        image: &mut RgbaImage,
        landmarks: &PoseLandmarks,
    ) {
        for landmark in &landmarks.landmarks {
            if landmark.confidence > 0.3 {
                let color = if landmark.confidence > 0.7 {
                    Rgba([255, 0, 0, 255]) // Red for high confidence
                } else {
                    Rgba([255, 165, 0, 255]) // Orange for medium confidence
                };

                draw_filled_circle_mut(
                    image,
                    (landmark.x as i32, landmark.y as i32),
                    5,
                    color,
                );
            }
        }
    }

    /// Draw angle annotation on image (simplified - no text rendering without heavy deps)
    pub fn draw_angle(
        &self,
        image: &mut RgbaImage,
        landmark: &Landmark,
        _angle: f32,
    ) {
        // Draw a marker at the joint location
        let marker_color = Rgba([255, 255, 0, 255]); // Yellow
        draw_filled_circle_mut(
            image,
            (landmark.x as i32, landmark.y as i32),
            8,
            marker_color,
        );
    }

    /// Create annotated frame with pose overlay
    pub fn annotate_frame(
        &self,
        frame: &DynamicImage,
        landmarks: Option<&PoseLandmarks>,
    ) -> RgbaImage {
        let mut rgba_image = frame.to_rgba8();

        if let Some(pose) = landmarks {
            self.draw_skeleton(&mut rgba_image, pose);
            self.draw_landmarks(&mut rgba_image, pose);
        }

        rgba_image
    }
}

/// Simple frame sequence exporter (works without video codec dependencies)
pub struct VideoOutputWriter {
    output_dir: std::path::PathBuf,
    frame_count: usize,
    width: u32,
    height: u32,
    fps: f64,
}

impl VideoOutputWriter {
    pub fn new(
        output_path: &str,
        width: u32,
        height: u32,
        fps: f64,
    ) -> Result<Self> {
        let output_dir = std::path::Path::new(output_path)
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("annotated_frames");

        std::fs::create_dir_all(&output_dir)?;

        info!("Exporting annotated frames to: {}", output_dir.display());
        warn!("Video export: Frames will be saved as PNG sequence");
        warn!("To create video, run: ffmpeg -framerate {} -i {}/frame_%05d.png -c:v libx264 -pix_fmt yuv420p output.mp4", 
              fps, output_dir.display());

        Ok(Self {
            output_dir,
            frame_count: 0,
            width,
            height,
            fps,
        })
    }

    pub fn write_frame(
        &mut self,
        frame: &DynamicImage,
        _landmarks: Option<&PoseLandmarks>,
        _angles: &[(Landmark, f32)],
    ) -> Result<()> {
        let frame_path = self.output_dir.join(format!("frame_{:05}.png", self.frame_count));
        
        frame.save(&frame_path)
            .map_err(|e| PaiError::ExportError(format!("Failed to save frame: {}", e)))?;

        self.frame_count += 1;
        Ok(())
    }

    pub fn finish(&self) -> Result<()> {
        info!("Exported {} frames to {}", self.frame_count, self.output_dir.display());
        info!("To create video:");
        info!("  ffmpeg -framerate {} -i {}/frame_%05d.png -c:v libx264 -pix_fmt yuv420p output.mp4",
              self.fps, self.output_dir.display());
        Ok(())
    }
}
