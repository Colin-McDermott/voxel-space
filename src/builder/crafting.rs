// Crafted items - what you get from the item builder
// These become placeable machines in ships

use super::components::{Component, PlacedComponent};
use super::kinetics::{analyze_kinetics, StressUnits, RPM};
use bevy::prelude::*;

/// Types of craftable items
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum CraftedItemType {
    /// Moves fluids through pipes
    Pump,
    /// Moves gas/air
    Fan,
    /// Actuator for doors, etc.
    Actuator,
    /// Generic rotating machine (has bearing for external power)
    RotaryMachine,
    /// Pressure-triggered device
    PressureSwitch,
    /// Manual control
    ManualSwitch,
    /// Unknown/invalid configuration
    Unknown,
}

impl CraftedItemType {
    pub fn name(&self) -> &'static str {
        match self {
            CraftedItemType::Pump => "Pump",
            CraftedItemType::Fan => "Fan",
            CraftedItemType::Actuator => "Actuator",
            CraftedItemType::RotaryMachine => "Rotary Machine",
            CraftedItemType::PressureSwitch => "Pressure Switch",
            CraftedItemType::ManualSwitch => "Manual Switch",
            CraftedItemType::Unknown => "Unknown Device",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            CraftedItemType::Pump => "Moves fluid through connected pipes",
            CraftedItemType::Fan => "Moves gas/air for ventilation",
            CraftedItemType::Actuator => "Linear motion for doors and mechanisms",
            CraftedItemType::RotaryMachine => "Accepts external rotation input",
            CraftedItemType::PressureSwitch => "Triggers based on gas pressure",
            CraftedItemType::ManualSwitch => "Manual on/off control",
            CraftedItemType::Unknown => "Invalid component configuration",
        }
    }
}

/// A crafted item ready to place in ships
#[derive(Clone, Debug)]
pub struct CraftedItem {
    /// What type of item this is
    pub item_type: CraftedItemType,
    /// Display name (can be customized)
    pub name: String,
    /// Grid size (bounding box)
    pub size: IVec3,
    /// SU capacity (if has internal power)
    pub su_capacity: StressUnits,
    /// SU consumption
    pub su_consumption: StressUnits,
    /// Operating RPM
    pub rpm: RPM,
    /// Does it need external power (has bearing input)?
    pub needs_external_power: bool,
    /// Does it have pipe connections?
    pub has_pipe_port: bool,
    /// Does it have wire connections?
    pub has_wire_port: bool,
    /// Validation issues
    pub issues: Vec<String>,
    /// Is this item valid and craftable?
    pub is_valid: bool,
}

impl CraftedItem {
    pub fn invalid(reason: &str) -> Self {
        Self {
            item_type: CraftedItemType::Unknown,
            name: "Invalid".to_string(),
            size: IVec3::ONE,
            su_capacity: 0.0,
            su_consumption: 0.0,
            rpm: 0.0,
            needs_external_power: false,
            has_pipe_port: false,
            has_wire_port: false,
            issues: vec![reason.to_string()],
            is_valid: false,
        }
    }
}

/// Grid for building items
pub struct ItemGrid {
    pub size: u32,
    cells: Vec<Option<PlacedComponent>>,
}

impl ItemGrid {
    pub fn new(size: u32) -> Self {
        let total = (size * size * size) as usize;
        Self {
            size,
            cells: vec![None; total],
        }
    }

    fn index(&self, pos: IVec3) -> Option<usize> {
        if pos.x < 0 || pos.y < 0 || pos.z < 0 {
            return None;
        }
        let (x, y, z) = (pos.x as u32, pos.y as u32, pos.z as u32);
        if x >= self.size || y >= self.size || z >= self.size {
            return None;
        }
        Some((x + y * self.size + z * self.size * self.size) as usize)
    }

    pub fn get(&self, pos: IVec3) -> Option<&PlacedComponent> {
        self.index(pos).and_then(|i| self.cells[i].as_ref())
    }

    pub fn set(&mut self, pos: IVec3, component: Option<PlacedComponent>) {
        if let Some(i) = self.index(pos) {
            self.cells[i] = component;
        }
    }

    pub fn clear(&mut self) {
        self.cells.fill(None);
    }

    /// Get all filled positions
    pub fn filled_positions(&self) -> Vec<IVec3> {
        self.cells
            .iter()
            .enumerate()
            .filter_map(|(i, cell)| {
                cell.as_ref().map(|_| {
                    let i = i as u32;
                    let x = i % self.size;
                    let y = (i / self.size) % self.size;
                    let z = i / (self.size * self.size);
                    IVec3::new(x as i32, y as i32, z as i32)
                })
            })
            .collect()
    }

