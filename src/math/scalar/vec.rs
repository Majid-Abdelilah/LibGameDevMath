use approx::{AbsDiffEq, RelativeEq};
use num_traits::{AsPrimitive, Float, FromPrimitive, clamp, float::FloatCore};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vec3<T> {
    x: T,
    y: T,
    z: T,
}
impl<T: Copy> Vec3<T> {
    pub fn new(x: T, y: T, z: T) -> Vec3<T> {
        Vec3 { x, y, z }
    }

    pub fn new_one(all: T) -> Vec3<T> {
        Vec3 {
            x: all,
            y: all,
            z: all,
        }
    }
}

// impl Vec3<bool> {
//     pub fn as_f32(&self) -> Vec3<impl Float> {
//         Vec3 {
//             x: (self.x as u8) as f32,
//             y: (self.y as u8) as f32,
//             z: (self.z as u8) as f32,
//         }
//     }
// }

impl<T: Float + FloatCore + From<u8> + From<f32>> Vec3<T> {
    // pub fn as_vec3_f32(&self) -> Vec3<f32> {
    //     Vec3::new(self.x.as_(), self.y.as_(), self.z.as_())
    // }
    // pub fn as_vec3_f64(&self) -> Vec3<f64> {
    //     Vec3::new(self.x.as_(), self.y.as_(), self.z.as_())
    // }

