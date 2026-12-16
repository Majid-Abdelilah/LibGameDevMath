#![feature(portable_simd)]
use crate::math::scalar::vec::Vec3;
use std::simd::prelude::*;
pub type Vec3f32x32 = Vec3<f32x32>;
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}
mod math;
#[cfg(test)]
mod tests {

    use super::*;

    use super::*;

    #[test]
    fn simd_add_vec3() {
        let vec1 = Vec3f32x32::new(f32x32::splat(1.0), f32x32::splat(2.0), f32x32::splat(3.0));
        let vec2 = Vec3f32x32::new(f32x32::splat(1.0), f32x32::splat(2.0), f32x32::splat(3.0));
        assert_eq!(
            vec1 + vec2,
            Vec3f32x32::new(f32x32::splat(2.0), f32x32::splat(4.0), f32x32::splat(6.0))
        );
    }
    #[test]
    fn simd_sub_vec3() {
        let vec1 = Vec3f32x32::new(f32x32::splat(1.0), f32x32::splat(2.0), f32x32::splat(3.0));
        let vec2 = Vec3f32x32::new(f32x32::splat(2.0), f32x32::splat(6.0), f32x32::splat(5.0));
        assert_eq!(
            vec1 - vec2,
            Vec3f32x32::new(
                -f32x32::splat(1.0),
                -f32x32::splat(4.0),
                -f32x32::splat(2.0)
            )
        );
    }
    #[test]
    fn simd_mul_vec3() {
        let vec1 = Vec3f32x32::new(f32x32::splat(1.0), f32x32::splat(2.0), f32x32::splat(3.0));
        assert_eq!(
            vec1 * f32x32::splat(2.0),
            Vec3f32x32::new(f32x32::splat(2.0), f32x32::splat(4.0), f32x32::splat(6.0))
        );
    }
    #[test]
    fn simd_div_vec3() {
        let vec1 = Vec3f32x32::new(f32x32::splat(1.0), f32x32::splat(2.0), f32x32::splat(3.0));
        assert_eq!(
            vec1 / f32x32::splat(2.0),
            Vec3f32x32::new(f32x32::splat(0.5), f32x32::splat(1.0), f32x32::splat(1.5))
        );
    }
    #[test]
    fn simd_length_vec3() {
        let vec1 = Vec3f32x32::new(
            f32x32::splat(1.0f32),
            f32x32::splat(2.0),
            f32x32::splat(3.0),
        );
        assert_eq!(vec1.length(), 3.7416575.into());
    }

    // #[test]
    // fn simd_length_sqrt_vec3() {
    //     let vec1 = Vec3f32x32::new(1.0, 2.0, 3.0);
    //     assert_relative_eq!(vec1.length_sqrt(), 14.0);
    // }
    // #[test]
    // fn simd_normalize_f32_vec3() {
    //     let vec1 = Vec3f32x32::new(1.0f32, 2.0, 3.0);
    //     assert_relative_eq!(
    //         vec1.normalize(),
    //         Vec3f32x32::new(0.26726124, 0.5345225, 0.8017837)
    //     );
    //     assert_relative_eq!(vec1.normalize().length(), 1.0);
    // }

    // #[test]
    // fn simd_dot_vec3() {
    //     let vec1 = Vec3f32x32::new(10.0f32, 10.0, 10.0);
    //     let vec2 = Vec3f32x32::new(-10.0f32, -10.0, -10.0);
    //     assert_relative_eq!(vec1.normalize().dot(&vec2.normalize()), -1.0);

    //     let vec1 = Vec3f32x32::new(10.0f32, 10.0, 10.0);
    //     let vec2 = Vec3f32x32::new(10.0f32, 10.0, 10.0);

    //     assert_relative_eq!(vec1.normalize().dot(&vec2.normalize()), 1.0);

    //     let vec1 = Vec3f32x32::new(20.0f32, 30.0, 20.0);
    //     let vec2 = Vec3f32x32::new(-30.0f32, 40.0, -30.0);

    //     assert_relative_eq!(vec1.normalize().dot(&vec2.normalize()), 0.0);
    // }
    // #[test]
    // fn simd_lerp_vec3() {
    //     let vec1 = Vec3f32x32::new(0.0f32, 0.0, 0.0);
    //     let vec2 = Vec3f32x32::new(-10.0f32, 30.0, 10.0);
    //     assert_relative_eq!(
    //         Vec3f32x32::lerp(&vec1, &vec2, 0.5),
    //         Vec3f32x32::new(-5.0, 15.0, 5.0)
    //     );
    // }
    // #[test]
    // fn simd_lerp_dt_vec3() {
    //     let vec1 = Vec3f32x32::new(0.0f32, 0.0, 0.0);
    //     let vec2 = Vec3f32x32::new(-10.0f32, 30.0, 10.0);
    //     assert_relative_eq!(
    //         Vec3f32x32::aproach(&vec1, &vec2, 2.0),
    //         (vec2 - vec1).normalize() * 2.0
    //     );
    //     assert_relative_eq!(
    //         Vec3f32x32::aproach(&vec1, &vec2, 70.0),
    //         Vec3f32x32::new(-10.0f32, 30.0, 10.0)
    //     );
    // }
    // #[test]
    // fn simd_cross_vec3() {
    //     let vec1 = Vec3f32x32::new(0.0f32, 1.0, 0.0);
    //     let vec2 = Vec3f32x32::new(1.0f32, 0.0, 0.0);
    //     assert_relative_eq!(vec1.cross(vec2), Vec3f32x32::new(0.0, 0.0, -1.0));
    //     assert_relative_eq!(vec2.cross(vec1), Vec3f32x32::new(0.0, 0.0, 1.0));
    //     let vec1 = Vec3f32x32::new(-2.0f32, 5.0, 3.0);
    //     let vec2 = Vec3f32x32::new(1.0f32, 4.0, -2.0);
    //     assert_relative_eq!(
    //         vec1.cross(vec2),
    //         Vec3f32x32::new(-22.0000, -1.0000, -13.0000)
    //     );
    //     assert_relative_eq!(vec2.cross(vec1), Vec3f32x32::new(22.0000, 1.0000, 13.0000));
    // }
}
