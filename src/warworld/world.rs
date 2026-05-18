use crate::warworld::particle::Particle;
use crate::warworld::core::vector3::Vec3;
use crate::warworld::precision::Real;

pub struct World
{
    pub particles: Vec<Particle>,
}

impl World
{
    pub fn new() -> Self
    {
        let mut particles = Vec::new();

        for i in 0..10
        {
            let x_start = -0.9 + i as Real * 0.2;
            let y_start = 0.8;

            let particle = Particle{
                position: Vec3::from(x_start, y_start, 0.0),

                velocity: Vec3::from((i as f32 - 5.0) * 0.02, 0.0, 0.0),

                acceleration: Vec3::from(0.0, -0.5, 0.0),

                dampening: 0.999,

                inverse_mass: 1.0,

                force_accumulated: Vec3::zero(),
            };

            particles.push(particle);
        }

        World{
            particles,
        }
    }

    pub fn update(&mut self, duration: Real)
    {
        for p in &mut self.particles{
            p.integrate(duration);

            let bound = 0.9;

            if p.position.x > bound
            {
                p.position.x = bound;
                p.velocity.x *= -0.8;
            }
            if p.position.x < -bound
            {
                p.position.x = -bound;
                p.velocity.x *= -0.8;
            }
            if p.position.y > bound
            {
                p.position.y = bound;
                p.velocity.y *= -0.8;
            }
            if p.position.y < -bound
            {
                p.position.y = -bound;
                p.velocity.y *= -0.8;
            }

        }
    }
}