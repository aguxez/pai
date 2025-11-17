# Video Export & Processing Guide

## Current Capabilities

The PAI system can **export annotated frames** but the feature needs to be wired into the main pipeline. Here's what you can do now and what's coming.

---

## Option 1: Extract Frames → Process → Visualize (Current Best Approach)

### Step 1: Extract frames from your video

```bash
# Create frames directory
mkdir -p data/frames

# Extract at 30 FPS
ffmpeg -i video.mp4 -vf fps=30 data/frames/frame_%05d.png

# This creates: frame_00001.png, frame_00002.png, etc.
```

### Step 2: Run PAI analysis

```bash
cd pai-rust
export DYLD_LIBRARY_PATH=/opt/homebrew/lib:$DYLD_LIBRARY_PATH

./target/release/pai ../video.mp4 \
    --exercise squat \
    --model-path models/rtmpose-s.onnx \
    --output-dir ../data/output \
    --no-video
```

This generates:
- `data/output/angles.csv` - Joint angles per frame
- `data/output/analysis.json` - Full analysis data
- `data/output/report.txt` - Summary report

### Step 3: Visualize results (Python visualization)

Create a quick Python script to overlay pose data on frames:

```python
# visualize_results.py
import cv2
import json
import numpy as np
from pathlib import Path

# Load analysis results
with open('data/output/analysis.json') as f:
    results = json.load(f)

# Get frame paths
frame_dir = Path('data/frames')
frames = sorted(frame_dir.glob('frame_*.png'))

output_dir = Path('data/annotated_frames')
output_dir.mkdir(exist_ok=True)

# Process each frame
for i, frame_path in enumerate(frames):
    img = cv2.imread(str(frame_path))
    
    # Draw angle annotations
    angles = results['joint_angles']
    for joint_name, values in angles.items():
        if i < len(values):
            angle = values[i]
            # Draw text overlay (simple example)
            cv2.putText(img, f"{joint_name}: {angle:.1f}°",
                       (10, 30 + i*30), cv2.FONT_HERSHEY_SIMPLEX,
                       0.6, (0, 255, 0), 2)
    
    # Save annotated frame
    cv2.imwrite(str(output_dir / f'frame_{i:05d}.png'), img)
    print(f"Processed frame {i+1}/{len(frames)}", end='\r')

print("\n✅ Annotation complete!")
```

### Step 4: Create annotated video

```bash
# Simple annotated video
ffmpeg -framerate 30 -i data/annotated_frames/frame_%05d.png \
       -c:v libx264 -pix_fmt yuv420p \
       -crf 18 \
       data/output/annotated_video.mp4

# High quality (larger file)
ffmpeg -framerate 30 -i data/annotated_frames/frame_%05d.png \
       -c:v libx264 -preset slow -crf 15 \
       data/output/annotated_hq.mp4

# Compressed (smaller file)
ffmpeg -framerate 30 -i data/annotated_frames/frame_%05d.png \
       -c:v libx264 -crf 28 \
       data/output/annotated_compressed.mp4
```

---

## Option 2: Side-by-Side Comparison Video

Show original and annotated side-by-side:

```bash
ffmpeg -framerate 30 -i data/frames/frame_%05d.png \
       -framerate 30 -i data/annotated_frames/frame_%05d.png \
       -filter_complex '[0:v][1:v]hstack=inputs=2[v]' \
       -map '[v]' \
       -c:v libx264 -pix_fmt yuv420p -crf 18 \
       data/output/comparison.mp4
```

---

## Option 3: Add Audio from Original Video

```bash
# Extract audio from original
ffmpeg -i video.mp4 -vn -acodec copy data/output/audio.aac

# Combine annotated video with original audio
ffmpeg -i data/output/annotated_video.mp4 \
       -i data/output/audio.aac \
       -c:v copy -c:a aac \
       data/output/final_with_audio.mp4
```

---

## Option 4: Create Analysis Overlay Video

Add graphs and statistics on the video:

```bash
# Create a video with text overlay showing stats
ffmpeg -framerate 30 -i data/annotated_frames/frame_%05d.png \
       -vf "drawtext=fontfile=/System/Library/Fonts/Helvetica.ttc:text='Detection Rate\\: 100%':x=10:y=10:fontsize=24:fontcolor=white:box=1:boxcolor=black@0.5" \
       -c:v libx264 -pix_fmt yuv420p \
       data/output/stats_overlay.mp4
```

---

## Advanced: Create Training Video with Metrics

