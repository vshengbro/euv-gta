use super::*;

/// Linearly interpolates two RGB triplets by factor `t`.
///
/// # Arguments
///
/// - `[f32; 3]` - Start RGB triplet.
/// - `[f32; 3]` - End RGB triplet.
/// - `f32` - Blend factor clamped to `[0.0, 1.0]`.
///
/// # Returns
///
/// - `[f32; 3]` - Interpolated RGB color.
fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let k: f32 = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

/// Computes physically plausible Manhattan sky, sun/moon radiance, aerial haze, wetness, and L2 SH9 IBL.
///
/// # Arguments
///
/// - `f32` - Normalized time of day in `[0.0, 1.0]`.
/// - `WeatherKind` - Active meteorological weather preset.
/// - `f32` - Transient lightning flash intensity in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `AtmosphereParams` - Computed atmospheric lighting bundle.
pub(crate) fn compute_atmosphere(
    time_of_day: f32,
    weather: WeatherKind,
    lightning_flash: f32,
) -> AtmosphereParams {
    let tod: f32 = time_of_day.rem_euclid(1.0);
    let shader_tod: f32 = (tod - 0.25).rem_euclid(1.0);
    let angle: f32 = shader_tod * TAU;
    let raw_sun_x: f32 = angle.cos() * 0.96;
    let sun_elev: f32 = ((angle.sin() + 0.18) / 1.18).clamp(-1.0, 1.0);
    let raw_sun_z: f32 = 0.36;
    let raw_x: f32 = if sun_elev >= -0.02 {
        raw_sun_x
    } else {
        -raw_sun_x
    };
    let raw_y: f32 = if sun_elev >= -0.02 {
        sun_elev.max(0.11)
    } else {
        (-sun_elev).max(0.24)
    };
    let raw_z: f32 = if sun_elev >= -0.02 {
        raw_sun_z
    } else {
        -raw_sun_z
    };
    let inv_len: f32 = 1.0
        / (raw_x * raw_x + raw_y * raw_y + raw_z * raw_z)
            .sqrt()
            .max(1e-5);
    let sun_dir: [f32; 3] = [raw_x * inv_len, raw_y * inv_len, raw_z * inv_len];
    let day_t: f32 = ((sun_elev + 0.04) / 0.42).clamp(0.0, 1.0);
    let golden_t: f32 = if sun_elev > 0.01 && sun_elev < 0.42 {
        let dist: f32 = if sun_elev >= 0.15 {
            (sun_elev - 0.15) / 0.27
        } else {
            (0.15 - sun_elev) / 0.14
        };
        (1.0 - dist.clamp(0.0, 1.0)).powf(1.25)
    } else {
        0.0
    };
    let twilight_t: f32 = if sun_elev > -0.32 && sun_elev < 0.04 {
        let dist: f32 = if sun_elev >= -0.14 {
            (sun_elev + 0.14) / 0.18
        } else {
            (-0.14 - sun_elev) / 0.18
        };
        (1.0 - dist.clamp(0.0, 1.0)).powf(1.20)
    } else {
        0.0
    };
    let mut sky_zenith: [f32; 3] = mix3(NIGHT_ZENITH, DAY_SKY_ZENITH, day_t);
    let mut sky_horizon: [f32; 3] = mix3(NIGHT_HORIZON, DAY_SKY_HORIZON, day_t);
    sky_zenith = mix3(sky_zenith, SUNSET_ZENITH, golden_t * 0.92);
    sky_horizon = mix3(sky_horizon, SUNSET_HORIZON, golden_t * 0.94);
    sky_zenith = mix3(sky_zenith, TWILIGHT_ZENITH, twilight_t * 0.90);
    sky_horizon = mix3(sky_horizon, TWILIGHT_HORIZON, twilight_t * 0.88);
    let elev_fade: f32 = ((sun_elev + 0.02) / 0.10).clamp(0.0, 1.0);
    let mut sun_color: [f32; 3] = if sun_elev >= -0.02 {
        let base_sun: [f32; 3] = mix3(
            SUN_GOLDEN,
            SUN_DAY,
            (day_t * 1.15 - golden_t * 0.65).clamp(0.0, 1.0),
        );
        let boost: f32 = 2.45 + day_t * 0.95 + golden_t * 0.35;
        let sun_lit: [f32; 3] = [
            base_sun[0] * boost,
            base_sun[1] * boost,
            base_sun[2] * boost,
        ];
        mix3(MOON_KEY, sun_lit, elev_fade)
    } else {
        MOON_KEY
    };
    let (overcast_mix, sun_scale, fog_density): (f32, f32, f32) = match weather {
        WeatherKind::Clear => (0.0, 1.0, CLEAR_FOG_DENSITY),
        WeatherKind::Cloudy => (0.38, 0.74, CLOUDY_FOG_DENSITY),
        WeatherKind::SunsetHaze => (0.14, 0.92, HAZE_FOG_DENSITY),
        WeatherKind::Rain => (0.65, 0.45, RAIN_FOG_DENSITY),
        WeatherKind::Thunderstorm => (0.80, 0.32, STORM_FOG_DENSITY),
        WeatherKind::Fog => (0.70, 0.54, DENSE_FOG_DENSITY),
    };
    if matches!(weather, WeatherKind::SunsetHaze) {
        sky_horizon = mix3(sky_horizon, GOLDEN_HAZE_HORIZON, 0.42);
        sky_zenith = mix3(sky_zenith, GOLDEN_HAZE_ZENITH, 0.28);
    }
    if overcast_mix > 0.01 {
        let overcast: [f32; 3] = mix3(OVERCAST_NIGHT, OVERCAST_DAY, day_t);
        sky_zenith = mix3(sky_zenith, overcast, overcast_mix);
        sky_horizon = mix3(sky_horizon, overcast, overcast_mix * 0.90);
        sun_color = [
            sun_color[0] * sun_scale,
            sun_color[1] * sun_scale,
            sun_color[2] * (sun_scale + 0.05).min(1.0),
        ];
    }
    let flash: f32 = lightning_flash.clamp(0.0, 1.0);
    if flash > 0.01 {
        sky_zenith = mix3(sky_zenith, [0.85, 0.92, 1.0], flash * 0.85);
        sky_horizon = mix3(sky_horizon, [0.92, 0.96, 1.0], flash * 0.75);
        sun_color = [
            sun_color[0] + flash * 3.2,
            sun_color[1] + flash * 3.5,
            sun_color[2] + flash * 4.2,
        ];
    }
    let ambient_strength: f32 = if weather.is_raining() {
        0.26 + day_t * 0.22 + flash * 0.42
    } else {
        0.22 + day_t * 0.24 + golden_t * 0.04
    };
    let day_exposure: f32 = 1.04 + golden_t * 0.02;
    let exposure: f32 = if sun_elev < -0.05 {
        1.20
    } else {
        1.20 + (day_exposure - 1.20) * elev_fade
    };
    let sky_fill_base: f32 = 0.55 + 0.45 * day_t;
    let sky_fill: [f32; 3] = [
        SHADOW_AMBIENT_COOL[0] * sky_fill_base + sky_zenith[0] * 0.36 + sky_horizon[0] * 0.18,
        SHADOW_AMBIENT_COOL[1] * sky_fill_base + sky_zenith[1] * 0.36 + sky_horizon[1] * 0.18,
        SHADOW_AMBIENT_COOL[2] * sky_fill_base + sky_zenith[2] * 0.36 + sky_horizon[2] * 0.18,
    ];
    let ground_bounce: [f32; 3] = [
        PAVEMENT_BOUNCE_DAY[0] * day_t * 0.75 + SHADOW_AMBIENT_COOL[0] * 0.30,
        PAVEMENT_BOUNCE_DAY[1] * day_t * 0.75 + SHADOW_AMBIENT_COOL[1] * 0.30,
        PAVEMENT_BOUNCE_DAY[2] * day_t * 0.75 + SHADOW_AMBIENT_COOL[2] * 0.30,
    ];
    let avg_env: [f32; 3] = [
        (sky_fill[0] + ground_bounce[0]) * 0.5 * SH9_INV_Y00,
        (sky_fill[1] + ground_bounce[1]) * 0.5 * SH9_INV_Y00,
        (sky_fill[2] + ground_bounce[2]) * 0.5 * SH9_INV_Y00,
    ];
    let vert_grad: [f32; 3] = [
        (sky_fill[0] - ground_bounce[0]) * 0.5 * SH9_INV_Y10,
        (sky_fill[1] - ground_bounce[1]) * 0.5 * SH9_INV_Y10,
        (sky_fill[2] - ground_bounce[2]) * 0.5 * SH9_INV_Y10,
    ];
    let sun_lobe: [f32; 3] = [
        sun_color[0] * 0.045,
        sun_color[1] * 0.045,
        sun_color[2] * 0.045,
    ];
    let ibl_sh: [[f32; 4]; 9] = [
        [avg_env[0], avg_env[1], avg_env[2], 0.0],
        [vert_grad[0], vert_grad[1], vert_grad[2], 0.0],
        [
            sun_lobe[0] * sun_dir[2],
            sun_lobe[1] * sun_dir[2],
            sun_lobe[2] * sun_dir[2],
            0.0,
        ],
        [
            sun_lobe[0] * sun_dir[0],
            sun_lobe[1] * sun_dir[0],
            sun_lobe[2] * sun_dir[0],
            0.0,
        ],
        [0.0; 4],
        [0.0; 4],
        [0.0; 4],
        [0.0; 4],
        [0.0; 4],
    ];
    AtmosphereParams {
        sun_dir,
        sun_color,
        sky_horizon,
        sky_zenith,
        ambient_strength,
        exposure,
        fog_density,
        wetness: weather.target_wetness(),
        lightning_flash: flash,
        shader_tod,
        ibl_sh,
    }
}
