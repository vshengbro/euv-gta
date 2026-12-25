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

/// Computes physically plausible Vice Coast sky, sun/moon radiance, fog, wetness, and L2 SH9 IBL.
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
    let raw_sun_x: f32 = angle.cos() * 0.72;
    let sun_elev: f32 = angle.sin();
    let raw_sun_z: f32 = 0.42;
    let raw_x: f32 = if sun_elev >= -0.05 {
        raw_sun_x
    } else {
        -raw_sun_x
    };
    let raw_y: f32 = if sun_elev >= -0.05 {
        sun_elev.max(0.08)
    } else {
        (-sun_elev).max(0.18)
    };
    let raw_z: f32 = if sun_elev >= -0.05 {
        raw_sun_z
    } else {
        -raw_sun_z
    };
    let inv_len: f32 = 1.0
        / (raw_x * raw_x + raw_y * raw_y + raw_z * raw_z)
            .sqrt()
            .max(1e-5);
    let sun_dir: [f32; 3] = [raw_x * inv_len, raw_y * inv_len, raw_z * inv_len];
    let day_t: f32 = ((sun_elev + 0.12) / 0.52).clamp(0.0, 1.0);
    let golden_t: f32 = (1.0 - (sun_elev.abs() / 0.30).clamp(0.0, 1.0)).powf(1.25);
    let night_zenith: [f32; 3] = [0.018, 0.024, 0.088];
    let night_horizon: [f32; 3] = [0.11, 0.048, 0.21];
    let day_zenith: [f32; 3] = [0.06, 0.31, 0.84];
    let day_horizon: [f32; 3] = [0.54, 0.78, 0.96];
    let sunset_zenith: [f32; 3] = [0.18, 0.09, 0.42];
    let sunset_horizon: [f32; 3] = [1.00, 0.44, 0.20];
    let mut sky_zenith: [f32; 3] = mix3(night_zenith, day_zenith, day_t);
    let mut sky_horizon: [f32; 3] = mix3(night_horizon, day_horizon, day_t);
    sky_zenith = mix3(sky_zenith, sunset_zenith, golden_t * 0.84);
    sky_horizon = mix3(sky_horizon, sunset_horizon, golden_t * 0.94);
    let mut sun_color: [f32; 3] = if sun_elev >= -0.05 {
        let base_sun: [f32; 3] = mix3([1.0, 0.44, 0.18], [1.0, 0.95, 0.86], day_t);
        let boost: f32 = 1.75 + day_t * 1.40;
        [
            base_sun[0] * boost,
            base_sun[1] * boost,
            base_sun[2] * boost,
        ]
    } else {
        [0.38, 0.54, 0.94]
    };
    let (overcast_mix, sun_scale, fog_density): (f32, f32, f32) = match weather {
        WeatherKind::Clear => (0.0, 1.0, CLEAR_FOG_DENSITY),
        WeatherKind::Cloudy => (0.42, 0.72, CLOUDY_FOG_DENSITY),
        WeatherKind::SunsetHaze => (0.18, 0.92, HAZE_FOG_DENSITY),
        WeatherKind::Rain => (0.68, 0.44, RAIN_FOG_DENSITY),
        WeatherKind::Thunderstorm => (0.82, 0.30, STORM_FOG_DENSITY),
        WeatherKind::Fog => (0.74, 0.52, DENSE_FOG_DENSITY),
    };
    if matches!(weather, WeatherKind::SunsetHaze) {
        sky_horizon = mix3(sky_horizon, [1.00, 0.50, 0.26], 0.50);
        sky_zenith = mix3(sky_zenith, [0.30, 0.18, 0.48], 0.32);
    }
    if overcast_mix > 0.01 {
        let overcast: [f32; 3] = mix3([0.04, 0.05, 0.09], [0.36, 0.40, 0.48], day_t);
        sky_zenith = mix3(sky_zenith, overcast, overcast_mix);
        sky_horizon = mix3(sky_horizon, overcast, overcast_mix * 0.92);
        sun_color = [
            sun_color[0] * sun_scale,
            sun_color[1] * sun_scale,
            sun_color[2] * (sun_scale + 0.06).min(1.0),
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
        0.30 + day_t * 0.24 + flash * 0.45
    } else {
        0.24 + day_t * 0.30 + golden_t * 0.04
    };
    let exposure: f32 = if sun_elev < -0.05 {
        1.28
    } else {
        1.04 + golden_t * 0.10
    };
    let ground_bounce: [f32; 3] = [
        sky_horizon[0] * 0.26 + 0.035,
        sky_horizon[1] * 0.20 + 0.030,
        sky_horizon[2] * 0.22 + 0.045,
    ];
    let avg_env: [f32; 3] = [
        (sky_zenith[0] + sky_horizon[0] + ground_bounce[0]) * 0.35,
        (sky_zenith[1] + sky_horizon[1] + ground_bounce[1]) * 0.35,
        (sky_zenith[2] + sky_horizon[2] + ground_bounce[2]) * 0.35,
    ];
    let vert_grad: [f32; 3] = [
        (sky_zenith[0] - ground_bounce[0]) * 0.56,
        (sky_zenith[1] - ground_bounce[1]) * 0.56,
        (sky_zenith[2] - ground_bounce[2]) * 0.56,
    ];
    let sun_lobe: [f32; 3] = [
        sun_color[0] * 0.18,
        sun_color[1] * 0.18,
        sun_color[2] * 0.18,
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
        [
            vert_grad[0] * 0.25,
            vert_grad[1] * 0.25,
            vert_grad[2] * 0.25,
            0.0,
        ],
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
