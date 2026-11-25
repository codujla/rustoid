pub struct Pose {
    pub x: f32,
    pub y: f32,
    pub theta: f32,
}

pub struct RobotState {
    pub position: Pose,
}

impl Default for Pose {
    fn default() -> Self {
        Pose {
            x: 0.0,
            y: 0.0,
            theta: 0.0,
        }
    }
}

impl Default for RobotState {
    fn default() -> Self {
        RobotState {
            position: Pose::default(),
        }
    }
}
