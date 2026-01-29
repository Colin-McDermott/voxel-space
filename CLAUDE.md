# Voxel Space - Game Design Document

## Core Concept
Space survival/building game combining Minecraft voxels + ONI simulation + NMS exploration.

**Build loop**: Item Builder → Craft machines → Place in Ship Builder → Gas/power simulation

## Voxel Sizes
- **Ship building**: 0.25 units per voxel
- **Item crafting**: 0.0625 units per voxel (4x finer)
- **Gas simulation**: 1.0 unit cells (4x4x4 ship voxels)

---

## Ship Builder (Press B)
Build ship structures with blocks.

| Key | Action |
|-----|--------|
| WASD | Move cursor XZ |
| Q/E | Move cursor Y |
| Space | Place block |
| Tab | Cycle material |
| R | Rotate |
| Backspace | Delete |
| B/Escape | Exit |

---

## Item Builder (Press I) - Create-Style Kinetics
Build machines from components. Like Minecraft's Create mod.

| Key | Action |
|-----|--------|
| WASD | Move cursor XZ |
| Q/E | Move cursor Y |
| Space | Place component |
| Tab | Cycle component |
| Shift+Tab | Cycle backward |
| R | Rotate |
| X | Cycle axis (X/Y/Z) |
| V | Toggle visualization |
| Ctrl+C | Clear all |
| Backspace | Delete |
| I/Escape | Exit |

### Stress Units (SU)
Power sources provide SU capacity. Machines consume SU.
- **Hand Crank**: 32 SU @ 16 RPM (manual)
- **Motor**: 256 SU @ 32 RPM (electric)
- **Turbine**: 128 SU @ 16 RPM (fluid-powered)

If consumption > capacity = overstressed (won't work).

### Components

**Kinetic Transfer**
- **Shaft** - Transfers rotation along its axis
- **Cogwheel** - Meshes with adjacent cogs (reverses direction)
- **Large Cog** - 2x speed change when meshing with small cogs
- **Gearbox** - Changes rotation axis by 90°
- **Bearing** - Free rotation point, accepts external power

**Power Sources**
- **Hand Crank** - 32 SU, manual operation
- **Motor** - 256 SU, needs wire port for power
- **Turbine** - 128 SU, needs pipe port for fluid

**Machine Heads** (consume SU)
- **Pump Head** - Moves fluid (16 SU)
- **Fan Blade** - Moves gas (8 SU)
- **Piston** - Linear motion (32 SU)

**Structure**
- **Casing** - Structural housing
- **Pipe Port** - Connects to ship pipes
- **Wire Port** - Connects to ship power

**Control**
- **Pressure Sensor** - Detects gas pressure
- **Contact Switch** - Physical trigger
- **Lever** - Manual toggle
- **Signal Wire** - Carries control signals

### Craftable Items
Valid builds become inventory items:
- **Pump** - Pump head + power + pipe port
- **Fan** - Fan blade + power + pipe port
- **Actuator** - Piston + power
- **Rotary Machine** - Bearing (accepts external rotation)
- **Pressure Switch** - Pressure sensor
- **Manual Switch** - Lever or contact switch

### Example: Simple Pump
```
Motor (256 SU) → Shaft → Pump Head (16 SU)
                   ↓
              Pipe Port
              Wire Port
```

### Example: External Power Pump
```
Bearing (external input) → Shaft → Pump Head
                             ↓
                        Pipe Port
```
Connect bearing to a shared power network in the ship.

---

## Ship Validation Rules
1. All voxels must be connected (no floating pieces)
2. Interior must be sealed for pressure
3. Track total mass for physics
4. Pipe/wire networks must be complete

---

## Key Systems
- **Gas diffusion** - Pressure equalization, vacuum exposure
- **Liquid flow** - Gravity-relative
- **Wire networks** - Power distribution
- **Pipe networks** - Fluid transport
- **Orbital mechanics** - N-body gravity
- **Local gravity** - Toward massive bodies

---

## Project Structure
```
src/
├── main.rs, lib.rs
├── world/           # Chunk storage, voxel types
├── builder/
│   ├── mod.rs       # Build mode systems
│   ├── kinetics.rs  # SU/rotation network analysis
│   ├── components.rs # Component definitions
│   ├── crafting.rs  # Item validation/crafting
│   ├── item_builder.rs # Item builder mode
│   ├── ship_builder.rs # Ship builder mode
│   └── ui.rs        # Builder UI
├── simulation/      # Gas, liquid, temperature
├── physics/         # Orbital, collision, gravity
├── rendering/       # Meshing, materials
├── player/          # Controller, inventory
├── station/         # Space station prefab
└── machines/        # Placed machine behavior
```

---

## Architecture
- **Language**: Rust
- **Engine**: Bevy ECS
- **UI**: bevy_egui
