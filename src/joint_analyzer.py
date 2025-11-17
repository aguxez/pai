import numpy as np
import math
from typing import List, Dict
from .pose_detector import PoseLandmarks, Landmark


# Joint definitions: (point1, point2, point3) where angle is at point2
JOINT_DEFINITIONS = {
    "left_elbow": (11, 13, 15),  # shoulder, elbow, wrist
    "right_elbow": (12, 14, 16),
    "left_shoulder": (13, 11, 23),  # elbow, shoulder, hip
    "right_shoulder": (14, 12, 24),
    "left_hip": (11, 23, 25),  # shoulder, hip, knee
    "right_hip": (12, 24, 26),
    "left_knee": (23, 25, 27),  # hip, knee, ankle
    "right_knee": (24, 26, 28),
    "left_ankle": (25, 27, 29),  # knee, ankle, heel
    "right_ankle": (26, 28, 30),
}

# Landmark names for export
LANDMARK_NAMES = [
    "nose",
    "left_eye_inner",
    "left_eye",
    "left_eye_outer",
    "right_eye_inner",
    "right_eye",
    "right_eye_outer",
    "left_ear",
    "right_ear",
    "mouth_left",
    "mouth_right",
    "left_shoulder",
    "right_shoulder",
    "left_elbow",
    "right_elbow",
    "left_wrist",
    "right_wrist",
    "left_pinky",
    "right_pinky",
    "left_index",
    "right_index",
    "left_thumb",
    "right_thumb",
    "left_hip",
    "right_hip",
    "left_knee",
    "right_knee",
    "left_ankle",
    "right_ankle",
    "left_heel",
    "right_heel",
    "left_foot_index",
    "right_foot_index",
]


class JointAnalyzer:
    """Analyzes joint angles and movement patterns."""

    def __init__(self, fps: float):
        """Initialize analyzer with video frame rate."""
        self.fps = fps
        self.landmark_history: List[List[Landmark]] = []
        self.frame_numbers: List[int] = []

    def add_frame_landmarks(self, landmarks: PoseLandmarks, frame_number: int) -> None:
        """Store landmarks for temporal analysis."""
        self.landmark_history.append(landmarks.landmarks)
        self.frame_numbers.append(frame_number)

    def calculate_angle(
        self, point1: Landmark, point2: Landmark, point3: Landmark
    ) -> float:
        """Calculate angle at point2 formed by point1-point2-point3.

        Args:
            point1, point2, point3: Three landmarks forming the angle

        Returns:
            Angle in degrees [0-180]
        """
        # Convert landmarks to numpy arrays
        a = np.array([point1.x, point1.y, point1.z])
        b = np.array([point2.x, point2.y, point2.z])
        c = np.array([point3.x, point3.y, point3.z])

        # Create vectors
        v1 = a - b  # Vector from b to a
        v2 = c - b  # Vector from b to c

        # Calculate angle using dot product
        dot_product = np.dot(v1, v2)
        magnitude_v1 = np.linalg.norm(v1)
        magnitude_v2 = np.linalg.norm(v2)

        # Avoid division by zero
        if magnitude_v1 == 0 or magnitude_v2 == 0:
            return 0.0

        cos_angle = dot_product / (magnitude_v1 * magnitude_v2)

        # Clamp to [-1, 1] to avoid numerical errors in arccos
        cos_angle = np.clip(cos_angle, -1.0, 1.0)

        angle_radians = np.arccos(cos_angle)
        angle_degrees = np.degrees(angle_radians)

        return angle_degrees

    def get_joint_angle_series(self, joint_name: str) -> List[float]:
        """Get angle time series for a specific joint."""
        if joint_name not in JOINT_DEFINITIONS:
            raise ValueError(f"Unknown joint: {joint_name}")

        p1_idx, p2_idx, p3_idx = JOINT_DEFINITIONS[joint_name]
        angles = []

        for landmarks in self.landmark_history:
            angle = self.calculate_angle(
                landmarks[p1_idx], landmarks[p2_idx], landmarks[p3_idx]
            )
            angles.append(angle)

        return angles

    def calculate_velocity(self, landmark_index: int) -> List[float]:
        """Calculate velocity of landmark movement over time.

        Returns:
            List of velocities in normalized units per second
        """
        if len(self.landmark_history) < 2:
            return []

        velocities = []
        for i in range(1, len(self.landmark_history)):
            prev = self.landmark_history[i - 1][landmark_index]
            curr = self.landmark_history[i][landmark_index]

            # Calculate Euclidean distance
            dx = curr.x - prev.x
            dy = curr.y - prev.y
            dz = curr.z - prev.z
            distance = math.sqrt(dx**2 + dy**2 + dz**2)

            # Convert to velocity (distance per second)
            velocity = distance * self.fps
            velocities.append(velocity)

        return velocities

    def detect_reps(
        self, angle_series: List[float], threshold_low: float, threshold_high: float
    ) -> List[Dict]:
        """Detect repetitions by finding transitions between angle thresholds.

        Args:
            angle_series: Time series of joint angles
            threshold_low: Angle threshold for "bent" state
            threshold_high: Angle threshold for "straight" state

        Returns:
            List of rep dictionaries with timing information
        """
        reps = []
        state = "extended"  # Start state
        rep_start_frame = 0

        for frame_num, angle in enumerate(angle_series):
            if state == "extended" and angle < threshold_low:
                # Transition to flexed state
                state = "flexed"
                rep_start_frame = frame_num

            elif state == "flexed" and angle > threshold_high:
                # Completed one rep
                state = "extended"
                reps.append(
                    {
                        "start_frame": rep_start_frame,
                        "end_frame": frame_num,
                        "duration_frames": frame_num - rep_start_frame,
                        "duration_seconds": (frame_num - rep_start_frame) / self.fps,
                    }
                )

        return reps

    def calculate_symmetry_score(self, left_joint: str, right_joint: str) -> float:
        """Compare left vs right joint movement patterns.

        Args:
            left_joint, right_joint: Names of corresponding left/right joints

        Returns:
            Symmetry score [0-1] where 1=perfect symmetry
        """
        if left_joint not in JOINT_DEFINITIONS or right_joint not in JOINT_DEFINITIONS:
            raise ValueError("Joint names must be valid")

        left_angles = self.get_joint_angle_series(left_joint)
        right_angles = self.get_joint_angle_series(right_joint)

        if len(left_angles) != len(right_angles) or len(left_angles) == 0:
            return 0.0

        # Calculate correlation between left and right angle series
        left_array = np.array(left_angles)
        right_array = np.array(right_angles)

        # Normalize to [0-1] range
        left_norm = (left_array - np.min(left_array)) / (
            np.max(left_array) - np.min(left_array) + 1e-8
        )
        right_norm = (right_array - np.min(right_array)) / (
            np.max(right_array) - np.min(right_array) + 1e-8
        )

        # Calculate absolute differences
        differences = np.abs(left_norm - right_norm)

        # Symmetry score is 1 minus mean difference
        symmetry_score = 1.0 - np.mean(differences)

        return max(0.0, min(1.0, symmetry_score))
