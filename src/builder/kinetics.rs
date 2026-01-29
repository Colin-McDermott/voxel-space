// Create-style kinetics system
// Rotational power with stress units (SU), speed, and torque

use bevy::prelude::*;
use std::collections::{HashMap, HashSet, VecDeque};

/// Stress Units - measure of rotational power
/// Power sources provide SU capacity, machines consume SU
pub type StressUnits = f32;

/// Rotations per minute
pub type RPM = f32;

/// Direction of rotation
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RotationDirection {
    Clockwise,
    CounterClockwise,
}

impl RotationDirection {
    pub fn reversed(self) -> Self {
        match self {
            Self::Clockwise => Self::CounterClockwise,
            Self::CounterClockwise => Self::Clockwise,
        }
    }
}

/// Axis along which rotation occurs
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RotationAxis {
    X,
    Y,
    Z,
}

impl RotationAxis {
    /// Get the unit vector for this axis
    pub fn to_vec3(self) -> Vec3 {
        match self {
            Self::X => Vec3::X,
            Self::Y => Vec3::Y,
            Self::Z => Vec3::Z,
        }
    }

    /// Get perpendicular axes (for cogwheel meshing)
    pub fn perpendicular(self) -> [Self; 2] {
        match self {
            Self::X => [Self::Y, Self::Z],
            Self::Y => [Self::X, Self::Z],
            Self::Z => [Self::X, Self::Y],
        }
    }
}

/// Rotational state of a kinetic component
#[derive(Clone, Copy, Debug)]
pub struct RotationState {
    pub axis: RotationAxis,
    pub direction: RotationDirection,
    pub rpm: RPM,
}

impl RotationState {
    pub fn new(axis: RotationAxis, direction: RotationDirection, rpm: RPM) -> Self {
        Self { axis, direction, rpm }
    }

    pub fn stopped(axis: RotationAxis) -> Self {
        Self {
            axis,
            direction: RotationDirection::Clockwise,
            rpm: 0.0,
        }
    }

    /// Reverse the direction
    pub fn reversed(self) -> Self {
        Self {
            direction: self.direction.reversed(),
            ..self
        }
    }

    /// Scale the RPM (for gearing)
    pub fn scaled(self, factor: f32) -> Self {
        Self {
            rpm: self.rpm * factor,
            ..self
        }
    }
}

/// A kinetic network - connected components that share rotation
#[derive(Debug)]
pub struct KineticNetwork {
    /// All positions in this network
    pub members: HashSet<IVec3>,
    /// Total SU capacity from power sources
    pub su_capacity: StressUnits,
    /// Total SU consumed by machines
    pub su_consumed: StressUnits,
    /// Base RPM of the network (from power source)
    pub base_rpm: RPM,
    /// Is the network over-stressed (consumption > capacity)?
    pub overstressed: bool,
}

impl KineticNetwork {
    pub fn new() -> Self {
        Self {
            members: HashSet::new(),
            su_capacity: 0.0,
            su_consumed: 0.0,
            base_rpm: 0.0,
            overstressed: false,
        }
    }

    /// Available stress capacity
    pub fn available_su(&self) -> StressUnits {
        (self.su_capacity - self.su_consumed).max(0.0)
    }

    /// Utilization percentage (0-100+)
    pub fn utilization(&self) -> f32 {
        if self.su_capacity <= 0.0 {
            if self.su_consumed > 0.0 { 100.0 } else { 0.0 }
        } else {
            (self.su_consumed / self.su_capacity) * 100.0
        }
    }
}

impl Default for KineticNetwork {
    fn default() -> Self {
        Self::new()
    }
}

/// How a component connects kinetically
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionType {
    /// Shaft - connects along its axis only
    Axial,
    /// Cogwheel - connects to adjacent cogwheels perpendicular to axis
    Cog,
    /// Large cogwheel - meshes with small cogs, 2x speed change
    LargeCog,
    /// Gearbox - connects two perpendicular axes
    Gearbox,
    /// Bearing - rotation input/output point
    Bearing,
    /// Belt - connects to pulleys at distance (not implemented yet)
    Belt,
}

