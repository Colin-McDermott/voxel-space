// Fabricator UI - Blueprint-based crafting

use crate::player::inventory::{Blueprint, Inventory, InventoryItem};
use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

/// Resource indicating fabricator UI is open
#[derive(Resource)]
pub struct FabricatorOpen;

/// System to render fabricator crafting UI
pub fn fabricator_ui_system(
    mut commands: Commands,
    mut contexts: EguiContexts,
    fabricator_open: Option<Res<FabricatorOpen>>,
    mut inventory: ResMut<Inventory>,
    keyboard: Res<ButtonInput<KeyCode>>,
) {
    // Only show if fabricator is open
    if fabricator_open.is_none() {
        return;
    }

    // Close on Escape or E
    if keyboard.just_pressed(KeyCode::Escape) || keyboard.just_pressed(KeyCode::KeyE) {
        commands.remove_resource::<FabricatorOpen>();
        return;
    }

    let blueprints = Blueprint::all();

    egui::Window::new("Item Fabricator")
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .resizable(false)
        .collapsible(false)
        .min_width(400.0)
        .show(contexts.ctx_mut(), |ui| {
            ui.heading("Craft Items");
            ui.separator();

            // Show inventory materials
            ui.horizontal(|ui| {
                ui.label("Materials:");
                ui.label(format!("Iron: {}", inventory.count(&InventoryItem::Iron)));
                ui.label(format!("Copper: {}", inventory.count(&InventoryItem::Copper)));
                ui.label(format!("Glass: {}", inventory.count(&InventoryItem::Glass)));
                ui.label(format!("Circuit: {}", inventory.count(&InventoryItem::Circuit)));
            });
            ui.separator();

            // Blueprint list
            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                for blueprint in &blueprints {
                    ui.horizontal(|ui| {
                        let can_afford = inventory.can_afford(&blueprint.cost);

                        // Item name and description
                        ui.vertical(|ui| {
                            ui.strong(blueprint.result.name());
                            ui.label(blueprint.result.description());

                            // Cost
                            ui.horizontal(|ui| {
                                ui.label("Cost:");
                                for (item, amount) in &blueprint.cost {
                                    let have = inventory.count(item);
                                    let color = if have >= *amount {
                                        egui::Color32::GREEN
                                    } else {
                                        egui::Color32::RED
                                    };
                                    ui.colored_label(color, format!("{} x{}", item.name(), amount));
                                }
                            });
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add_enabled(can_afford, egui::Button::new("Craft")).clicked() {
                                if inventory.pay(&blueprint.cost) {
                                    inventory.add(blueprint.result.clone(), 1);
                                }
                            }
                        });
                    });
                    ui.separator();
                }
            });

            ui.separator();

            // Crafted items in inventory
            ui.collapsing("Crafted Items", |ui| {
                let crafted = [
                    InventoryItem::Pump,
                    InventoryItem::Fan,
                    InventoryItem::Actuator,
                    InventoryItem::PressureSwitch,
                    InventoryItem::ManualSwitch,
                ];
                for item in crafted {
                    let count = inventory.count(&item);
                    if count > 0 {
                        ui.label(format!("{}: {}", item.name(), count));
                    }
                }
            });

            ui.separator();
            ui.label("Press [E] or [Escape] to close");
        });
}
