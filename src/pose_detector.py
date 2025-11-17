import cv2
import mediapipe as mp
import numpy as np
from typing import Optional, List
from dataclasses import dataclass


@dataclass
class Landmark:
    """Represents a single body landmark."""

    x: float
    y: float
    z: float
    visibility: float


@dataclass
class PoseLandmarks:
    """Container for all pose landmarks."""

    landmarks: List[Landmark]


class PoseDetector:
    """Handles MediaPipe pose detection."""

    def __init__(
        self,
        static_image_mode: bool = False,
        model_complexity: int = 1,
        min_detection_confidence: float = 0.5,
        min_tracking_confidence: float = 0.5,
    ):
        """Initialize MediaPipe pose detector."""
        self.mp_pose = mp.solutions.pose
        self.pose = self.mp_pose.Pose(
            static_image_mode=static_image_mode,
            model_complexity=model_complexity,
            min_detection_confidence=min_detection_confidence,
            min_tracking_confidence=min_tracking_confidence,
        )
        self.mp_drawing = mp.solutions.drawing_utils

    def detect_pose(self, frame: np.ndarray) -> Optional[PoseLandmarks]:
        """Detect pose in a single frame.

        Args:
            frame: BGR image frame (numpy array)

        Returns:
            PoseLandmarks object or None if no person detected
        """
        # Convert BGR to RGB (MediaPipe requirement)
        rgb_frame = cv2.cvtColor(frame, cv2.COLOR_BGR2RGB)

        # Process frame with MediaPipe
        results = self.pose.process(rgb_frame)

        # Extract landmarks if detected
        if results.pose_landmarks:
            landmarks = []
            for mp_landmark in results.pose_landmarks.landmark:
                landmark = Landmark(
                    x=mp_landmark.x,
                    y=mp_landmark.y,
                    z=mp_landmark.z,
                    visibility=mp_landmark.visibility,
                )
                landmarks.append(landmark)

            return PoseLandmarks(landmarks=landmarks)

        return None

    def close(self) -> None:
        """Cleanup MediaPipe resources."""
        if hasattr(self, "pose") and self.pose is not None:
            self.pose.close()

    def __del__(self):
        """Ensure resources are cleaned up."""
        self.close()