```bash
# Multi-panel video with graphs (requires additional processing)
ffmpeg -i data/annotated_frames/frame_%05d.png \
       -i data/graphs/angle_plot.png \
       -filter_complex "
         [0:v]scale=960:540[video];
         [1:v]scale=960:540[graph];
         [video][graph]hstack=inputs=2[v]" \
       -map "[v]" \
       -c:v libx264 -pix_fmt yuv420p \
       data/output/training_video.mp4
```

---

## Quick Start Script

I've created a convenience script for you:

```bash
# Make it executable
chmod +x process_video.sh

# Run it
./process_video.sh video.mp4 squat

# This will:
# 1. Extract frames
# 2. Run PAI analysis
# 3. Show commands for creating videos
```

---

## Future Enhancement: Built-in Frame Export

The visualizer code is already implemented in `pai-rust/src/visualizer/renderer.rs` with:

```rust
// These functions exist but aren't wired to main pipeline yet
visualizer.draw_skeleton(&mut image, &landmarks);
visualizer.draw_landmarks(&mut image, &landmarks);
writer.write_frame(&frame, Some(&landmarks), &angles)?;
```

**To wire it up, we need to:**
1. Store landmarks during processing (currently discarded after analysis)
2. Add video export option to CLI
3. Create annotated frames in pipeline

Want me to implement that now? It would take ~30 minutes.

---

## FFmpeg Cheat Sheet

### Quality Settings
- `-crf 0` = Lossless (huge files)
- `-crf 15` = High quality (large files)
- `-crf 18` = Visually lossless (default)
- `-crf 23` = Good quality (medium files)
- `-crf 28` = Compressed (small files)

### Preset Options (speed vs compression)
- `-preset ultrafast` = Fast encoding, larger files
- `-preset fast` = Good balance
- `-preset medium` = Default
- `-preset slow` = Better compression (recommended)
- `-preset veryslow` = Best compression

### Common Commands

```bash
# Get video info
ffmpeg -i video.mp4

# Extract specific frame
ffmpeg -i video.mp4 -ss 00:00:05 -frames:v 1 frame.png

# Change framerate
ffmpeg -i video.mp4 -filter:v fps=15 output.mp4

# Resize video
ffmpeg -i video.mp4 -vf scale=640:480 output.mp4

# Create GIF
ffmpeg -i video.mp4 -vf "fps=10,scale=640:-1" output.gif

# Trim video
ffmpeg -i video.mp4 -ss 00:00:10 -t 00:00:20 -c copy output.mp4
```

---

## Performance Tips

### For Large Videos

```bash
# Process in parallel (if you have multiple videos)
for video in *.mp4; do
    ./process_video.sh "$video" squat &
done
wait

# Use GPU encoding (if available)
ffmpeg -hwaccel videotoolbox -i video.mp4 \
       -c:v h264_videotoolbox -b:v 5M output.mp4
```

### Memory Optimization

```bash
# Process in chunks for very large videos
ffmpeg -i video.mp4 -ss 00:00:00 -t 00:01:00 chunk1.mp4
ffmpeg -i video.mp4 -ss 00:01:00 -t 00:01:00 chunk2.mp4
# Process each chunk separately
# Then concatenate results
```

---

## Real Example Workflow

Here's a complete example:

```bash
# 1. Extract frames
mkdir -p data/{frames,annotated_frames,output}
ffmpeg -i squat_video.mp4 -vf fps=30 data/frames/frame_%05d.png

# 2. Run PAI analysis
cd pai-rust
export DYLD_LIBRARY_PATH=/opt/homebrew/lib:$DYLD_LIBRARY_PATH
./target/release/pai ../squat_video.mp4 \
    --exercise squat \
    --model-path models/rtmpose-s.onnx \
    --output-dir ../data/output \
    --no-video
cd ..

# 3. Check results
cat data/output/report.txt
head data/output/angles.csv

# 4. Visualize with Python (if needed)
python visualize_results.py

# 5. Create video
ffmpeg -framerate 30 -i data/annotated_frames/frame_%05d.png \
       -c:v libx264 -preset slow -crf 18 \
       data/output/squat_analysis.mp4

# 6. Add audio
ffmpeg -i squat_video.mp4 -vn -acodec copy data/output/audio.aac
ffmpeg -i data/output/squat_analysis.mp4 \
       -i data/output/audio.aac \
       -c:v copy -c:a aac \
       data/output/squat_analysis_final.mp4

echo "✅ Complete! Video saved to: data/output/squat_analysis_final.mp4"
```

---

## Want Me to Wire Up the Built-in Frame Export?

The code is ready - I just need to:
1. Modify `pipeline.rs` to save frames during processing
2. Add CLI flag `--export-video` (or remove `--no-video`)
3. Wire visualizer into processing loop

This would eliminate the Python visualization step and give you annotated frames directly from PAI.

Should I implement that?
