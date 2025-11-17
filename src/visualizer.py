import cv2
import numpy as np
from .pose_detector import PoseLandmarks, Landmark


class Visualizer:
    """Handles visualization of pose landmarks and analysis on video frames."""

    def __init__(self, output_path: str, fps: float, width: float, height: float):
        """Initialize video writer for output file."""
        self.output_path = output_path
        self.width = width
        self.height = height

        # Setup video writer
        fourcc = cv2.VideoWriter_fourcc(*"mp4v")
        self.writer = cv2.VideoWriter(output_path, fourcc, fps, (width, height))

        if not self.writer.isOpened():
            raise ValueError(f"Could not open video writer for: {output_path}")

    def draw_landmarks(self, frame: np.ndarray, landmarks: PoseLandmarks) -> np.ndarray:
        """Draw landmark points on frame."""
        if not landmarks.landmarks:
            return frame

        # Draw individual landmarks manually
        for i, landmark in enumerate(landmarks.landmarks):
            if landmark.visibility > 0.5:  # Only draw visible landmarks
                x = int(landmark.x * self.width)
                y = int(landmark.y * self.height)

                cv2.circle(
                    frame,
                    (x, y),
                    3,
                    (0, 255, 0),  # Green
                    -1,  # Filled circle
                )

        return frame

    def draw_skeleton(self, frame: np.ndarray, landmarks: PoseLandmarks) -> np.ndarray:
        """Draw skeleton connections on frame."""
        if not landmarks.landmarks:
            return frame

        # Define connections (simplified version)
        connections = [
            # Face
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 7),
            (0, 4),
            (4, 5),
            (5, 6),
            (6, 8),
            (9, 10),
            # Upper body
            (11, 12),
            (11, 13),
            (13, 15),
            (12, 14),
            (14, 16),
            (11, 23),
            (12, 24),
            (23, 24),
            # Lower body
            (23, 25),
            (25, 27),
            (24, 26),
            (26, 28),
            (27, 29),
            (29, 31),
            (28, 30),
            (30, 32),
        ]

        # Draw connections
        for start_idx, end_idx in connections:
            if start_idx < len(landmarks.landmarks) and end_idx < len(
                landmarks.landmarks
            ):
                start = landmarks.landmarks[start_idx]
                end = landmarks.landmarks[end_idx]

                # Only draw if both landmarks are visible enough
                if start.visibility > 0.5 and end.visibility > 0.5:
                    start_x = int(start.x * self.width)
                    start_y = int(start.y * self.height)
                    end_x = int(end.x * self.width)
                    end_y = int(end.y * self.height)

                    cv2.line(
                        frame,
                        (start_x, start_y),
                        (end_x, end_y),
                        (255, 255, 255),  # White
                        2,
                    )

        return frame

    def draw_angle(
        self, frame: np.ndarray, landmark: Landmark, angle: float
    ) -> np.ndarray:
        """Draw angle value as text near the joint."""
        # Convert normalized coordinates to pixels
        x = int(landmark.x * self.width)
        y = int(landmark.y * self.height)

        # Format angle text
        text = f"{int(angle)}°"

        # Draw text with background for readability
        font = cv2.FONT_HERSHEY_SIMPLEX
        font_scale = 0.6
        thickness = 2

        # Get text size for background rectangle
        (text_width, text_height), baseline = cv2.getTextSize(
            text, font, font_scale, thickness
        )

        # Draw background rectangle
        cv2.rectangle(
            frame,
            (x - 5, y - text_height - 5),
            (x + text_width + 5, y + 5),
            (0, 0, 0),  # Black background
            -1,  # Filled
        )

        # Draw text
        cv2.putText(
            frame,
            text,
            (x, y),
            font,
            font_scale,
            (255, 255, 255),  # White text
            thickness,
        )

        return frame

    def write_frame(self, frame: np.ndarray) -> None:
        """Write frame to output video file."""
        if self.writer is not None:
            self.writer.write(frame)

    def release(self) -> None:
        """Finalize and close output video file."""
        if hasattr(self, "writer") and self.writer is not None:
            self.writer.release()
            self.writer = None

    def __del__(self):
        """Ensure video writer is closed when object is destroyed."""
        self.release()