/// Component's kinetic properties
#[derive(Clone, Debug)]
pub struct KineticProperties {
    /// How this component connects
    pub connection: ConnectionType,
    /// Axis of rotation (for shafts, cogs)
    pub axis: RotationAxis,
    /// SU provided (for power sources)
    pub su_provided: StressUnits,
    /// SU consumed (for machines)
    pub su_consumed: StressUnits,
    /// Speed multiplier (for gearing)
    pub speed_multiplier: f32,
    /// Base RPM if this is a power source
    pub source_rpm: Option<RPM>,
}

impl Default for KineticProperties {
    fn default() -> Self {
        Self {
            connection: ConnectionType::Axial,
            axis: RotationAxis::Y,
            su_provided: 0.0,
            su_consumed: 0.0,
            speed_multiplier: 1.0,
            source_rpm: None,
        }
    }
}

/// Result of analyzing kinetic networks in a grid
#[derive(Debug)]
pub struct KineticAnalysis {
    /// All networks found
    pub networks: Vec<KineticNetwork>,
    /// Which network each position belongs to
    pub position_to_network: HashMap<IVec3, usize>,
    /// Rotation state at each position
    pub rotation_states: HashMap<IVec3, RotationState>,
    /// Errors/warnings
    pub issues: Vec<String>,
}

/// Analyze kinetic connections in a grid
pub fn analyze_kinetics<F>(
    filled_positions: &[IVec3],
    get_properties: F,
) -> KineticAnalysis
where
    F: Fn(IVec3) -> Option<KineticProperties>,
{
    let mut analysis = KineticAnalysis {
        networks: Vec::new(),
        position_to_network: HashMap::new(),
        rotation_states: HashMap::new(),
        issues: Vec::new(),
    };

    let mut visited: HashSet<IVec3> = HashSet::new();

    // Find all kinetic networks via flood fill
    for &start_pos in filled_positions {
        if visited.contains(&start_pos) {
            continue;
        }

        let Some(start_props) = get_properties(start_pos) else {
            continue;
        };

        // Skip non-kinetic components
        if !is_kinetic(&start_props) {
            continue;
        }

        // Flood fill to find connected network
        let mut network = KineticNetwork::new();
        let mut queue = VecDeque::new();
        queue.push_back((start_pos, start_props.axis, RotationDirection::Clockwise, 1.0f32));

        let network_idx = analysis.networks.len();
        let mut source_rpm: Option<RPM> = None;

        while let Some((pos, _expected_axis, direction, speed_mult)) = queue.pop_front() {
            if visited.contains(&pos) {
                continue;
            }

            let Some(props) = get_properties(pos) else {
                continue;
            };

            if !is_kinetic(&props) {
                continue;
            }

            visited.insert(pos);
            network.members.insert(pos);
            analysis.position_to_network.insert(pos, network_idx);

            // Track power sources and consumers
            network.su_capacity += props.su_provided;
            network.su_consumed += props.su_consumed;

            if let Some(rpm) = props.source_rpm {
                if source_rpm.is_none() {
                    source_rpm = Some(rpm);
                }
            }

            // Store rotation state
            let rpm = source_rpm.unwrap_or(0.0) * speed_mult;
            analysis.rotation_states.insert(pos, RotationState::new(props.axis, direction, rpm));

            // Find connected neighbors based on connection type
            let neighbors = find_kinetic_neighbors(pos, &props, &get_properties);
            for (neighbor_pos, new_dir, new_mult) in neighbors {
                if !visited.contains(&neighbor_pos) {
                    let combined_mult = speed_mult * new_mult * props.speed_multiplier;
                    queue.push_back((neighbor_pos, props.axis, new_dir, combined_mult));
                }
            }
        }

        if !network.members.is_empty() {
            network.base_rpm = source_rpm.unwrap_or(0.0);
            network.overstressed = network.su_consumed > network.su_capacity;

            if network.overstressed {
                analysis.issues.push(format!(
                    "Network {} is overstressed: {:.0}/{:.0} SU",
                    analysis.networks.len(),
                    network.su_consumed,
                    network.su_capacity
                ));
            }

            if network.su_capacity == 0.0 && network.su_consumed > 0.0 {
                analysis.issues.push(format!(
                    "Network {} has no power source",
                    analysis.networks.len()
                ));
            }

            analysis.networks.push(network);
        }
    }

    analysis
}

fn is_kinetic(props: &KineticProperties) -> bool {
    // Component is kinetic if it has any kinetic connection type
    matches!(
        props.connection,
        ConnectionType::Axial
            | ConnectionType::Cog
            | ConnectionType::LargeCog
            | ConnectionType::Gearbox
            | ConnectionType::Bearing
            | ConnectionType::Belt
    )
}

