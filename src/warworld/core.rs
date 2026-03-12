
#[allow(dead_code)]

pub mod vector3
{
  use crate::warworld::precision::Real;

  use std::ops::MulAssign;
  use std::ops::AddAssign;
  use std::ops::SubAssign;
  use std::ops::Rem;
  use std::ops::RemAssign;
  use std::ops::{Add, Sub, Mul};


  #[derive(Clone, Copy, Debug)]
  pub struct Vec3
  {
    pub x: Real,
    pub y: Real,
    pub z: Real,
  }

  impl Vec3
  {
    pub fn zero() -> Self
    {
      Vec3 { x: 0.0, y: 0.0, z: 0.0 }
    }

    pub fn from(x: Real, y: Real, z: Real) -> Self
    {
      Vec3 { x, y, z }
    }

    pub fn invert(&mut self)
    {
      self.x = -self.x;
      self.y = -self.y;
      self.z = -self.z;
    }

    pub fn magnitude(&self) -> Real
    {
      ((self.x * self.x) + (self.y * self.y) + (self.z * self.z)).sqrt()
    }

    pub fn squared_magnitude(&self) -> Real
    {
      (self.x * self.x) + (self.y * self.y) + (self.z * self.z)
    }

    pub fn normalize(&mut self)
    {
      let mag = self.magnitude();
      if mag > 0.0
      {
        self.x /= mag;
        self.y /= mag;
        self.z /= mag;
      }
    }

    pub fn add_scaled_vector(&mut self, vector: &Vec3, scale: Real)
    {
      self.x += vector.x * scale;
      self.y += vector.y * scale;
      self.z += vector.z * scale;
    }

    pub fn component_product(&self, vector: &Vec3) -> Vec3
    {
      Vec3
      {
        x: self.x * vector.x,
        y: self.y * vector.y,
        z: self.z * vector.z,
      }
    }

    pub fn component_product_update(&mut self, vector: &Vec3)
    {
      self.x *= vector.x;
      self.y *= vector.y;
      self.z *= vector.z;
    }

    pub fn scalar_product(&self, vector: &Vec3) -> Real
    {
      (self.x * vector.x) + (self.y * vector.y) + (self.z * vector.z)
    }

    pub fn cross_product(&self, vector: &Vec3) -> Vec3
    {
      Vec3
      {
        x: (self.y * vector.z) - (self.z * vector.y),
        y: (self.z * vector.x) - (self.x * vector.z),
        z: (self.x * vector.y) - (self.y * vector.x),
      }
    }
  }

  impl MulAssign<Real> for Vec3
  {
    fn mul_assign(&mut self, rhs: Real)
    {
      self.x *= rhs;
      self.y *= rhs;
      self.z *= rhs;
    }
  }

  impl Mul<Real> for Vec3
  {
    type Output = Vec3;

    fn mul(self, rhs: Real) -> Vec3
    {
      Vec3
      {
        x: self.x * rhs,
        y: self.y * rhs,
        z: self.z * rhs,
      }
    }
  }

  impl Mul<Vec3> for Vec3
  {
    type Output = Vec3;
    fn mul(self, vector: Vec3) -> Vec3
    {
      Vec3
      {
        x: self.x * vector.x,
        y: self.y * vector.y,
        z: self.z * vector.z,
      }
    }
  }

  impl AddAssign<Vec3> for Vec3
  {
    fn add_assign(&mut self, rhs: Vec3)
    {
      self.x += rhs.x;
      self.y += rhs.y;
      self.z += rhs.z;
    }
  }

  impl Add for Vec3
  {
    type Output = Vec3;

    fn add(self, rhs: Vec3) -> Vec3
    {
      Vec3
      {
        x: self.x + rhs.x,
        y: self.y + rhs.y,
        z: self.z + rhs.z,
      }
    }
  }

  impl SubAssign<Vec3> for Vec3
  {
    fn sub_assign(&mut self, rhs: Vec3)
    {
      self.x -= rhs.x;
      self.y -= rhs.y;
      self.z -= rhs.z;
    }
  }

  impl Sub for Vec3
  {
    type Output = Vec3;

    fn sub(self, rhs: Vec3) -> Vec3
    {
      Vec3
      {
        x: self.x - rhs.x,
        y: self.y - rhs.y,
        z: self.z - rhs.z,
      }
    }
  }

  impl Rem for Vec3
  {
    type Output = Vec3;

    fn rem(self, vector: Vec3) -> Vec3
    {
        Vec3
        {
            x: self.y * vector.z - self.z * vector.y,
            y: self.z * vector.x - self.x * vector.z,
            z: self.x * vector.y - self.y * vector.x,
        }
    }
  }

  impl RemAssign for Vec3
  {
    fn rem_assign(&mut self, vector: Vec3)
    {
        let result = self.cross_product(&vector);
        self.x = result.x;
        self.y = result.y;
        self.z = result.z;
    }
  }
}