    pub fn length(&self) -> T {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    pub fn length_sqrt(&self) -> T {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    pub fn normalize(&self) -> Vec3<T> {
        let len = self.length();
        *self / len
    }

    pub fn dot(&self, rhs: &Self) -> T {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    pub fn lerp(current: &Self, goal: &Self, t: T) -> Vec3<T> {
        let t = FloatCore::clamp(t, 0.0.into(), 1.0.into());
        let diff = *goal - *current;
        *current + diff * Vec3::new_one(t)
    }

    /// truth table of (res.x >= goal.x) * (goal.x > 0.0.into())
    /// cond  | false | true
    /// false | false | false
    /// true  | false | true
    /// truth table of !(res.x >= goal.x) * !(goal.x > 0.0.into())
    /// cond  | false | true
    /// false | true  | false
    /// true  | false | false
    pub fn aproach(current: &Self, goal: &Self, dt: T) -> Vec3<T> {
        let diff_normalized = (*goal - *current).normalize();
        let res = *current + diff_normalized * Vec3::new_one(dt);
        let res_to_goal_sign = (goal.x - res.x) >= 0.0.into();
        let condition = res_to_goal_sign != (diff_normalized.x >= 0.0.into());
        let cond_true: T = (condition as u8).into();
        let cond_false: T = (!condition as u8).into();
        *goal * cond_true + res * cond_false
    }

    pub fn clamp(&self, min: Vec3<T>, max: Vec3<T>) -> Vec3<T> {
        Vec3 {
            x: FloatCore::clamp(self.x, min.x, max.x),
            y: FloatCore::clamp(self.y, min.y, max.y),
            z: FloatCore::clamp(self.z, min.z, max.z),
        }
    }

    pub fn cross(&self, rhs: Vec3<T>) -> Vec3<T> {
        Vec3::new(
            self.y * rhs.z - self.z * rhs.y,
            self.z * rhs.x - self.x * rhs.z,
            self.x * rhs.y - self.y * rhs.x,
        )
    }
}

// 1. RelativeEq requires AbsDiffEq as a supertrait
impl<T: AbsDiffEq> AbsDiffEq for Vec3<T>
where
    T::Epsilon: Clone,
{
    type Epsilon = T::Epsilon;

    fn default_epsilon() -> Self::Epsilon {
        T::default_epsilon()
    }

    fn abs_diff_eq(&self, other: &Self, epsilon: Self::Epsilon) -> bool {
        T::abs_diff_eq(&self.x, &other.x, epsilon.clone())
            && T::abs_diff_eq(&self.y, &other.y, epsilon.clone())
            && T::abs_diff_eq(&self.z, &other.z, epsilon)
    }
}

// 2. Implement RelativeEq by delegating to T
impl<T: RelativeEq> RelativeEq for Vec3<T>
where
    T::Epsilon: Clone,
{
    fn default_max_relative() -> Self::Epsilon {
        T::default_max_relative()
    }

    fn relative_eq(
        &self,
        other: &Self,
        epsilon: Self::Epsilon,
        max_relative: Self::Epsilon,
    ) -> bool {
        T::relative_eq(&self.x, &other.x, epsilon.clone(), max_relative.clone())
            && T::relative_eq(&self.y, &other.y, epsilon.clone(), max_relative.clone())
            && T::relative_eq(&self.z, &other.z, epsilon, max_relative)
    }
}

impl<T: Float> std::ops::Add<Vec3<T>> for Vec3<T> {
    type Output = Vec3<T>;
    fn add(self, rhs: Vec3<T>) -> Self::Output {
        Vec3 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}
impl<T: Float> std::ops::Sub<Vec3<T>> for Vec3<T> {
    type Output = Vec3<T>;
    fn sub(self, rhs: Vec3<T>) -> Self::Output {
        Vec3 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}
impl<T: Float> std::ops::Mul<T> for Vec3<T> {
    type Output = Vec3<T>;

    fn mul(self, rhs: T) -> Self::Output {
        Vec3 {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        }
    }
}

impl<T: Float> std::ops::Div<T> for Vec3<T> {
    type Output = Vec3<T>;

    fn div(self, rhs: T) -> Self::Output {
        Vec3 {
            x: self.x / rhs,
            y: self.y / rhs,
            z: self.z / rhs,
        }
    }
}
impl<T: Float> std::ops::Mul<Vec3<T>> for Vec3<T> {
    type Output = Vec3<T>;

    fn mul(self, rhs: Vec3<T>) -> Self::Output {
        Vec3 {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
            z: self.z * rhs.z,
        }
    }
}

impl<T: Float> std::ops::Div<Vec3<T>> for Vec3<T> {
    type Output = Vec3<T>;

    fn div(self, rhs: Vec3<T>) -> Self::Output {
        Vec3 {
            x: self.x / rhs.x,
            y: self.y / rhs.y,
            z: self.z / rhs.z,
        }
    }
}

impl<T: PartialOrd + Copy> Vec3<T> {
    fn lt<T2: Copy + From<bool>>(&self, other: &Self) -> Vec3<T2> {
        Vec3::new(
            (self.x < other.x).into(),
            (self.y < other.y).into(),
            (self.z < other.z).into(),
        )
    }
    fn le<T2: Copy + From<bool>>(&self, other: &Self) -> Vec3<T2> {
        Vec3::new(
            (self.x <= other.x).into(),
            (self.y <= other.y).into(),
            (self.z <= other.z).into(),
        )
    }
    fn gt<T2: Copy + From<bool>>(&self, other: &Self) -> Vec3<T2> {
        Vec3::new(
            (self.x > other.x).into(),
            (self.y > other.y).into(),
            (self.z > other.z).into(),
        )
    }
    fn ge<T2: Copy + From<bool>>(&self, other: &Self) -> Vec3<T2> {
        Vec3::new(
            (self.x >= other.x).into(),
            (self.y >= other.y).into(),
            (self.z >= other.z).into(),
        )
    }
}
#[cfg(test)]
mod tests {
    use approx::{assert_relative_eq, assert_relative_ne};

    use super::*;

    #[test]
    fn add_vec3() {
        let vec1 = Vec3::new(1.0, 2.0, 3.0);
        let vec2 = Vec3::new(1.0, 2.0, 3.0);
        assert_relative_eq!(vec1 + vec2, Vec3::new(2.0, 4.0, 6.0));
    }
    #[test]
    fn sub_vec3() {
        let vec1 = Vec3::new(1.0, 2.0, 3.0);
        let vec2 = Vec3::new(2.0, 6.0, 5.0);
        assert_relative_eq!(vec1 - vec2, Vec3::new(-1.0, -4.0, -2.0));
    }
    #[test]
    fn mul_vec3() {
        let vec1 = Vec3::new(1.0, 2.0, 3.0);
        assert_relative_eq!(vec1 * 2.0, Vec3::new(2.0, 4.0, 6.0));
    }
    #[test]
    fn div_vec3() {
        let vec1 = Vec3::new(1.0, 2.0, 3.0);
        assert_relative_eq!(vec1 / 2.0, Vec3::new(0.5, 1.0, 1.5));
    }
    #[test]
    fn length_vec3() {
        let vec1 = Vec3::new(1.0f32, 2.0, 3.0);
        assert_relative_eq!(vec1.length(), 3.7416575);
    }

    #[test]
    fn length_sqrt_vec3() {
        let vec1 = Vec3::new(1.0, 2.0, 3.0);
        assert_relative_eq!(vec1.length_sqrt(), 14.0);
    }
    #[test]
    fn normalize_f32_vec3() {
        let vec1 = Vec3::new(1.0f32, 2.0, 3.0);
        assert_relative_eq!(
            vec1.normalize(),
            Vec3::new(0.26726124, 0.5345225, 0.8017837)
        );
        assert_relative_eq!(vec1.normalize().length(), 1.0);
    }

    #[test]
    fn dot_vec3() {
        let vec1 = Vec3::new(10.0f32, 10.0, 10.0);
        let vec2 = Vec3::new(-10.0f32, -10.0, -10.0);
        assert_relative_eq!(vec1.normalize().dot(&vec2.normalize()), -1.0);

        let vec1 = Vec3::new(10.0f32, 10.0, 10.0);
        let vec2 = Vec3::new(10.0f32, 10.0, 10.0);

        assert_relative_eq!(vec1.normalize().dot(&vec2.normalize()), 1.0);

        let vec1 = Vec3::new(20.0f32, 30.0, 20.0);
        let vec2 = Vec3::new(-30.0f32, 40.0, -30.0);

        assert_relative_eq!(vec1.normalize().dot(&vec2.normalize()), 0.0);
    }
    #[test]
    fn lerp_vec3() {
        let vec1 = Vec3::new(0.0f32, 0.0, 0.0);
        let vec2 = Vec3::new(-10.0f32, 30.0, 10.0);
        assert_relative_eq!(Vec3::lerp(&vec1, &vec2, 0.5), Vec3::new(-5.0, 15.0, 5.0));
    }
    #[test]
    fn lerp_dt_vec3() {
        let vec1 = Vec3::new(0.0f32, 0.0, 0.0);
        let vec2 = Vec3::new(-10.0f32, 30.0, 10.0);
        assert_relative_eq!(
            Vec3::aproach(&vec1, &vec2, 2.0),
            (vec2 - vec1).normalize() * 2.0
        );
        assert_relative_eq!(
            Vec3::aproach(&vec1, &vec2, 70.0),
            Vec3::new(-10.0f32, 30.0, 10.0)
        );
    }
    #[test]
    fn cross_vec3() {
        let vec1 = Vec3::new(0.0f32, 1.0, 0.0);
        let vec2 = Vec3::new(1.0f32, 0.0, 0.0);
        assert_relative_eq!(vec1.cross(vec2), Vec3::new(0.0, 0.0, -1.0));
        assert_relative_eq!(vec2.cross(vec1), Vec3::new(0.0, 0.0, 1.0));
        let vec1 = Vec3::new(-2.0f32, 5.0, 3.0);
        let vec2 = Vec3::new(1.0f32, 4.0, -2.0);
        assert_relative_eq!(vec1.cross(vec2), Vec3::new(-22.0000, -1.0000, -13.0000));
        assert_relative_eq!(vec2.cross(vec1), Vec3::new(22.0000, 1.0000, 13.0000));
    }
}