fn find_kinetic_neighbors<F>(
    pos: IVec3,
    props: &KineticProperties,
    get_properties: &F,
) -> Vec<(IVec3, RotationDirection, f32)>
where
    F: Fn(IVec3) -> Option<KineticProperties>,
{
    let mut neighbors = Vec::new();

    match props.connection {
        ConnectionType::Axial | ConnectionType::Bearing => {
            // Shafts connect along their axis
            let axis_vec = match props.axis {
                RotationAxis::X => IVec3::X,
                RotationAxis::Y => IVec3::Y,
                RotationAxis::Z => IVec3::Z,
            };

            for dir in [axis_vec, -axis_vec] {
                let neighbor_pos = pos + dir;
                if let Some(neighbor_props) = get_properties(neighbor_pos) {
                    // Connects to shafts/bearings on same axis
                    if matches!(neighbor_props.connection, ConnectionType::Axial | ConnectionType::Bearing)
                        && neighbor_props.axis == props.axis
                    {
                        neighbors.push((neighbor_pos, RotationDirection::Clockwise, 1.0));
                    }
                    // Connects to cogs on same axis
                    if matches!(neighbor_props.connection, ConnectionType::Cog | ConnectionType::LargeCog)
                        && neighbor_props.axis == props.axis
                    {
                        neighbors.push((neighbor_pos, RotationDirection::Clockwise, 1.0));
                    }
                }
            }
        }

        ConnectionType::Cog => {
            // Small cog connects along axis (like shaft)
            let axis_vec = match props.axis {
                RotationAxis::X => IVec3::X,
                RotationAxis::Y => IVec3::Y,
                RotationAxis::Z => IVec3::Z,
            };

            for dir in [axis_vec, -axis_vec] {
                let neighbor_pos = pos + dir;
                if let Some(neighbor_props) = get_properties(neighbor_pos) {
                    if matches!(
                        neighbor_props.connection,
                        ConnectionType::Axial | ConnectionType::Cog | ConnectionType::LargeCog | ConnectionType::Bearing
                    ) && neighbor_props.axis == props.axis
                    {
                        neighbors.push((neighbor_pos, RotationDirection::Clockwise, 1.0));
                    }
                }
            }

            // Cog meshes with adjacent cogs perpendicular to axis
            let perp_dirs = get_perpendicular_directions(props.axis);
            for dir in perp_dirs {
                let neighbor_pos = pos + dir;
                if let Some(neighbor_props) = get_properties(neighbor_pos) {
                    if matches!(neighbor_props.connection, ConnectionType::Cog)
                        && neighbor_props.axis == props.axis
                    {
                        // Meshing cogs reverse direction
                        neighbors.push((neighbor_pos, RotationDirection::CounterClockwise, 1.0));
                    }
                    if matches!(neighbor_props.connection, ConnectionType::LargeCog)
                        && neighbor_props.axis == props.axis
                    {
                        // Large cog = 2x speed reduction
                        neighbors.push((neighbor_pos, RotationDirection::CounterClockwise, 0.5));
                    }
                }
            }
        }

        ConnectionType::LargeCog => {
            // Large cog connects along axis
            let axis_vec = match props.axis {
                RotationAxis::X => IVec3::X,
                RotationAxis::Y => IVec3::Y,
                RotationAxis::Z => IVec3::Z,
            };

            for dir in [axis_vec, -axis_vec] {
                let neighbor_pos = pos + dir;
                if let Some(neighbor_props) = get_properties(neighbor_pos) {
                    if matches!(
                        neighbor_props.connection,
                        ConnectionType::Axial | ConnectionType::Cog | ConnectionType::Bearing
                    ) && neighbor_props.axis == props.axis
                    {
                        neighbors.push((neighbor_pos, RotationDirection::Clockwise, 1.0));
                    }
                }
            }

            // Large cog meshes with small cogs perpendicular
            let perp_dirs = get_perpendicular_directions(props.axis);
            for dir in perp_dirs {
                let neighbor_pos = pos + dir;
                if let Some(neighbor_props) = get_properties(neighbor_pos) {
                    if matches!(neighbor_props.connection, ConnectionType::Cog)
                        && neighbor_props.axis == props.axis
                    {
                        // Small cog on large = 2x speed increase
                        neighbors.push((neighbor_pos, RotationDirection::CounterClockwise, 2.0));
                    }
                }
            }
        }

        ConnectionType::Gearbox => {
            // Gearbox connects on all 6 faces, changing axis
            for (dir, new_axis) in [
                (IVec3::X, RotationAxis::X),
                (IVec3::NEG_X, RotationAxis::X),
                (IVec3::Y, RotationAxis::Y),
                (IVec3::NEG_Y, RotationAxis::Y),
                (IVec3::Z, RotationAxis::Z),
                (IVec3::NEG_Z, RotationAxis::Z),
            ] {
                let neighbor_pos = pos + dir;
                if let Some(neighbor_props) = get_properties(neighbor_pos) {
                    if matches!(
                        neighbor_props.connection,
                        ConnectionType::Axial | ConnectionType::Cog | ConnectionType::Bearing
                    ) && neighbor_props.axis == new_axis
                    {
                        neighbors.push((neighbor_pos, RotationDirection::Clockwise, 1.0));
                    }
                }
            }
        }

        ConnectionType::Belt => {
            // Belt connections would need distance checking - not implemented yet
        }
    }

    neighbors
}

