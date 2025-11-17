import cv2
import os
from typing import Dict, Tuple, Optional


class VideoProcessor:
    """Handles video file processing using OpenCV."""

    def __init__(self, video_path: str):
        """Initialize video processor with path to video file."""
        if not os.path.exists(video_path):
            raise FileNotFoundError(f"Video file not found: {video_path}")

        self.cap = cv2.VideoCapture(video_path)
        if not self.cap.isOpened():
            raise ValueError(f"Could not open video file: {video_path}")

        self.video_path = video_path
        self._metadata = None

    def get_metadata(self) -> Dict[str, float]:
        """Extract and return video metadata."""
        if self._metadata is not None:
            return self._metadata

        fps = self.cap.get(cv2.CAP_PROP_FPS)
        width = int(self.cap.get(cv2.CAP_PROP_FRAME_WIDTH))
        height = int(self.cap.get(cv2.CAP_PROP_FRAME_HEIGHT))
        total_frames = int(self.cap.get(cv2.CAP_PROP_FRAME_COUNT))

        if total_frames == 0:
            raise ValueError("Video contains 0 frames")

        duration_seconds = total_frames / fps if fps > 0 else 0

        self._metadata = {
            "fps": fps,
            "width": width,
            "height": height,
            "total_frames": total_frames,
            "duration_seconds": duration_seconds,
            "resolution": f"{width}x{height}",
        }

        return self._metadata

    def read_frame(self) -> Tuple[bool, Optional[cv2.Mat]]:
        """Read next frame from video.

        Returns:
            Tuple of (success: bool, frame: numpy_array or None)
            success=False when video ends or error occurs
        """
        success, frame = self.cap.read()
        return success, frame if success else None

    def release(self) -> None:
        """Close video file and free resources."""
        if hasattr(self, "cap") and self.cap is not None:
            self.cap.release()
            self.cap = None

    def __del__(self):
        """Ensure video is released when object is destroyed."""
        self.release()
