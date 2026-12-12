use std::fmt::{Debug, Display};

use num_traits::{Float, float::FloatCore};

use crate::math::scalar::vec::Vec3;

pub struct EAngle<T> {
    pitch: T,
    yaw: T,
    roll: T,
}

impl<T: Float + FloatCore + From<bool> + From<f32> + Display> EAngle<T> {
    pub fn new(pitch: T, yaw: T, roll: T) -> Self {
        let pitch = (pitch) * (!(pitch > 89.0.into() || pitch < (-89.0).into())).into()
            + (89.0f32 * (pitch > 89.0.into()) as u8 as f32).into()
            + (-89.0f32 * (pitch < (-89.0).into()) as u8 as f32).into();
        let mut yaw = (yaw % 360.0.into() + 360.0.into()) % 360.0.into();

        yaw = (yaw - 360.0.into()) * (yaw > 180.0.into()).into()
            + yaw * (!(yaw > 180.0.into())).into();

        EAngle { pitch, yaw, roll }
    }
    pub fn set_p(&mut self, pitch: T) {
        self.pitch = (pitch) * (!(pitch > 89.0.into() || pitch < (-89.0).into())).into()
            + (89.0f32 * (pitch > 89.0.into()) as u8 as f32).into()
            + (-89.0f32 * (pitch < (-89.0).into()) as u8 as f32).into();
    }
    pub fn set_y(&mut self, yaw: T) {
        let mut yaw = (yaw % 360.0.into() + 360.0.into()) % 360.0.into();

        yaw = (yaw - 360.0.into()) * (yaw > 180.0.into()).into()
            + yaw * (!(yaw > 180.0.into())).into();
        self.yaw = yaw;
    }
    pub fn set_r(&mut self, roll: T) {
        self.roll = roll;
    }

    pub fn get_p(&self) -> T {
        self.pitch
    }
    pub fn get_y(&self) -> T {
        self.yaw
    }
    pub fn get_r(&self) -> T {
        self.roll
    }

    pub fn to_vec3(&self) -> Vec3<T> {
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

    use approx::{assert_relative_eq, assert_relative_ne};

    use super::*;

    #[test]
    fn set_p() {
        let mut eangle = EAngle::new(0.0f32, 0.0, 0.0);
        eangle.set_p(45.0);
        assert_relative_eq!(eangle.get_p(), 45.0);
        eangle.set_p(90.0);
        assert_relative_eq!(eangle.get_p(), 89.0);
        eangle.set_p(-45.0);
        assert_relative_eq!(eangle.get_p(), -45.0);
        eangle.set_p(-90.0);
        assert_relative_eq!(eangle.get_p(), -89.0);
    }

    #[test]
    fn set_y() {
        let mut eangle = EAngle::new(0.0f64, 0.0, 0.0);
        eangle.set_y(45.0);
        assert_relative_eq!(eangle.get_y(), 45.0);
        eangle.set_y(3566.0);
        assert_relative_eq!(eangle.get_y(), -34.0);
        eangle.set_y(-45.0);
        assert_relative_eq!(eangle.get_y(), -45.0);
        eangle.set_y(-3566.0);
        assert_relative_eq!(eangle.get_y(), 34.0);

        fn set_y_check<T: Float + From<bool> + From<f32>>(eangle: &mut EAngle<T>, yaw: T) {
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
            assert_relative_eq!(eangle.get_y(), check.get_y());
        }
    }
}
