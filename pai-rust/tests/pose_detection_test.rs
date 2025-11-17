use pai::pose::detector::PoseDetector;
use pai::config::PoseConfig;
use image::DynamicImage;

#[test]
fn test_pose_detection_integration() {
    // Test the complete pose detection pipeline
    
    let config = PoseConfig {
        model_path: "models/rtmpose-s.onnx".to_string(),
        min_confidence: 0.5,
        use_gpu: false,
    };

    let mut detector = PoseDetector::new(&config).expect("Failed to create pose detector");
    
    // Validate model exists
    if std::path::Path::new("models/rtmpose-s.onnx").exists() {
        detector.validate_model().expect("Model validation failed");
    }

    // Test detection on a few frames
    let test_image = DynamicImage::new_rgb8(640, 480);
    
    for frame_num in 0..5 {
        let result = detector.detect(&test_image)
            .expect("Pose detection should not panic");
        
        if let Some(pose) = result {
            println!("Frame {}: {} keypoints detected", frame_num, pose.landmarks.len());
            assert_eq!(pose.landmarks.len(), 17);
            assert_eq!(pose.frame_number, frame_num);
            
            // Check that all keypoints have valid coordinates
            for landmark in &pose.landmarks {
                assert!(landmark.x >= 0.0 && landmark.x <= 1.0);
                assert!(landmark.y >= 0.0 && landmark.y <= 1.0);
                assert!(landmark.confidence >= 0.0 && landmark.confidence <= 1.0);
            }
        }
    }
    
    // Test frame counter reset
    detector.reset_frame_count();
    
    let result = detector.detect(&test_image).expect("Detection after reset failed");
    if let Some(pose) = result {
        assert_eq!(pose.frame_number, 0);
    }
}