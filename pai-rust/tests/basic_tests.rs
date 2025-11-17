use pai::types::*;
use pai::analyzer::JointAnalyzer;

#[test]
fn test_angle_calculation() {
    let p1 = Landmark { x: 0.0, y: 1.0, z: 0.0, confidence: 1.0 };
    let p2 = Landmark { x: 0.0, y: 0.0, z: 0.0, confidence: 1.0 };
    let p3 = Landmark { x: 1.0, y: 0.0, z: 0.0, confidence: 1.0 };

    let angle = JointAnalyzer::calculate_angle(&p1, &p2, &p3);
    assert!((angle - 90.0).abs() < 0.1, "Expected ~90°, got {}", angle);
}

#[test]
fn test_straight_line_angle() {
    let p1 = Landmark { x: 0.0, y: 0.0, z: 0.0, confidence: 1.0 };
    let p2 = Landmark { x: 1.0, y: 0.0, z: 0.0, confidence: 1.0 };
    let p3 = Landmark { x: 2.0, y: 0.0, z: 0.0, confidence: 1.0 };

    let angle = JointAnalyzer::calculate_angle(&p1, &p2, &p3);
    assert!((angle - 180.0).abs() < 0.1, "Expected ~180°, got {}", angle);
}

#[test]
fn test_zero_length_vectors() {
    let p1 = Landmark { x: 0.0, y: 0.0, z: 0.0, confidence: 1.0 };
    let p2 = Landmark { x: 0.0, y: 0.0, z: 0.0, confidence: 1.0 };
    let p3 = Landmark { x: 1.0, y: 0.0, z: 0.0, confidence: 1.0 };

    let angle = JointAnalyzer::calculate_angle(&p1, &p2, &p3);
    assert_eq!(angle, 0.0, "Expected 0° for zero-length vectors");
}