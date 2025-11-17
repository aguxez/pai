import argparse
import os
import sys
import numpy as np
from pathlib import Path

# Add src directory to path for imports
sys.path.append(os.path.join(os.path.dirname(__file__), "src"))

from src.video_processor import VideoProcessor
from src.pose_detector import PoseDetector
from src.joint_analyzer import JointAnalyzer, JOINT_DEFINITIONS
from src.visualizer import Visualizer
from src.exporter import DataExporter
from src.config import EXERCISE_CONFIGS


def process_video(
    video_path: str,
    exercise_type: str,
    config: dict[str, dict[str, int | float | bool]],
):
    """Process video file and analyze exercise form."""
    print(f"Processing video: {video_path}")
    print(f"Exercise type: {exercise_type}")

    # 1. Initialize components
    video_processor = VideoProcessor(video_path)
    metadata = video_processor.get_metadata()

    print(
        f"Video metadata: {metadata['resolution']}, {metadata['duration_seconds']:.1f}s, {metadata['fps']:.1f} FPS"
    )

    pose_config_dict = config.get("pose", {})
    pose_detector = PoseDetector(
        model_complexity=pose_config_dict.get("model_complexity", 1),
        min_detection_confidence=pose_config_dict.get("min_detection_confidence", 0.5),
        min_tracking_confidence=pose_config_dict.get("min_tracking_confidence", 0.5),
        static_image_mode=pose_config_dict.get("static_image_mode", False),
    )

    joint_analyzer = JointAnalyzer(fps=metadata["fps"])

    # Setup output paths
    output_dir = config["paths"]["data_output"]
    video_output_path = os.path.join(
        config["paths"].get("video_output_dir", output_dir), "annotated_video.mp4"
    )

    # Create output directory
    Path(video_output_path).parent.mkdir(parents=True, exist_ok=True)

    visualizer = Visualizer(
        output_path=video_output_path,
        fps=metadata["fps"],
        width=metadata["width"],
        height=metadata["height"],
    )

    exporter = DataExporter(output_dir=output_dir)

    # 2. Process each frame
    frame_number = 0
    frames_with_pose = 0
    frames_without_pose = 0
    exercise_config = EXERCISE_CONFIGS[exercise_type]

    print("Processing frames...")

    while True:
        success, frame = video_processor.read_frame()
        if not success:
            break

        # Detect pose
        pose_landmarks = pose_detector.detect_pose(frame)

        if pose_landmarks:
            frames_with_pose += 1

            # Store landmarks for analysis
            joint_analyzer.add_frame_landmarks(pose_landmarks, frame_number)

            # Visualize skeleton and landmarks
            frame = visualizer.draw_skeleton(frame, pose_landmarks)
            frame = visualizer.draw_landmarks(frame, pose_landmarks)

            # Calculate and draw angles for primary joints
            for joint_name in exercise_config.primary_joints:
                if joint_name in JOINT_DEFINITIONS:
                    p1_idx, p2_idx, p3_idx = JOINT_DEFINITIONS[joint_name]
                    angle = joint_analyzer.calculate_angle(
                        pose_landmarks.landmarks[p1_idx],
                        pose_landmarks.landmarks[p2_idx],
                        pose_landmarks.landmarks[p3_idx],
                    )
                    frame = visualizer.draw_angle(
                        frame, pose_landmarks.landmarks[p2_idx], angle
                    )
        else:
            frames_without_pose += 1

        # Write frame to output video
        if config.get("generate_video", True):
            visualizer.write_frame(frame)

        frame_number += 1

        # Progress indicator
        if frame_number % 30 == 0:
            progress = (frame_number / metadata["total_frames"]) * 100
            print(
                f"Progress: {progress:.1f}% ({frame_number}/{metadata['total_frames']} frames)"
            )

    # 3. Cleanup video processing
    video_processor.release()
    pose_detector.close()
    visualizer.release()

    # 4. Perform analysis
    print("Performing analysis...")

    # Get angle time series
    angle_data = {}
    for joint_name in exercise_config.primary_joints:
        angle_series = joint_analyzer.get_joint_angle_series(joint_name)
        if angle_series:
            angle_data[joint_name] = angle_series

    # Detect reps
    reps = []
    if exercise_config.rep_detection_joint in angle_data:
        reps = joint_analyzer.detect_reps(
            angle_data[exercise_config.rep_detection_joint],
            exercise_config.rep_threshold_low,
            exercise_config.rep_threshold_high,
        )

    # Calculate symmetry
    symmetry_scores = {}
    if "left_knee" in angle_data and "right_knee" in angle_data:
        symmetry_scores["knee_symmetry"] = joint_analyzer.calculate_symmetry_score(
            "left_knee", "right_knee"
        )

    if "left_hip" in angle_data and "right_hip" in angle_data:
        symmetry_scores["hip_symmetry"] = joint_analyzer.calculate_symmetry_score(
            "left_hip", "right_hip"
        )

    if "left_elbow" in angle_data and "right_elbow" in angle_data:
        symmetry_scores["elbow_symmetry"] = joint_analyzer.calculate_symmetry_score(
            "left_elbow", "right_elbow"
        )

    # 5. Export data
    print("Exporting data...")

    exporter.export_landmarks_csv(joint_analyzer.landmark_history, "landmarks.csv")

    exporter.export_angles_csv(angle_data, metadata["fps"], "angles.csv")

    # Compile analysis results
    analysis_results = {
        "video_metadata": {
            "filename": os.path.basename(video_path),
            "duration_seconds": metadata["duration_seconds"],
            "fps": metadata["fps"],
            "total_frames": metadata["total_frames"],
            "resolution": metadata["resolution"],
        },
        "detection_stats": {
            "frames_with_pose": frames_with_pose,
            "frames_without_pose": frames_without_pose,
            "detection_rate": frames_with_pose / frame_number
            if frame_number > 0
            else 0,
        },
        "rep_analysis": {
            "exercise_type": exercise_type,
            "total_reps": len(reps),
            "reps": reps,
        },
        "joint_angles": {
            joint: {
                "mean": np.mean(angles) if angles else 0,
                "min": np.min(angles) if angles else 0,
                "max": np.max(angles) if angles else 0,
                "std_dev": np.std(angles) if angles else 0,
                "range_of_motion": np.max(angles) - np.min(angles) if angles else 0,
            }
            for joint, angles in angle_data.items()
        },
        "symmetry_analysis": symmetry_scores,
    }

    exporter.export_analysis_json(analysis_results, "analysis.json")
    exporter.export_summary_report(analysis_results, "report.txt")

    # 6. Print summary
    print(f"\n{'=' * 50}")
    print("PROCESSING COMPLETE!")
    print(f"{'=' * 50}")
    print(f"Total frames: {frame_number}")
    print(f"Frames with pose detected: {frames_with_pose}")
    print(f"Detection rate: {frames_with_pose / frame_number * 100:.1f}%")
    print(f"Reps detected: {len(reps)}")

    if reps:
        avg_duration = np.mean([r["duration_seconds"] for r in reps])
        print(f"Average rep duration: {avg_duration:.2f}s")

    print(f"Output video: {video_output_path}")
    print(f"Data files: {output_dir}")

    return analysis_results


