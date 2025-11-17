#!/bin/bash
# Real Video Processing with FFmpeg Workflow

set -e

VIDEO_INPUT="${1:-video.mp4}"
EXERCISE="${2:-squat}"
OUTPUT_DIR="data/output"
FRAMES_DIR="$OUTPUT_DIR/frames"
ANNOTATED_DIR="$OUTPUT_DIR/annotated_frames"

echo "🎬 PAI Video Processing Pipeline"
echo "================================"
echo "Input: $VIDEO_INPUT"
echo "Exercise: $EXERCISE"
echo ""

# Step 1: Extract frames from video
echo "📹 Step 1: Extracting frames from video..."
mkdir -p "$FRAMES_DIR"
ffmpeg -i "$VIDEO_INPUT" -vf fps=30 "$FRAMES_DIR/frame_%05d.png" -hide_banner -loglevel warning
FRAME_COUNT=$(ls "$FRAMES_DIR"/*.png | wc -l)
echo "✅ Extracted $FRAME_COUNT frames"
echo ""

# Step 2: Process with PAI (currently uses mock, but ONNX inference is real)
echo "🧠 Step 2: Running pose detection and analysis..."
export DYLD_LIBRARY_PATH=/opt/homebrew/lib:$DYLD_LIBRARY_PATH
cd pai-rust
./target/release/pai "../$VIDEO_INPUT" \
    --exercise "$EXERCISE" \
    --model-path models/rtmpose-s.onnx \
    --output-dir "../$OUTPUT_DIR" \
    --no-video

echo ""
echo "✅ Analysis complete!"
echo ""

# Step 3: Create annotated video (placeholder - frame export not yet wired to main pipeline)
echo "📊 Step 3: Generated analysis files:"
ls -lh "$OUTPUT_DIR"/*.{csv,json,txt} 2>/dev/null || echo "No files found"
echo ""

# Step 4: Future - Create video from annotated frames (when frame export is wired up)
echo "🎥 Step 4: Video creation (manual for now):"
echo ""
echo "To create annotated video once frame export is implemented:"
echo "  ffmpeg -framerate 30 -i $ANNOTATED_DIR/frame_%05d.png \\"
echo "         -c:v libx264 -pix_fmt yuv420p \\"
echo "         -crf 18 \\"
echo "         $OUTPUT_DIR/annotated_video.mp4"
echo ""

# Alternative: Create side-by-side comparison video
echo "Alternative - Create side-by-side comparison:"
echo "  ffmpeg -framerate 30 -i $FRAMES_DIR/frame_%05d.png \\"
echo "         -framerate 30 -i $ANNOTATED_DIR/frame_%05d.png \\"
echo "         -filter_complex '[0:v][1:v]hstack=inputs=2[v]' \\"
echo "         -map '[v]' \\"
echo "         $OUTPUT_DIR/comparison_video.mp4"
echo ""

echo "📁 Results saved to: $OUTPUT_DIR"
