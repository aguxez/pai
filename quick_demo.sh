#!/bin/bash
# Quick Demo of Video Processing with FFmpeg

echo "🎬 PAI Video Export Demo"
echo "========================"
echo ""

# Check video exists
if [ ! -f "video.mp4" ]; then
    echo "❌ video.mp4 not found"
    exit 1
fi

# Get video info
echo "📹 Video Information:"
ffmpeg -i video.mp4 2>&1 | grep -E "Duration|Stream.*Video"
echo ""

# Extract first 5 frames as example
echo "📸 Extracting sample frames..."
mkdir -p demo_frames
ffmpeg -i video.mp4 -vf fps=30 -frames:v 5 demo_frames/frame_%03d.png -hide_banner -loglevel error
echo "✅ Extracted 5 frames to demo_frames/"
ls -lh demo_frames/
echo ""

# Show what a full export would look like
echo "📊 Full Processing Example:"
echo ""
echo "1️⃣  Extract all frames:"
echo "   ffmpeg -i video.mp4 -vf fps=30 data/frames/frame_%05d.png"
echo ""
echo "2️⃣  Run PAI analysis:"
echo "   cd pai-rust && ./target/release/pai ../video.mp4 --exercise squat --model-path models/rtmpose-s.onnx"
echo ""
echo "3️⃣  Create annotated video:"
echo "   ffmpeg -framerate 30 -i data/annotated_frames/frame_%05d.png -c:v libx264 -crf 18 output.mp4"
echo ""

# Create a sample text overlay video
echo "🎥 Creating demo video with overlay..."
ffmpeg -loop 1 -i demo_frames/frame_001.png -t 2 \
       -vf "drawtext=text='PAI Exercise Analysis':x=(w-text_w)/2:y=50:fontsize=48:fontcolor=white:box=1:boxcolor=black@0.7:boxborderw=5" \
       -c:v libx264 -pix_fmt yuv420p \
       demo_overlay.mp4 -hide_banner -loglevel error

echo "✅ Created demo_overlay.mp4"
echo ""
echo "🎯 Try: open demo_overlay.mp4"
