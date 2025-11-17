import csv
import json
from pathlib import Path
from typing import List, Dict, Any
from .pose_detector import Landmark
from .joint_analyzer import LANDMARK_NAMES
import numpy as np


class DataExporter:
    """Handles exporting analysis data to various formats."""

    def __init__(self, output_dir: str):
        """Initialize exporter with output directory."""
        self.output_dir = Path(output_dir)
        self.output_dir.mkdir(parents=True, exist_ok=True)

    def export_landmarks_csv(
        self, landmark_history: List[List[Landmark]], filename: str
    ) -> None:
        """Export all landmark coordinates for all frames to CSV."""
        filepath = self.output_dir / filename

        with open(filepath, "w", newline="") as f:
            writer = csv.writer(f)
            writer.writerow(
                ["frame", "landmark_id", "landmark_name", "x", "y", "z", "visibility"]
            )

            for frame_num, landmarks in enumerate(landmark_history):
                for idx, landmark in enumerate(landmarks):
                    writer.writerow(
                        [
                            frame_num,
                            idx,
                            LANDMARK_NAMES[idx],
                            f"{landmark.x:.6f}",
                            f"{landmark.y:.6f}",
                            f"{landmark.z:.6f}",
                            f"{landmark.visibility:.6f}",
                        ]
                    )

    def export_angles_csv(
        self, angle_data: Dict[str, List[float]], fps: float, filename: str
    ) -> None:
        """Export joint angles over time to CSV."""
        filepath = self.output_dir / filename

        if not angle_data:
            return

        frames = len(next(iter(angle_data.values())))

        with open(filepath, "w", newline="") as f:
            writer = csv.writer(f)

            # Header
            header = ["frame", "timestamp"] + list(angle_data.keys())
            writer.writerow(header)

            # Data rows
            for frame_num in range(frames):
                timestamp = frame_num / fps
                row = [frame_num, f"{timestamp:.3f}"]

                for joint_name in angle_data.keys():
                    if frame_num < len(angle_data[joint_name]):
                        angle = angle_data[joint_name][frame_num]
                        row.append(f"{angle:.2f}")
                    else:
                        row.append("")

                writer.writerow(row)

    def export_analysis_json(
        self, analysis_results: Dict[str, Any], filename: str
    ) -> None:
        """Export analysis results to JSON."""
        filepath = self.output_dir / filename

        with open(filepath, "w") as f:
            json.dump(analysis_results, f, indent=2)

    def export_summary_report(
        self, analysis_results: Dict[str, Any], filename: str
    ) -> None:
        """Create human-readable text report."""
        filepath = self.output_dir / filename

        with open(filepath, "w") as f:
            f.write("EXERCISE ANALYSIS REPORT\n")
            f.write("=" * 50 + "\n\n")

            # Video metadata
            if "video_metadata" in analysis_results:
                metadata = analysis_results["video_metadata"]
                f.write("VIDEO INFORMATION\n")
                f.write("-" * 20 + "\n")
                f.write(
                    f"Duration: {metadata.get('duration_seconds', 0):.1f} seconds\n"
                )
                f.write(f"FPS: {metadata.get('fps', 0)}\n")
                f.write(f"Resolution: {metadata.get('resolution', 'Unknown')}\n")
                f.write(f"Total Frames: {metadata.get('total_frames', 0)}\n\n")

            # Detection statistics
            if "detection_stats" in analysis_results:
                stats = analysis_results["detection_stats"]
                f.write("DETECTION STATISTICS\n")
                f.write("-" * 20 + "\n")
                f.write(f"Frames with pose: {stats.get('frames_with_pose', 0)}\n")
                f.write(f"Frames without pose: {stats.get('frames_without_pose', 0)}\n")
                f.write(
                    f"Detection rate: {stats.get('detection_rate', 0) * 100:.1f}%\n\n"
                )

            # Rep analysis
            if "rep_analysis" in analysis_results:
                rep_analysis = analysis_results["rep_analysis"]
                f.write("REPETITION ANALYSIS\n")
                f.write("-" * 20 + "\n")
                f.write(
                    f"Exercise Type: {rep_analysis.get('exercise_type', 'Unknown')}\n"
                )
                f.write(f"Total Reps: {rep_analysis.get('total_reps', 0)}\n")

                if "reps" in rep_analysis and rep_analysis["reps"]:
                    f.write(
                        f"Average Duration: {np.mean([r['duration_seconds'] for r in rep_analysis['reps']]):.2f}s\n"
                    )

                f.write("\n")

            # Joint angle statistics
            if "joint_angles" in analysis_results:
                f.write("JOINT ANGLE STATISTICS\n")
                f.write("-" * 25 + "\n")

                for joint_name, stats in analysis_results["joint_angles"].items():
                    f.write(f"\n{joint_name.upper()}:\n")
                    f.write(f"  Mean: {stats.get('mean', 0):.1f}°\n")
                    f.write(f"  Min: {stats.get('min', 0):.1f}°\n")
                    f.write(f"  Max: {stats.get('max', 0):.1f}°\n")
                    f.write(
                        f"  Range of Motion: {stats.get('range_of_motion', 0):.1f}°\n"
                    )
                    f.write(f"  Std Dev: {stats.get('std_dev', 0):.1f}°\n")

            # Symmetry analysis
            if "symmetry_analysis" in analysis_results:
                symmetry = analysis_results["symmetry_analysis"]
                f.write("\nSYMMETRY ANALYSIS\n")
                f.write("-" * 18 + "\n")

                for metric, score in symmetry.items():
                    f.write(f"{metric}: {score * 100:.1f}%\n")

                if symmetry:
                    overall = np.mean(list(symmetry.values()))
                    f.write(f"Overall Symmetry: {overall * 100:.1f}%\n")
