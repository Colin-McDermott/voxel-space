use super::{CelestialBody, OrbitalPosition, G};
use bevy::math::DVec3;
use bevy::prelude::*;

/// Component indicating local gravity at a position
#[derive(Component)]
pub struct LocalGravity {
    /// Direction of gravity (normalized, points toward massive body)
    pub direction: Vec3,
    /// Strength of gravity in m/s²
    pub strength: f32,
}

impl Default for LocalGravity {
    fn default() -> Self {
        Self {
            direction: Vec3::NEG_Y,
            strength: 9.81,
        }
    }
}

/// Marker for entities affected by local gravity
#[derive(Component)]
pub struct GravityAffected {
    /// If attached to a ship/station, gravity points toward floor
    pub ship_floor_normal: Option<Vec3>,
}

/// System to calculate local gravity for affected entities
pub fn local_gravity_system(
    celestial_bodies: Query<(&CelestialBody, &OrbitalPosition)>,
    mut gravity_affected: Query<(&Transform, &mut LocalGravity, Option<&GravityAffected>)>,
) {
    for (transform, mut local_gravity, affected) in gravity_affected.iter_mut() {
        // Check if we're on a ship with artificial floor gravity
        if let Some(affected) = affected {
            if let Some(floor_normal) = affected.ship_floor_normal {
                // Artificial gravity pointing toward ship floor
                local_gravity.direction = -floor_normal;
                local_gravity.strength = 9.81; // Standard 1g
                continue;
            }
        }

        // Calculate gravity from celestial bodies
        let position = transform.translation.as_dvec3();
        let mut total_gravity = DVec3::ZERO;

        for (body, orbital_pos) in celestial_bodies.iter() {
            let direction = orbital_pos.position - position;
            let distance_sq = direction.length_squared();

            if distance_sq < 1.0 {
                continue;
            }

            let _distance = distance_sq.sqrt();
            let gravity_magnitude = G * body.mass / distance_sq;

            total_gravity += direction.normalize() * gravity_magnitude;
        }

        let strength = total_gravity.length() as f32;
        if strength > 0.001 {
            local_gravity.direction = total_gravity.normalize().as_vec3();
            local_gravity.strength = strength;
        } else {
            // Microgravity
            local_gravity.direction = Vec3::NEG_Y;
            local_gravity.strength = 0.0;
        }
    }
}

/// Calculate surface gravity of a celestial body
pub fn surface_gravity(mass: f64, radius: f64) -> f32 {
    (G * mass / (radius * radius)) as f32
}

/// Check if a position is within the atmosphere of any celestial body
pub fn in_atmosphere(
    position: DVec3,
    bodies: &Query<(&CelestialBody, &OrbitalPosition)>,
) -> Option<(f32, f32)> {
    // Returns (pressure_ratio, altitude) if in atmosphere

    for (body, orbital_pos) in bodies.iter() {
        let distance = (position - orbital_pos.position).length();
        let altitude = distance - body.radius;

        // Simple atmosphere model: extends to 2x radius, exponential falloff
        let atmosphere_height = body.radius; // Atmosphere as thick as planet radius
        if altitude < atmosphere_height && altitude > 0.0 {
            // Exponential pressure falloff
            let scale_height = atmosphere_height / 8.0; // Similar to Earth
            let pressure_ratio = (-altitude / scale_height).exp() as f32;
            return Some((pressure_ratio, altitude as f32));
        }
    }

    None
}