fn get_perpendicular_directions(axis: RotationAxis) -> [IVec3; 4] {
    match axis {
        RotationAxis::X => [IVec3::Y, IVec3::NEG_Y, IVec3::Z, IVec3::NEG_Z],
        RotationAxis::Y => [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z],
        RotationAxis::Z => [IVec3::X, IVec3::NEG_X, IVec3::Y, IVec3::NEG_Y],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_shaft_network() {
        // Three shafts in a line along Y axis
        let positions = vec![
            IVec3::new(0, 0, 0),
            IVec3::new(0, 1, 0),
            IVec3::new(0, 2, 0),
        ];

        let get_props = |pos: IVec3| -> Option<KineticProperties> {
            if positions.contains(&pos) {
                Some(KineticProperties {
                    connection: ConnectionType::Axial,
                    axis: RotationAxis::Y,
                    ..default()
                })
            } else {
                None
            }
        };

        let analysis = analyze_kinetics(&positions, get_props);

        assert_eq!(analysis.networks.len(), 1);
        assert_eq!(analysis.networks[0].members.len(), 3);
    }

    #[test]
    fn test_powered_network() {
        let positions = vec![
            IVec3::new(0, 0, 0), // Motor
            IVec3::new(0, 1, 0), // Shaft
        ];

        let get_props = |pos: IVec3| -> Option<KineticProperties> {
            match pos {
                p if p == IVec3::new(0, 0, 0) => Some(KineticProperties {
                    connection: ConnectionType::Axial,
                    axis: RotationAxis::Y,
                    su_provided: 256.0,
                    source_rpm: Some(32.0),
                    ..default()
                }),
                p if p == IVec3::new(0, 1, 0) => Some(KineticProperties {
                    connection: ConnectionType::Axial,
                    axis: RotationAxis::Y,
                    ..default()
                }),
                _ => None,
            }
        };

        let analysis = analyze_kinetics(&positions, get_props);

        assert_eq!(analysis.networks.len(), 1);
        assert_eq!(analysis.networks[0].su_capacity, 256.0);
        assert_eq!(analysis.networks[0].base_rpm, 32.0);
        assert!(!analysis.networks[0].overstressed);
    }

    #[test]
    fn test_meshing_cogs() {
        // Two cogs next to each other
        let positions = vec![
            IVec3::new(0, 0, 0),
            IVec3::new(1, 0, 0), // Adjacent on X
        ];

        let get_props = |pos: IVec3| -> Option<KineticProperties> {
            if positions.contains(&pos) {
                Some(KineticProperties {
                    connection: ConnectionType::Cog,
                    axis: RotationAxis::Y, // Rotating around Y
                    ..default()
                })
            } else {
                None
            }
        };

        let analysis = analyze_kinetics(&positions, get_props);

        assert_eq!(analysis.networks.len(), 1);
        assert_eq!(analysis.networks[0].members.len(), 2);

        // Check they have opposite rotations
        let rot0 = analysis.rotation_states.get(&IVec3::new(0, 0, 0)).unwrap();
        let rot1 = analysis.rotation_states.get(&IVec3::new(1, 0, 0)).unwrap();
        assert_ne!(rot0.direction, rot1.direction);
    }
}
