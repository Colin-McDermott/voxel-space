use bevy::prelude::*;
use bevy::math::DVec3;

/// Gravitational constant (scaled for game)
pub const G: f64 = 6.67430e-11;

/// Component for celestial bodies (planets, moons, stations)
#[derive(Component)]
pub struct CelestialBody {
    pub mass: f64,          // kg
    pub radius: f64,        // meters
}

/// High-precision position for orbital mechanics
#[derive(Component)]
pub struct OrbitalPosition {
    pub position: DVec3,    // meters, double precision
    pub velocity: DVec3,    // m/s
}

/// Resource tracking all celestial bodies
#[derive(Resource, Default)]
pub struct CelestialBodies {
    pub bodies: Vec<Entity>,
}

/// System for N-body orbital mechanics
pub fn orbital_system(
    time: Res<Time>,
    mut bodies: Query<(Entity, &CelestialBody, &mut OrbitalPosition)>,
) {
    let dt = time.delta_secs_f64();

    // First, collect all body data for N-body calculations
    let body_data: Vec<(Entity, f64, DVec3)> = bodies
        .iter()
        .map(|(e, b, p)| (e, b.mass, p.position))
        .collect();

    // Calculate and apply accelerations
    for (entity, _body, mut pos) in bodies.iter_mut() {
        let mut acceleration = DVec3::ZERO;

        // Calculate gravitational pull from all other bodies
        for (other_entity, other_mass, other_position) in &body_data {
            if entity == *other_entity {
                continue;
            }

            let direction = *other_position - pos.position;
            let distance_sq = direction.length_squared();

            if distance_sq < 1.0 {
                continue; // Prevent division by zero / extreme forces
            }

            let force_magnitude = G * other_mass / distance_sq;
            acceleration += direction.normalize() * force_magnitude;
        }

        // Update velocity
        pos.velocity += acceleration * dt;

        // Update position
        let velocity = pos.velocity;
        pos.position += velocity * dt + 0.5 * acceleration * dt * dt;
    }
}

/// Calculate orbital velocity for a circular orbit
pub fn circular_orbit_velocity(central_mass: f64, orbital_radius: f64) -> f64 {
    (G * central_mass / orbital_radius).sqrt()
}

/// Calculate orbital period for a circular orbit
pub fn orbital_period(central_mass: f64, orbital_radius: f64) -> f64 {
    2.0 * std::f64::consts::PI * (orbital_radius.powi(3) / (G * central_mass)).sqrt()
}

/// Spawn a planet
pub fn spawn_planet(
    commands: &mut Commands,
    bodies: &mut CelestialBodies,
    position: DVec3,
    velocity: DVec3,
    mass: f64,
    radius: f64,
) -> Entity {
    let entity = commands.spawn((
        CelestialBody { mass, radius },
        OrbitalPosition { position, velocity },
    )).id();

    bodies.bodies.push(entity);
    entity
}