def main():
    """Main entry point with CLI interface."""
    parser = argparse.ArgumentParser(
        description="Analyze exercise videos using MediaPipe pose detection"
    )
    parser.add_argument("video_path", type=str, help="Path to input video file")
    parser.add_argument(
        "--exercise",
        type=str,
        choices=["squat", "bicep_curl", "pushup", "skullcrusher"],
        default="squat",
        help="Type of exercise being performed",
    )
    parser.add_argument(
        "--output-dir",
        type=str,
        default="data/output",
        help="Directory for output files",
    )
    parser.add_argument(
        "--model-complexity",
        type=int,
        choices=[0, 1, 2],
        default=1,
        help="MediaPipe model complexity (0=lite, 1=full, 2=heavy)",
    )
    parser.add_argument(
        "--no-video",
        action="store_true",
        help="Skip video output generation (faster processing)",
    )
    parser.add_argument(
        "--min-detection-confidence",
        type=float,
        default=0.5,
        help="Minimum confidence for pose detection (0.0-1.0)",
    )

    args = parser.parse_args()

    # Build configuration
    config = {
        "pose": {
            "model_complexity": args.model_complexity,
            "min_detection_confidence": args.min_detection_confidence,
            "min_tracking_confidence": 0.5,
            "static_image_mode": False,
        },
        "paths": {
            "video_output_dir": f"{args.output_dir}/videos",
            "data_output": f"{args.output_dir}/data",
        },
        "generate_video": not args.no_video,
    }

    # Validate input file exists
    if not os.path.exists(args.video_path):
        print(f"Error: Video file not found: {args.video_path}")
        return 1

    # Process video
    try:
        _ = process_video(args.video_path, args.exercise, config)
        return 0
    except FileNotFoundError as e:
        print(f"Error: {e}")
        return 1
    except Exception as e:
        print(f"Unexpected error: {e}")
        import traceback

        traceback.print_exc()
        return 1


if __name__ == "__main__":
    exit(main())
