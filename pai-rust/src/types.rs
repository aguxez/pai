use nalgebra::Point3;
use serde::{Deserialize, Serialize};

/// A single body landmark/keypoint
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Landmark {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub confidence: f32,
}

impl Landmark {
    pub fn to_point3(&self) -> Point3<f32> {
        Point3::new(self.x, self.y, self.z)
    }
}

/// Collection of all pose landmarks for a single frame
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoseLandmarks {
    pub frame_number: usize,
    pub timestamp: f64,
    pub landmarks: Vec<Landmark>,
}

/// Joint angle calculation result
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct JointAngle {
    pub angle_degrees: f32,
    pub joint_name: &'static str,
}

/// Exercise repetition detection result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepInfo {
    pub rep_number: usize,
    pub start_frame: usize,
    pub end_frame: usize,
    pub duration_seconds: f64,
    pub quality_score: Option<f32>,
}

/// Joint indices for angle calculation
#[derive(Debug, Clone, Copy)]
pub struct JointDefinition {
    pub name: &'static str,
    pub p1: usize,  // First point index
    pub p2: usize,  // Middle point (angle vertex)
    pub p3: usize,  // Third point index
}

/// Video metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoMetadata {
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub total_frames: usize,
    pub duration_seconds: f64,
}