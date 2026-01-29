// Player inventory system

use bevy::prelude::*;

/// Items that can be in the player's inventory
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum InventoryItem {
    // Craftable machines
    Pump,
    Fan,
    Actuator,
    PressureSwitch,
    ManualSwitch,
    // Raw materials
    Iron,
    Copper,
    Glass,
    Circuit,
}

impl InventoryItem {
    pub fn name(&self) -> &'static str {
        match self {
            InventoryItem::Pump => "Pump",
            InventoryItem::Fan => "Fan",
            InventoryItem::Actuator => "Actuator",
            InventoryItem::PressureSwitch => "Pressure Switch",
            InventoryItem::ManualSwitch => "Manual Switch",
            InventoryItem::Iron => "Iron",
            InventoryItem::Copper => "Copper",
            InventoryItem::Glass => "Glass",
            InventoryItem::Circuit => "Circuit",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            InventoryItem::Pump => "Moves fluids through pipes",
            InventoryItem::Fan => "Circulates air and gases",
            InventoryItem::Actuator => "Linear motion for doors/mechanisms",
            InventoryItem::PressureSwitch => "Triggers on gas pressure",
            InventoryItem::ManualSwitch => "Manual on/off control",
            InventoryItem::Iron => "Basic metal for construction",
            InventoryItem::Copper => "Conductive metal for wiring",
            InventoryItem::Glass => "Transparent material",
            InventoryItem::Circuit => "Electronic control component",
        }
    }
}

/// Blueprint for craftable items
#[derive(Clone, Debug)]
pub struct Blueprint {
    pub result: InventoryItem,
    pub cost: Vec<(InventoryItem, u32)>,
}

impl Blueprint {
    pub fn all() -> Vec<Blueprint> {
        vec![
            Blueprint {
                result: InventoryItem::Pump,
                cost: vec![(InventoryItem::Iron, 2), (InventoryItem::Copper, 1)],
            },
            Blueprint {
                result: InventoryItem::Fan,
                cost: vec![(InventoryItem::Iron, 1), (InventoryItem::Copper, 1)],
            },
            Blueprint {
                result: InventoryItem::Actuator,
                cost: vec![(InventoryItem::Iron, 3), (InventoryItem::Copper, 2)],
            },
            Blueprint {
                result: InventoryItem::PressureSwitch,
                cost: vec![(InventoryItem::Copper, 1), (InventoryItem::Circuit, 1)],
            },
            Blueprint {
                result: InventoryItem::ManualSwitch,
                cost: vec![(InventoryItem::Iron, 1)],
            },
        ]
    }
}

/// Player's inventory
#[derive(Resource, Default)]
pub struct Inventory {
    pub items: Vec<(InventoryItem, u32)>,
}

impl Inventory {
    pub fn new_with_starting_materials() -> Self {
        Self {
            items: vec![
                (InventoryItem::Iron, 20),
                (InventoryItem::Copper, 15),
                (InventoryItem::Glass, 10),
                (InventoryItem::Circuit, 5),
            ],
        }
    }

    pub fn count(&self, item: &InventoryItem) -> u32 {
        self.items
            .iter()
            .find(|(i, _)| i == item)
            .map(|(_, count)| *count)
            .unwrap_or(0)
    }

    pub fn add(&mut self, item: InventoryItem, amount: u32) {
        if let Some((_, count)) = self.items.iter_mut().find(|(i, _)| *i == item) {
            *count += amount;
        } else {
            self.items.push((item, amount));
        }
    }

    pub fn remove(&mut self, item: &InventoryItem, amount: u32) -> bool {
        if let Some((_, count)) = self.items.iter_mut().find(|(i, _)| i == item) {
            if *count >= amount {
                *count -= amount;
                return true;
            }
        }
        false
    }

    pub fn can_afford(&self, cost: &[(InventoryItem, u32)]) -> bool {
        cost.iter().all(|(item, amount)| self.count(item) >= *amount)
    }

    pub fn pay(&mut self, cost: &[(InventoryItem, u32)]) -> bool {
        if !self.can_afford(cost) {
            return false;
        }
        for (item, amount) in cost {
            self.remove(item, *amount);
        }
        true
    }
}
