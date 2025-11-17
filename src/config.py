from dataclasses import dataclass


@dataclass
class PoseConfig:
    """Configuration for MediaPipe pose detection."""

    model_complexity: int = 1
    min_detection_confidence: float = 0.5
    min_tracking_confidence: float = 0.5
    static_image_mode: bool = False


@dataclass
class VisualizationConfig:
    """Configuration for visualization settings."""

    draw_landmarks: bool = True
    draw_skeleton: bool = True
    draw_angles: bool = True
    landmark_color: tuple[int, int, int] = (0, 255, 0)
    skeleton_color: tuple[int, int, int] = (255, 255, 255)
    landmark_radius: int = 3
    skeleton_thickness: int = 2


@dataclass
class ExerciseConfig:
    """Configuration for specific exercise types."""

    name: str
    primary_joints: list[str]
    target_muscles: list[str]
    angle_thresholds: dict[str, tuple[float, float]]
    rep_detection_joint: str
    rep_threshold_low: float
    rep_threshold_high: float


# Exercise-specific configurations
EXERCISE_CONFIGS = {
    "squat": ExerciseConfig(
        name="squat",
        primary_joints=["left_knee", "right_knee", "left_hip", "right_hip"],
        target_muscles=["quadriceps", "hamstrings", "glutes"],
        angle_thresholds={
            "left_knee": (70, 110),  # Ideal squat depth
            "right_knee": (70, 110),
            "left_hip": (60, 100),
            "right_hip": (60, 100),
        },
        rep_detection_joint="left_knee",
        rep_threshold_low=90,  # Bent knee
        rep_threshold_high=160,  # Straight knee
    ),
    "skullcrusher": ExerciseConfig(
        name="skullcrusher",
        primary_joints=["left_elbow", "right_elbow"],
        target_muscles=["triceps"],
        angle_thresholds={
            "left_elbow": (30, 50),  # Fully flexed
            "right_elbow": (30, 50),
        },
        rep_detection_joint="right_elbow",
        rep_threshold_low=85,
        rep_threshold_high=120,
    ),
    "bicep_curl": ExerciseConfig(
        name="bicep_curl",
        primary_joints=["left_elbow", "right_elbow"],
        target_muscles=["biceps"],
        angle_thresholds={
            "left_elbow": (30, 50),  # Fully flexed
            "right_elbow": (30, 50),
        },
        rep_detection_joint="left_elbow",
        rep_threshold_low=50,
        rep_threshold_high=160,
    ),
    "pushup": ExerciseConfig(
        name="pushup",
        primary_joints=["left_elbow", "right_elbow", "left_shoulder", "right_shoulder"],
        target_muscles=["chest", "triceps", "shoulders"],
        angle_thresholds={
            "left_elbow": (70, 90),
            "right_elbow": (70, 90),
        },
        rep_detection_joint="left_elbow",
        rep_threshold_low=80,
        rep_threshold_high=170,
    ),
}


@dataclass
class PathConfig:
    """Configuration for file paths."""

    input_dir: str = "data/input"
    output_dir: str = "data/output"
    video_output_dir: str = "data/output/videos"
    data_output_dir: str = "data/output/data"


# Default configuration
DEFAULT_CONFIG = {
    "pose": PoseConfig(),
    "visualization": VisualizationConfig(),
    "paths": PathConfig(),
}
