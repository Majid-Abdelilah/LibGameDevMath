use std::fmt::{Debug, Display};

use crate::math::scalar::vec::Vec3;
use std::simd::prelude::*;
pub struct EAngle<T> {
    pitch: T,
    yaw: T,
    roll: T,
}

impl EAngle<f32x32> {
    pub fn new(pitch: f32x32, yaw: f32x32, roll: f32x32) -> Self {
        let pitch = (pitch) * (!(pitch > 89.0.into() || pitch < (-89.0).into())).into()
            + (89.0f32 * (pitch > 89.0.into()) as u8 as f32).into()
            + (-89.0f32 * (pitch < (-89.0).into()) as u8 as f32).into();
        let mut yaw = (yaw % 360.0.into() + 360.0.into()) % 360.0.into();

        yaw = (yaw - 360.0.into()) * (yaw > 180.0.into()).into()
            + yaw * (!(yaw > 180.0.into())).into();

        EAngle { pitch, yaw, roll }
    }
    pub fn set_p(&mut self, pitch: f32x32) {
        self.pitch = (pitch) * (!(pitch > 89.0.into() || pitch < (-89.0).into())).into()
            + (89.0f32 * (pitch > 89.0.into()) as u8 as f32).into()
            + (-89.0f32 * (pitch < (-89.0).into()) as u8 as f32).into();
    }
    pub fn set_y(&mut self, yaw: f32x32) {
        let mut yaw = (yaw % 360.0.into() + 360.0.into()) % 360.0.into();

        yaw = (yaw - 360.0.into()) * (yaw > 180.0.into()).into()
            + yaw * (!(yaw > 180.0.into())).into();
        self.yaw = yaw;
    }
    pub fn set_r(&mut self, roll: f32x32) {
        self.roll = roll;
    }

    pub fn get_p(&self) -> f32x32 {
        self.pitch
    }
    pub fn get_y(&self) -> f32x32 {
        self.yaw
    }
    pub fn get_r(&self) -> f32x32 {
        self.roll
    }

    pub fn to_vec3(&self) -> Vec3<f32x32> {
        Vec3::new(
            self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.sin() * self.pitch.cos(),
        )
    }
}
#[cfg(test)]
mod tests {
    use std::fmt::Debug;

    use super::*;

    #[test]
    fn set_p() {
        let mut eangle = EAngle::new(0.0f32, 0.0, 0.0);
        eangle.set_p(45.0);
        assert_eq!(eangle.get_p(), 45.0);
        eangle.set_p(90.0);
        assert_eq!(eangle.get_p(), 89.0);
        eangle.set_p(-45.0);
        assert_eq!(eangle.get_p(), -45.0);
        eangle.set_p(-90.0);
        assert_eq!(eangle.get_p(), -89.0);
    }

    #[test]
    fn set_y() {
        let mut eangle = EAngle::new(0.0f64, 0.0, 0.0);
        eangle.set_y(45.0);
        assert_eq!(eangle.get_y(), 45.0);
        eangle.set_y(3566.0);
        assert_eq!(eangle.get_y(), -34.0);
        eangle.set_y(-45.0);
        assert_eq!(eangle.get_y(), -45.0);
        eangle.set_y(-3566.0);
        assert_eq!(eangle.get_y(), 34.0);

        fn set_y_check<f32x32: Float + From<bool> + From<f32>>(
            eangle: &mut EAngle<f32x32>,
            yaw: f32x32,
        ) {
            let mut yaw = yaw;
            while yaw < (-180.0).into() {
                yaw = yaw + 360.0.into();
            }
            while yaw > (180.0).into() {
                yaw = yaw - 360.0.into();
            }
            eangle.yaw = yaw;
        }
        let yaw_angles = [
            32.0f64,
            774663746.0,
            555.0,
            360.0,
            180.0,
            181.0,
            -181.0 - 360.0,
            361.0,
            -361.0,
            775647588.0,
            -995885774.0,
        ];

        let mut check = EAngle::new(0.0, 0.0, 0.0);

        for angle in yaw_angles {
            eangle.set_y(angle);
            set_y_check(&mut check, angle);
            eprintln!("{angle}");
            assert_eq!(eangle.get_y(), check.get_y());
        }
    }
}
