// Wire and pipe network systems
// Phase 4 implementation

use crate::world::{BlockType, VoxelWorld};
use bevy::prelude::*;
use std::collections::{HashSet, VecDeque};

/// A network of connected wires
#[derive(Debug)]
pub struct WireNetwork {
    pub id: u32,
    pub nodes: Vec<IVec3>,
    pub total_power_supply: f32,  // Watts
    pub total_power_demand: f32,  // Watts
}

impl WireNetwork {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            nodes: Vec::new(),
            total_power_supply: 0.0,
            total_power_demand: 0.0,
        }
    }

    /// Check if the network has enough power
    pub fn has_power(&self) -> bool {
        self.total_power_supply >= self.total_power_demand
    }

    /// Get power satisfaction ratio (0.0 - 1.0)
    pub fn power_ratio(&self) -> f32 {
        if self.total_power_demand <= 0.0 {
            1.0
        } else {
            (self.total_power_supply / self.total_power_demand).min(1.0)
        }
    }
}

/// A network of connected pipes
#[derive(Debug)]
pub struct PipeNetwork {
    pub id: u32,
    pub nodes: Vec<IVec3>,
    pub fluid_type: Option<FluidType>,
    pub total_volume: f32,
    pub flow_rate: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidType {
    Water,
    Oxygen,
    Fuel,
    Coolant,
}

impl PipeNetwork {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            nodes: Vec::new(),
            fluid_type: None,
            total_volume: 0.0,
            flow_rate: 0.0,
        }
    }
}

/// Resource tracking all networks
#[derive(Resource, Default)]
pub struct NetworkManager {
    pub wire_networks: Vec<WireNetwork>,
    pub pipe_networks: Vec<PipeNetwork>,
    next_wire_id: u32,
    next_pipe_id: u32,
}

impl NetworkManager {
    /// Rebuild all networks from voxel world
    pub fn rebuild(&mut self, world: &VoxelWorld, search_bounds: (IVec3, IVec3)) {
        self.wire_networks.clear();
        self.pipe_networks.clear();

        let mut visited_wires: HashSet<IVec3> = HashSet::new();
        let mut visited_pipes: HashSet<IVec3> = HashSet::new();

        let (min, max) = search_bounds;

        // Scan for wire and pipe voxels
        for x in min.x..=max.x {
            for y in min.y..=max.y {
                for z in min.z..=max.z {
                    let pos = IVec3::new(x, y, z);

                    if let Some(voxel) = world.get_voxel(pos) {
                        match voxel.block_type {
                            BlockType::Wire if !visited_wires.contains(&pos) => {
                                let network = self.flood_fill_network(
                                    world,
                                    pos,
                                    BlockType::Wire,
                                    &mut visited_wires,
                                );
                                let mut wire_net = WireNetwork::new(self.next_wire_id);
                                self.next_wire_id += 1;
                                wire_net.nodes = network;
                                self.wire_networks.push(wire_net);
                            }
                            BlockType::Pipe if !visited_pipes.contains(&pos) => {
                                let network = self.flood_fill_network(
                                    world,
                                    pos,
                                    BlockType::Pipe,
                                    &mut visited_pipes,
                                );
                                let mut pipe_net = PipeNetwork::new(self.next_pipe_id);
                                self.next_pipe_id += 1;
                                pipe_net.nodes = network;
                                self.pipe_networks.push(pipe_net);
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    /// Flood fill to find connected voxels of the same type
    fn flood_fill_network(
        &self,
        world: &VoxelWorld,
        start: IVec3,
        block_type: BlockType,
        visited: &mut HashSet<IVec3>,
    ) -> Vec<IVec3> {
        let mut network = Vec::new();
        let mut queue = VecDeque::new();
        queue.push_back(start);

        while let Some(pos) = queue.pop_front() {
            if visited.contains(&pos) {
                continue;
            }

            if let Some(voxel) = world.get_voxel(pos) {
                if voxel.block_type == block_type {
                    visited.insert(pos);
                    network.push(pos);

                    // Check neighbors
                    for dir in DIRECTIONS {
                        let neighbor = pos + dir;
                        if !visited.contains(&neighbor) {
                            queue.push_back(neighbor);
                        }
                    }
                }
            }
        }

        network
    }

    /// Find which wire network a position belongs to
    pub fn get_wire_network_at(&self, pos: IVec3) -> Option<&WireNetwork> {
        self.wire_networks.iter().find(|n| n.nodes.contains(&pos))
    }

    /// Find which pipe network a position belongs to
    pub fn get_pipe_network_at(&self, pos: IVec3) -> Option<&PipeNetwork> {
        self.pipe_networks.iter().find(|n| n.nodes.contains(&pos))
    }
}

const DIRECTIONS: [IVec3; 6] = [
    IVec3::X,
    IVec3::NEG_X,
    IVec3::Y,
    IVec3::NEG_Y,
    IVec3::Z,
    IVec3::NEG_Z,
];

/// System to rebuild networks when voxels change
pub fn rebuild_networks_system(
    _network_manager: ResMut<NetworkManager>,
    _world: Res<VoxelWorld>,
    // changed: Query<&Voxel, Changed<Voxel>>,  // Would need voxel entities
) {
    // For now, rebuild on demand
    // In production, would track dirty regions and rebuild incrementally
}
