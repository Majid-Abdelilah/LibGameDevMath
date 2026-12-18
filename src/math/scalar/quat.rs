use std::{
    f32::consts::PI,
    simd::{StdFloat, prelude::*},
};

use crate::{
    Mat4f32x32,
    math::scalar::{quat, vec::Vec3},
};
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Quat<T> {
    w: T,
    v: Vec3<T>,
}

impl Quat<f32x32> {
    pub fn new(axis: &Vec3<f32x32>, angle: f32x32) -> Self {
        let angle = angle / f32x32::splat(360.0) * f32x32::splat(PI) * f32x32::splat(2.0);
        let vec = *axis * (angle / f32x32::splat(2.0)).sin();
        Quat {
            w: (angle / f32x32::splat(2.0)).cos(),
            v: vec,
        }
    }
    pub fn inverse(&self) -> Self {
        Quat {
            w: self.w,
            v: -self.v,
        }
    }

    pub fn mul(&self, rhs: &Self) -> Self {
        Quat {
            w: rhs.w * self.w - rhs.v.dot(&self.v),
            v: self.v * rhs.w + rhs.v * self.w + self.v.cross(&rhs.v),
        }
    }
}

#[cfg(test)]
mod tests {
    type Vec3f32x32 = Vec3<f32x32>;

    use super::*;
    #[test]
    fn rotate_0_deg() {
        let q = Quat::new(
            &Vec3::new(f32x32::splat(1.0), f32x32::splat(0.0), f32x32::splat(0.0)),
            f32x32::splat(0.0),
        );
        assert_eq!(
            q,
            Quat {
                w: f32x32::splat(1.0),
                x: f32x32::splat(0.0),
                y: f32x32::splat(0.0),
                z: f32x32::splat(0.0)
            }
        )
    }

    #[test]
    fn rotate_90_deg() {
        let q = Quat::new(
            &Vec3::new(f32x32::splat(1.0), f32x32::splat(0.0), f32x32::splat(0.0)),
            f32x32::splat(90.0),
        );
        assert_eq!(
            q,
            Quat {
                w: f32x32::splat(0.70710677),
                x: f32x32::splat(0.70710677),
                y: f32x32::splat(0.0),
                z: f32x32::splat(0.0)
            }
        )
    }
    #[test]
    fn rotate_180_deg() {
        let q = Quat::new(
            &Vec3::new(f32x32::splat(1.0), f32x32::splat(0.0), f32x32::splat(0.0)),
            f32x32::splat(180.0),
        );
        assert_eq!(
            q,
            Quat {
                w: f32x32::splat(-4.371139e-8),
                x: f32x32::splat(1.0),
                y: f32x32::splat(0.0),
                z: f32x32::splat(0.0)
            }
        )
    }
}
