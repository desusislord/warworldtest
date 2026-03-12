
#[allow(dead_code)]
use crate::warworld::core::vector3::Vec3;
use crate::warworld::precision::Real;

pub struct Particle
{
  pub position: Vec3,
  pub velocity: Vec3,
  pub acceleration: Vec3,

  pub dampening: Real,
  pub inverse_mass: Real,
  pub force_accumulated: Vec3,
}

impl Particle
{
  pub fn integrate(&mut self, duration:Real)
  {
    if self.inverse_mass <= 0.0
    {
      return;
    }
    self.position.add_scaled_vector(&self.velocity, duration);

    let mut resulting_acceleration: Vec3 = self.acceleration;
    resulting_acceleration.add_scaled_vector(&self.force_accumulated, self.inverse_mass);

    self.velocity.add_scaled_vector(&resulting_acceleration, duration);

    self.velocity *= self.dampening.powf(duration);

    self.force_accumulated = Vec3::zero();
  }
}
