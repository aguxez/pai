use crate::{error::*, types::*};
use nalgebra::Vector3;
use serde::{Deserialize, Serialize};

pub struct JointAnalyzer {
    fps: f64,
    landmark_history: Vec<Vec<Landmark>>,
    frame_numbers: Vec<usize>,
}

impl JointAnalyzer {
    pub fn new(fps: f64) -> Self {
        Self {
            fps,
            landmark_history: Vec::new(),
            frame_numbers: Vec::new(),
        }
    }

    pub fn add_frame(&mut self, landmarks: Vec<Landmark>, frame_number: usize) {
        self.landmark_history.push(landmarks);
        self.frame_numbers.push(frame_number);
    }

    /// Calculate angle at point p2 formed by p1-p2-p3
    pub fn calculate_angle(p1: &Landmark, p2: &Landmark, p3: &Landmark) -> f32 {
        let v1 = Vector3::new(p1.x - p2.x, p1.y - p2.y, p1.z - p2.z);
        let v2 = Vector3::new(p3.x - p2.x, p3.y - p2.y, p3.z - p2.z);

        let dot_product = v1.dot(&v2);
        let magnitude_v1 = v1.norm();
        let magnitude_v2 = v2.norm();

        if magnitude_v1 == 0.0 || magnitude_v2 == 0.0 {
            return 0.0;
        }

        let cos_angle = (dot_product / (magnitude_v1 * magnitude_v2))
            .max(-1.0)
            .min(1.0);

        cos_angle.acos().to_degrees()
    }

    pub fn get_joint_angle_series(&self, joint_def: &JointDefinition) -> Result<Vec<f32>> {
        let mut angles = Vec::with_capacity(self.landmark_history.len());

        for landmarks in &self.landmark_history {
            if landmarks.len() <= joint_def.p1.max(joint_def.p2).max(joint_def.p3) {
                return Err(PaiError::InsufficientLandmarks {
                    expected: 17,
                    actual: landmarks.len(),
                });
            }

            let angle = Self::calculate_angle(
                &landmarks[joint_def.p1],
                &landmarks[joint_def.p2],
                &landmarks[joint_def.p3],
            );
            angles.push(angle);
        }

        Ok(angles)
    }
}

#[derive(Debug, Clone, Copy)]
enum RepState {
    Extended,
    Flexed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AngleStatistics {
    pub mean: f64,
    pub min: f64,
    pub max: f64,
    pub std_dev: f64,
    pub range_of_motion: f64,
}

fn normalize_series(series: &[f32]) -> Vec<f32> {
    let min = series.iter().cloned().fold(f32::INFINITY, f32::min);
    let max = series.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let range = max - min;

    if range == 0.0 {
        return vec![0.0; series.len()];
    }

    series.iter().map(|&v| (v - min) / range).collect()
}
