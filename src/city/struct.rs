use super::*;

/// Axis-aligned static terrain/road/plaza box baked into the resident GPU city mesh.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct StaticCityBox {
    #[get(type(copy))]
    pub(crate) material: MaterialId,
    #[get(type(copy))]
    pub(crate) min: [f32; 3],
    #[get(type(copy))]
    pub(crate) max: [f32; 3],
    #[get(type(copy))]
    pub(crate) uv_scale: f32,
}

/// GPU-instanced sculpted architectural skyscraper or landmark building.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct BuildingInstance {
    #[get(type(copy))]
    pub(crate) mesh: MeshAssetId,
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) scale: [f32; 3],
    #[get(type(copy))]
    pub(crate) yaw: f32,
    #[get(type(copy))]
    pub(crate) color: [f32; 4],
}

/// Placed instanced 3D prop (street tree, street lamp, traffic signal, or jump ramp) in world space.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct PropInstance {
    #[get(type(copy))]
    pub(crate) mesh: MeshAssetId,
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) yaw: f32,
    #[get(type(copy))]
    pub(crate) scale: f32,
}

/// Dynamic knockable or explosive street prop (hydrant, cone, bollard, fuel barrel, bench).
#[derive(Clone, Copy, CustomDebug, Getter, Setter)]
pub struct StreetProp {
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) vel: [f32; 3],
    #[get(type(copy))]
    pub(crate) rot_y: f32,
    #[get(type(copy))]
    pub(crate) tilt: f32,
    #[get(type(copy))]
    pub(crate) scale: [f32; 3],
    #[get(type(copy))]
    pub(crate) color: [f32; 4],
    #[get(type(copy))]
    pub(crate) knocked: bool,
    #[get(type(copy))]
    pub(crate) kind: StreetPropKind,
    #[get(type(copy))]
    pub(crate) exploded: bool,
}

/// Collectible floating open-world supply pickup with timed respawn.
#[derive(Clone, Copy, CustomDebug, Data, New)]
pub struct WorldPickup {
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) kind: PickupKind,
    #[get(type(copy))]
    pub(crate) respawn_timer: f32,
    #[get(type(copy))]
    pub(crate) active: bool,
}

/// Placed intersection traffic signal node carrying world orientation and green-axis phase.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct TrafficSignalNode {
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) yaw: f32,
    #[get(type(copy))]
    pub(crate) axis_x_green_phase: bool,
}

/// Iconic named Manhattan landmark for exploration, HUD navigation, and fast-travel.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct Landmark {
    #[get(type(copy))]
    pub(crate) name: &'static str,
    #[get(type(copy))]
    pub(crate) district: District,
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
}

/// Spatial chunk partition cell (`192m x 192m`) indexing static buildings, props, and point lights.
#[derive(Clone, CustomDebug, Getter)]
pub struct CityChunk {
    #[get(type(copy))]
    pub(crate) bounds_min: [f32; 3],
    #[get(type(copy))]
    pub(crate) bounds_max: [f32; 3],
    pub(crate) building_indices: Vec<usize>,
    pub(crate) prop_indices: Vec<usize>,
    pub(crate) light_indices: Vec<usize>,
}

/// Solid axis-aligned building collider used for player, vehicle, and ballistic collision.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct BuildingCollider {
    #[get(type(copy))]
    pub(crate) min: [f32; 3],
    #[get(type(copy))]
    pub(crate) max: [f32; 3],
}

/// Directed traffic lane along the city avenue grid.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct RoadLane {
    #[get(type(copy))]
    pub(crate) axis_x: bool,
    #[get(type(copy))]
    pub(crate) coord: f32,
    #[get(type(copy))]
    pub(crate) dir: f32,
    #[get(type(copy))]
    pub(crate) min_span: f32,
    #[get(type(copy))]
    pub(crate) max_span: f32,
}

/// Interactive open-world service point (Auto Repair Garage, Tactical Armory, Helipad, Safehouse).
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct ServiceZone {
    #[get(type(copy))]
    pub(crate) kind: ServiceKind,
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) radius: f32,
    #[get(type(copy))]
    pub(crate) label: &'static str,
}

/// Placed stunt jump ramp with launch heading and name.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct StuntRampZone {
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) yaw: f32,
    #[get(type(copy))]
    pub(crate) name: &'static str,
}

/// Static city point light emitter (warm streetlamp, storefront uplight, or lighthouse beacon) culled per frame into GPU lights.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct StreetLightNode {
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) color: [f32; 3],
    #[get(type(copy))]
    pub(crate) intensity: f32,
    #[get(type(copy))]
    pub(crate) radius: f32,
    #[get(type(copy))]
    pub(crate) night_only: bool,
}

/// Complete procedural 3072m x 3072m Manhattan open-world metropolis dataset with spatial collision and render chunk grids.
#[derive(Clone, CustomDebug, Getter)]
pub struct CityWorld {
    pub(crate) static_boxes: Vec<StaticCityBox>,
    pub(crate) buildings: Vec<BuildingInstance>,
    pub(crate) props: Vec<PropInstance>,
    pub(crate) initial_street_props: Vec<StreetProp>,
    pub(crate) initial_pickups: Vec<WorldPickup>,
    pub(crate) traffic_signals: Vec<TrafficSignalNode>,
    pub(crate) chunks: Vec<CityChunk>,
    pub(crate) colliders: Vec<BuildingCollider>,
    pub(crate) collider_grid: Vec<Vec<usize>>,
    pub(crate) road_lanes: Vec<RoadLane>,
    pub(crate) services: Vec<ServiceZone>,
    pub(crate) stunt_ramps: Vec<StuntRampZone>,
    pub(crate) street_lights: Vec<StreetLightNode>,
    pub(crate) road_coords: Vec<f32>,
}