    /// Count components of a type
    pub fn count(&self, component: Component) -> usize {
        self.cells
            .iter()
            .filter(|c| c.as_ref().map(|p| p.component == component).unwrap_or(false))
            .count()
    }

    /// Check if grid has any components
    pub fn is_empty(&self) -> bool {
        self.cells.iter().all(|c| c.is_none())
    }

    /// Get bounding box of filled cells
    pub fn bounding_box(&self) -> Option<(IVec3, IVec3)> {
        let positions = self.filled_positions();
        if positions.is_empty() {
            return None;
        }

        let mut min = positions[0];
        let mut max = positions[0];

        for pos in &positions {
            min = min.min(*pos);
            max = max.max(*pos);
        }

        Some((min, max))
    }
}

/// Analyze an item grid and determine what it crafts into
pub fn analyze_item(grid: &ItemGrid) -> CraftedItem {
    if grid.is_empty() {
        return CraftedItem::invalid("No components placed");
    }

    let positions = grid.filled_positions();

    // Get kinetic properties for analysis
    let get_props = |pos: IVec3| -> Option<super::kinetics::KineticProperties> {
        grid.get(pos).and_then(|placed| placed.kinetic_properties())
    };

    let kinetic_analysis = analyze_kinetics(&positions, get_props);

    // Count components
    let has_pump_head = grid.count(Component::PumpHead) > 0;
    let has_fan_blade = grid.count(Component::FanBlade) > 0;
    let has_piston = grid.count(Component::Piston) > 0;
    let has_bearing = grid.count(Component::Bearing) > 0;
    let has_motor = grid.count(Component::Motor) > 0;
    let has_hand_crank = grid.count(Component::HandCrank) > 0;
    let has_turbine = grid.count(Component::Turbine) > 0;
    let has_pipe_port = grid.count(Component::PipePort) > 0;
    let has_wire_port = grid.count(Component::WirePort) > 0;
    let has_pressure_sensor = grid.count(Component::PressureSensor) > 0;
    let has_lever = grid.count(Component::Lever) > 0;
    let has_contact_switch = grid.count(Component::ContactSwitch) > 0;

    let has_internal_power = has_motor || has_hand_crank || has_turbine;

    // Calculate totals from kinetic analysis
    let total_su_capacity: StressUnits = kinetic_analysis
        .networks
        .iter()
        .map(|n| n.su_capacity)
        .sum();
    let total_su_consumption: StressUnits = kinetic_analysis
        .networks
        .iter()
        .map(|n| n.su_consumed)
        .sum();
    let base_rpm: RPM = kinetic_analysis
        .networks
        .iter()
        .map(|n| n.base_rpm)
        .max_by(|a, b| a.partial_cmp(b).unwrap())
        .unwrap_or(0.0);

    // Collect issues (but filter out power issues if has bearing for external power)
    let mut issues: Vec<String> = Vec::new();

    // Only report power issues if there's no bearing (external power input)
    if !has_bearing {
        // Add kinetic analysis issues
        issues.extend(kinetic_analysis.issues.iter().cloned());

        // Check for overstressed networks
        let overstressed = kinetic_analysis.networks.iter().any(|n| n.overstressed);
        if overstressed {
            issues.push("Network is overstressed - add more power".to_string());
        }
    }

    // Check for disconnected kinetic components (always relevant)
    if kinetic_analysis.networks.len() > 1 {
        issues.push(format!(
            "{} separate kinetic networks - connect them",
            kinetic_analysis.networks.len()
        ));
    }

    // Determine item type
    let item_type = if has_pump_head && (has_internal_power || has_bearing) {
        CraftedItemType::Pump
    } else if has_fan_blade && (has_internal_power || has_bearing) {
        CraftedItemType::Fan
    } else if has_piston && (has_internal_power || has_bearing) {
        CraftedItemType::Actuator
    } else if has_bearing && !has_internal_power {
        CraftedItemType::RotaryMachine
    } else if has_pressure_sensor {
        CraftedItemType::PressureSwitch
    } else if has_lever || has_contact_switch {
        CraftedItemType::ManualSwitch
    } else {
        CraftedItemType::Unknown
    };

    // Validation
    let needs_power = has_pump_head || has_fan_blade || has_piston;
    let has_power = has_internal_power || has_bearing;

    if needs_power && !has_power {
        issues.push("Machine needs power source or bearing for external power".to_string());
    }

    if has_motor && !has_wire_port {
        issues.push("Motor needs wire port for power input".to_string());
    }

    if has_turbine && !has_pipe_port {
        issues.push("Turbine needs pipe port for fluid input".to_string());
    }

    if (has_pump_head || has_fan_blade) && !has_pipe_port {
        issues.push("Pump/Fan needs pipe port for fluid connection".to_string());
    }

    let is_valid = issues.is_empty() && item_type != CraftedItemType::Unknown;

    // Calculate size
    let size = grid
        .bounding_box()
        .map(|(min, max)| max - min + IVec3::ONE)
        .unwrap_or(IVec3::ONE);

    CraftedItem {
        item_type: item_type.clone(),
        name: item_type.name().to_string(),
        size,
        su_capacity: total_su_capacity,
        su_consumption: total_su_consumption,
        rpm: base_rpm,
        needs_external_power: has_bearing && !has_internal_power,
        has_pipe_port,
        has_wire_port,
        issues,
        is_valid,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::kinetics::RotationAxis;

    #[test]
    fn test_empty_grid() {
        let grid = ItemGrid::new(8);
        let item = analyze_item(&grid);
        assert!(!item.is_valid);
    }

    #[test]
    fn test_simple_pump() {
        let mut grid = ItemGrid::new(8);

        // Motor -> Shaft -> Pump Head, with pipe port
        grid.set(IVec3::new(0, 0, 0), Some(PlacedComponent::new(Component::Motor)));
        grid.set(IVec3::new(0, 1, 0), Some(PlacedComponent::new(Component::Shaft)));
        grid.set(IVec3::new(0, 2, 0), Some(PlacedComponent::new(Component::PumpHead)));
        grid.set(IVec3::new(1, 2, 0), Some(PlacedComponent::new(Component::PipePort)));
        grid.set(IVec3::new(1, 0, 0), Some(PlacedComponent::new(Component::WirePort)));

        let item = analyze_item(&grid);

        assert_eq!(item.item_type, CraftedItemType::Pump);
        assert!(item.is_valid, "Issues: {:?}", item.issues);
        assert!(item.su_capacity > 0.0);
    }

    #[test]
    fn test_manual_fan() {
        let mut grid = ItemGrid::new(8);

        // Hand crank -> shaft -> fan blade
        grid.set(IVec3::new(0, 0, 0), Some(PlacedComponent::new(Component::HandCrank)));
        grid.set(IVec3::new(0, 1, 0), Some(PlacedComponent::new(Component::Shaft)));
        grid.set(IVec3::new(0, 2, 0), Some(PlacedComponent::new(Component::FanBlade)));
        grid.set(IVec3::new(1, 2, 0), Some(PlacedComponent::new(Component::PipePort)));

        let item = analyze_item(&grid);

        assert_eq!(item.item_type, CraftedItemType::Fan);
        assert!(item.is_valid, "Issues: {:?}", item.issues);
    }

    #[test]
    fn test_external_power_machine() {
        let mut grid = ItemGrid::new(8);

        // Bearing -> shaft -> pump head (needs external rotation)
        grid.set(IVec3::new(0, 0, 0), Some(PlacedComponent::new(Component::Bearing)));
        grid.set(IVec3::new(0, 1, 0), Some(PlacedComponent::new(Component::Shaft)));
        grid.set(IVec3::new(0, 2, 0), Some(PlacedComponent::new(Component::PumpHead)));
        grid.set(IVec3::new(1, 2, 0), Some(PlacedComponent::new(Component::PipePort)));

        let item = analyze_item(&grid);

        assert_eq!(item.item_type, CraftedItemType::Pump);
        assert!(item.needs_external_power);
        assert!(item.is_valid, "Issues: {:?}", item.issues);
    }

    #[test]
    fn test_overstressed() {
        let mut grid = ItemGrid::new(8);

        // Hand crank (32 SU) trying to power piston (32 SU) - exactly at limit
        grid.set(IVec3::new(0, 0, 0), Some(PlacedComponent::new(Component::HandCrank)));
        grid.set(IVec3::new(0, 1, 0), Some(PlacedComponent::new(Component::Shaft)));
        grid.set(IVec3::new(0, 2, 0), Some(PlacedComponent::new(Component::Piston)));

        let item = analyze_item(&grid);

        // 32 SU == 32 SU, should be valid
        assert_eq!(item.item_type, CraftedItemType::Actuator);
    }
}
