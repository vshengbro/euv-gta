use super::*;

/// Display name for the Lamborghini Revuelto V12 supercar.
pub const VEHICLE_NAME_LAMBO: &str = "Infernus Revuelto V12";

/// Display name for the Ford Mustang S650 muscle coupe.
pub const VEHICLE_NAME_MUSTANG: &str = "Dominator S650 GT";

/// Display name for the NYPD interceptor cruiser.
pub const VEHICLE_NAME_POLICE: &str = "NYPD Interceptor";

/// Display name for the urban traffic sedan.
pub const VEHICLE_NAME_SEDAN: &str = "Medallion City Cab";

/// Display name for the sport coupe.
pub const VEHICLE_NAME_COUPE: &str = "Midtown Sport Coupe";

/// Display name for the luxury SUV.
pub const VEHICLE_NAME_SUV: &str = "Cavalcade Executive SUV";

/// Display name for the flyable attack helicopter.
pub const VEHICLE_NAME_HELI: &str = "Manhattan Air Chopper";

/// Display name for the Hudson River speedboat.
pub const VEHICLE_NAME_BOAT: &str = "Hudson River Speedboat";

/// Display name for the Manhattan 2-wheel commuter sport motorcycle.
pub const VEHICLE_NAME_BIKE: &str = "Manhattan Urban Moto";

/// Display name for the armored 6-wheel heavy hauler truck.
pub const VEHICLE_NAME_TRUCK: &str = "Commercial Freight Hauler";

/// Ordered catalog of all ten Manhattan vehicle archetypes.
pub const ALL_VEHICLE_KINDS: [VehicleKind; 10] = [
    VehicleKind::Lambo,
    VehicleKind::Mustang,
    VehicleKind::Police,
    VehicleKind::Sedan,
    VehicleKind::Coupe,
    VehicleKind::Suv,
    VehicleKind::Helicopter,
    VehicleKind::Speedboat,
    VehicleKind::Bike,
    VehicleKind::Truck,
];

/// Maximum distance in meters from which the player can enter or hijack a vehicle.
pub const VEHICLE_ENTER_RADIUS: f32 = 4.8;

/// Maximum nitrous tank capacity (seconds of full boost).
pub const MAX_NITRO: f32 = 100.0;

pub(crate) const GRAVITY_ACCEL: f32 = 24.0;
pub(crate) const MIN_STUNT_AIR_TIME: f32 = 1.15;
pub(crate) const MIN_STUNT_DISTANCE: f32 = 16.0;
pub(crate) const TRAFFIC_FOLLOW_DIST: f32 = 11.0;
pub(crate) const ROADBLOCK_AHEAD_DIST: f32 = 68.0;
pub(crate) const MAX_ROADBLOCK_POLICE: usize = 10;
pub(crate) const WHEEL_HUBS_LAMBO: [[f32; 3]; 4] = [
    [0.87, 0.35, 1.39],
    [-0.87, 0.35, 1.39],
    [0.88, 0.35, -1.39],
    [-0.88, 0.35, -1.39],
];
pub(crate) const WHEEL_HUBS_MUSTANG: [[f32; 3]; 4] = [
    [0.82, 0.355, 1.36],
    [-0.82, 0.355, 1.36],
    [0.835, 0.355, -1.36],
    [-0.835, 0.355, -1.36],
];
pub(crate) const WHEEL_HUBS_COUPE: [[f32; 3]; 4] = [
    [0.815, 0.345, 1.32],
    [-0.815, 0.345, 1.32],
    [0.815, 0.345, -1.32],
    [-0.815, 0.345, -1.32],
];
pub(crate) const WHEEL_HUBS_SUV: [[f32; 3]; 4] = [
    [0.84, 0.39, 1.43],
    [-0.84, 0.39, 1.43],
    [0.84, 0.39, -1.43],
    [-0.84, 0.39, -1.43],
];
pub(crate) const WHEEL_HUBS_DEFAULT: [[f32; 3]; 4] = [
    [0.80, 0.34, 1.38],
    [-0.80, 0.34, 1.38],
    [0.80, 0.34, -1.38],
    [-0.80, 0.34, -1.38],
];
pub(crate) const WHEEL_HUBS_BIKE: [[f32; 3]; 2] = [[0.0, 0.34, 0.80], [0.0, 0.34, -0.78]];
pub(crate) const WHEEL_HUBS_TRUCK: [[f32; 3]; 6] = [
    [1.12, 0.50, 2.05],
    [-1.12, 0.50, 2.05],
    [1.12, 0.50, -0.95],
    [-1.12, 0.50, -0.95],
    [1.12, 0.50, -2.25],
    [-1.12, 0.50, -2.25],
];
pub(crate) const WHEEL_HUBS_TRUCK_EXTRA: [[f32; 3]; 2] =
    [[1.12, 0.50, -2.25], [-1.12, 0.50, -2.25]];
