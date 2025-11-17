# PAI - Personal AI Exercise Analyzer

A comprehensive computer vision system that analyzes exercise videos using MediaPipe pose detection to extract biomechanical data and provide feedback on exercise form.

## Features

- **Real-time Pose Detection**: Uses MediaPipe to detect 33 body landmarks in each video frame
- **Joint Angle Analysis**: Calculates angles for major joints (knees, elbows, hips, shoulders)
- **Rep Detection**: Automatically counts exercise repetitions based on joint movement patterns
- **Symmetry Analysis**: Compares left/right body movement for balance assessment
- **Visual Feedback**: Generates annotated videos with skeleton overlays and angle measurements
- **Data Export**: Saves detailed analysis data in CSV, JSON, and human-readable reports

## Supported Exercises

- **Squats**: Analyzes knee and hip angles for depth and form
- **Bicep Curls**: Tracks elbow flexion and extension
- **Pushups**: Monitors elbow and shoulder angles

## Installation

### Prerequisites

- Python 3.12+
- uv package manager (recommended) or pip

### Setup with uv (Recommended)

```bash
# Clone the repository
git clone <repository-url>
cd pai

# Install dependencies
uv sync

# Run the application
uv run python main.py video.mp4 --exercise squat
```

### Setup with pip

```bash
# Install dependencies
pip install mediapipe opencv-python numpy

# Run the application
python main.py video.mp4 --exercise squat
```

## Usage

### Basic Command

```bash
uv run python main.py <video_path> --exercise <exercise_type>
```

### Arguments

- `video_path`: Path to input video file (required)
- `--exercise`: Exercise type - choices: `squat`, `bicep_curl`, `pushup` (default: `squat`)
- `--output-dir`: Directory for output files (default: `data/output`)
- `--model-complexity`: MediaPipe model complexity - choices: `0` (lite), `1` (full), `2` (heavy) (default: `1`)
- `--no-video`: Skip video output generation for faster processing
- `--min-detection-confidence`: Minimum confidence for pose detection (0.0-1.0, default: `0.5`)

### Examples

```bash
# Analyze squats with fast model
uv run python main.py my_squat_video.mp4 --exercise squat --model-complexity 0

# Analyze bicep curls with high accuracy
uv run python main.py curl_video.mp4 --exercise bicep_curl --model-complexity 2

# Generate data only (no video output)
uv run python main.py exercise.mp4 --exercise squat --no-video

# Custom output directory
uv run python main.py video.mp4 --exercise squat --output-dir /path/to/outputs
```

## Output Files

The system generates several output files in the specified directory:

### Video Output
- `annotated_video.mp4`: Input video with skeleton overlay and joint angle annotations

### Data Files
- `landmarks.csv`: Frame-by-frame coordinates for all 33 body landmarks
- `angles.csv`: Time series data for joint angles with timestamps
- `analysis.json`: Complete analysis results in machine-readable format
- `report.txt`: Human-readable summary report

## Analysis Metrics

### Detection Statistics
- Pose detection rate (frames with detected person)
- Video metadata (duration, FPS, resolution)

### Joint Analysis
For each primary joint (varies by exercise):
- Mean, minimum, maximum angles
- Range of motion
- Standard deviation
- Movement velocity

### Repetition Analysis
- Total rep count
- Individual rep timing and duration
- Average rep duration

### Symmetry Analysis
- Left/right symmetry scores for corresponding joints
- Overall symmetry percentage
- Balance assessment

## Project Structure

```
pai/
├── main.py                    # Main application entry point
├── src/
│   ├── video_processor.py     # Video I/O using OpenCV
│   ├── pose_detector.py       # MediaPipe pose detection
│   ├── joint_analyzer.py      # Angle calculations and analysis
│   ├── visualizer.py          # Video annotation and drawing
│   ├── exporter.py            # Data export functionality
│   └── config.py              # Configuration settings
├── data/
│   ├── input/                 # Place exercise videos here
│   └── output/                # Generated analysis results
│       ├── videos/           # Annotated video output
│       └── data/             # CSV/JSON data files
├── tests/                    # Unit tests
└── docs/                     # Documentation
```

## Technical Details

### MediaPipe Pose Model

- **33 Landmark Points**: Full body pose detection
- **Normalized Coordinates**: x, y (0-1), z (relative depth)
- **Visibility Scores**: Confidence values for each landmark
- **Real-time Performance**: ~30-100ms per frame depending on model complexity

### Joint Angle Calculation

Angles are calculated using 3-point vector mathematics:
```
angle = arccos((v1 · v2) / (|v1| × |v2|))
```
Where v1 and v2 are vectors formed by three consecutive body landmarks.

### Exercise Detection Logic

- **Squats**: Knee angle threshold detection (90° bent → 160° straight)
- **Bicep Curls**: Elbow angle threshold detection (50° bent → 160° straight)
- **Pushups**: Elbow angle threshold detection (80° bent → 170° straight)

## Performance Tips

1. **Model Complexity**: Use `--model-complexity 0` for faster processing
2. **Video Quality**: Ensure good lighting and clear subject visibility
3. **Skip Video**: Use `--no-video` flag when only need data analysis
4. **Frame Rate**: Higher FPS videos provide more accurate velocity calculations

## Troubleshooting

### Common Issues

**Low Detection Rate**
- Ensure person is clearly visible and occupies >30% of frame
- Increase lighting
- Lower `--min-detection-confidence` to 0.3

**Slow Processing**
- Use model complexity 0 (lite mode)
- Process lower resolution videos
- Use `--no-video` flag

**Incorrect Rep Counting**
- Adjust exercise thresholds in `src/config.py`
- Ensure proper form during recording
- Check if exercise type matches actual movement

### Error Messages

- `"Video file not found"`: Check file path and permissions
- `"Could not open video file"`: Verify video format is supported (MP4, AVI, MOV)
- `"Frames with pose detected: 0"`: Person not visible in video or confidence too high

## Extension Ideas

### Potential Enhancements

1. **Real-time Processing**: Webcam input with live feedback
2. **Form Correction**: Automatic detection of common form issues
3. **Multi-person Support**: Track multiple exercisers simultaneously
4. **3D Visualization**: Export to 3D formats for advanced analysis
5. **Machine Learning**: Train models on good vs bad form examples
6. **Mobile App**: Deploy as mobile application for gym use

### Adding New Exercises

To add a new exercise type:

1. Define primary joints in `src/config.py`
2. Set angle thresholds for rep detection
3. Configure ideal form ranges
4. Add exercise-specific analysis logic

Example:
```python
'lunges': ExerciseConfig(
    name='lunges',
    primary_joints=['left_knee', 'right_knee', 'left_hip', 'right_hip'],
    angle_thresholds={'front_knee': (70, 90), 'back_knee': (160, 180)},
    rep_detection_joint='left_knee',
    rep_threshold_low=80,
    rep_threshold_high=170
)
```

## Contributing

1. Fork the repository
2. Create feature branch: `git checkout -b feature-name`
3. Make changes and test thoroughly
4. Submit pull request with detailed description

## License

This project is licensed under the MIT License - see LICENSE file for details.

## Acknowledgments

- [MediaPipe](https://mediapipe.dev/) for pose detection models
- [OpenCV](https://opencv.org/) for video processing
- [NumPy](https://numpy.org/) for numerical computations