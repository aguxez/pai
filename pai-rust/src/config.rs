use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::types::JointDefinition;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoseConfig {
    pub model_path: String,
    pub min_confidence: f32,
    pub use_gpu: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExerciseConfig {
    pub name: String,
    pub primary_joints: Vec<&'static str>,
    pub target_muscles: Vec<String>,
    pub rep_detection_joint: &'static str,
    pub rep_threshold_low: f32,
    pub rep_threshold_high: f32,
    pub angle_thresholds: HashMap<String, (f32, f32)>,
}

impl Default for PoseConfig {
    fn default() -> Self {
        Self {
            model_path: "models/rtmpose-s.onnx".to_string(),
            min_confidence: 0.5,
            use_gpu: false,
        }
    }
}

// COCO 17 keypoint joint definitions
pub const JOINT_DEFINITIONS: &[JointDefinition] = &[
    JointDefinition { name: "left_elbow", p1: 5, p2: 7, p3: 9 },    // shoulder, elbow, wrist
    JointDefinition { name: "right_elbow", p1: 6, p2: 8, p3: 10 },
    JointDefinition { name: "left_shoulder", p1: 7, p2: 5, p3: 11 }, // elbow, shoulder, hip
    JointDefinition { name: "right_shoulder", p1: 8, p2: 6, p3: 12 },
    JointDefinition { name: "left_hip", p1: 5, p2: 11, p3: 13 },    // shoulder, hip, knee
    JointDefinition { name: "right_hip", p1: 6, p2: 12, p3: 14 },
    JointDefinition { name: "left_knee", p1: 11, p2: 13, p3: 15 },  // hip, knee, ankle
    JointDefinition { name: "right_knee", p1: 12, p2: 14, p3: 16 },
];

pub fn exercise_config_squat() -> ExerciseConfig {
    let mut angle_thresholds = HashMap::new();
    angle_thresholds.insert("left_knee".to_string(), (70.0, 110.0));
    angle_thresholds.insert("right_knee".to_string(), (70.0, 110.0));

    ExerciseConfig {
        name: "squat".to_string(),
        primary_joints: vec!["left_knee", "right_knee", "left_hip", "right_hip"],
        target_muscles: vec!["quadriceps".to_string(), "hamstrings".to_string(), "glutes".to_string()],
        rep_detection_joint: "left_knee",
        rep_threshold_low: 90.0,
        rep_threshold_high: 160.0,
        angle_thresholds,
    }
}

pub fn exercise_config_bicep_curl() -> ExerciseConfig {
    let mut angle_thresholds = HashMap::new();
    angle_thresholds.insert("left_elbow".to_string(), (40.0, 160.0));
    angle_thresholds.insert("right_elbow".to_string(), (40.0, 160.0));

    ExerciseConfig {
        name: "bicep_curl".to_string(),
        primary_joints: vec!["left_elbow", "right_elbow"],
        target_muscles: vec!["biceps".to_string(), "forearms".to_string()],
        rep_detection_joint: "left_elbow",
        rep_threshold_low: 60.0,
        rep_threshold_high: 150.0,
        angle_thresholds,
    }
}

pub fn exercise_config_pushup() -> ExerciseConfig {
    let mut angle_thresholds = HashMap::new();
    angle_thresholds.insert("left_elbow".to_string(), (60.0, 170.0));
    angle_thresholds.insert("right_elbow".to_string(), (60.0, 170.0));

    ExerciseConfig {
        name: "pushup".to_string(),
        primary_joints: vec!["left_elbow", "right_elbow"],
        target_muscles: vec!["chest".to_string(), "triceps".to_string(), "shoulders".to_string()],
        rep_detection_joint: "left_elbow",
        rep_threshold_low: 90.0,
        rep_threshold_high: 160.0,
        angle_thresholds,
    }
}

pub fn exercise_config_skullcrusher() -> ExerciseConfig {
    let mut angle_thresholds = HashMap::new();
    angle_thresholds.insert("left_elbow".to_string(), (70.0, 170.0));
    angle_thresholds.insert("right_elbow".to_string(), (70.0, 170.0));

    ExerciseConfig {
        name: "skullcrusher".to_string(),
        primary_joints: vec!["left_elbow", "right_elbow"],
        target_muscles: vec!["triceps".to_string()],
        rep_detection_joint: "left_elbow",
        rep_threshold_low: 100.0,
        rep_threshold_high: 160.0,
        angle_thresholds,
    }
}