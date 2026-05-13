//! Orbit-aware attitude determination plugin for ORTS.
//!
//! Receives sensor readings each tick (sun-direction body, magnetometer body,
//! spacecraft state with ECI position and epoch), builds the corresponding
//! inertial reference vectors (sun via a Meeus low-precision ephemeris,
//! magnetic field via the host's IGRF service), and solves Wahba's problem
//! with Davenport's q-method (4x4 K matrix, eigendecomposition).
//! The estimated quaternion is compared against the tick's truth attitude
//! and the angular error is emitted via the host log.
//!
//! Conventions
//! - Quaternion order: `[qx, qy, qz, qw]` (vector first, scalar last).
//! - Passive Hamilton: `b_body = A(q) r_inertial` where `A` has
//!   `+2 q_w [q_v]_×` and `K` carries `-z` in its off-diagonal blocks.
//! - Weights default to `1/sigma^2`; sigmas are taken from plugin config.

use nalgebra::{Matrix3, Matrix4, SymmetricEigen, Vector3, Vector4};
use serde::Deserialize;

// Re-export of the WIT-generated bindings from the SDK. The exact module path
// follows the SDK's public surface (see plugin-sdk/examples/bdot-finite-diff).
use orts_plugin_sdk::bindings;
use bindings::orts::plugin::host_env;
use bindings::orts::plugin::tick_io;
use bindings::orts::plugin::types::{
    Command, Epoch, MtqCommand, PluginMetadata, Quat as WitQuat, RwCommand,
    SunSensorOutput, ThrusterCommand, TickInput, Vec3,
};

const DEG2RAD: f64 = std::f64::consts::PI / 180.0;
const RAD2DEG: f64 = 180.0 / std::f64::consts::PI;
const J2000_JD: f64 = 2_451_545.0;

// ---------- Config ----------

#[derive(Debug, Deserialize)]
struct Config {
    /// Sample period the host should clock the plugin at, in seconds.
    #[serde(default = "default_sample_period")]
    sample_period: f64,
    /// 1-sigma sun-sensor noise [deg]. Used as 1/sigma^2 weight.
    #[serde(default = "default_sigma_sun")]
    sigma_sun_deg: f64,
    /// 1-sigma magnetometer noise [deg-equivalent]. Used as 1/sigma^2 weight.
    #[serde(default = "default_sigma_mag")]
    sigma_mag_deg: f64,
    /// When true, emit one NDJSON line per tick (prefixed with `REPLAY ` in
    /// the host log) so the browser tool can replay the run. Filter and
    /// strip the prefix with shell tools (see README).
    #[serde(default)]
    record: bool,
}

fn default_sample_period() -> f64 { 1.0 }
fn default_sigma_sun() -> f64 { 0.1 }
fn default_sigma_mag() -> f64 { 1.0 }

impl Default for Config {
    fn default() -> Self {
        Self {
            sample_period: default_sample_period(),
            sigma_sun_deg: default_sigma_sun(),
            sigma_mag_deg: default_sigma_mag(),
            record: false,
        }
    }
}

fn parse_config(s: &str) -> Result<Config, String> {
    if s.trim().is_empty() {
        return Ok(Config::default());
    }
    serde_json::from_str(s).map_err(|e| format!("invalid plugin config JSON: {e}"))
}

// ---------- Plugin entry points ----------

struct Component;

impl bindings::Guest for Component {
    fn metadata(config: String) -> Result<PluginMetadata, String> {
        let cfg = parse_config(&config)?;
        Ok(PluginMetadata { sample_period_s: cfg.sample_period })
    }

    fn current_mode() -> Option<String> { None }

    fn run(config: String) -> Result<(), String> {
        let cfg = parse_config(&config)?;
        host_env::log(
            host_env::LogLevel::Info,
            &format!(
                "triad-quest orts-plugin starting: dt={}s sigma_sun={}deg sigma_mag={}deg",
                cfg.sample_period, cfg.sigma_sun_deg, cfg.sigma_mag_deg,
            ),
        );

        let w_sun = 1.0 / (cfg.sigma_sun_deg * cfg.sigma_sun_deg);
        let w_mag = 1.0 / (cfg.sigma_mag_deg * cfg.sigma_mag_deg);

        loop {
            // wait-tick returns None when the host shuts the plugin down.
            let Some(tick) = tick_io::wait_tick() else { break };

            let pos_eci_km = vec3_to_na(&tick.state.orbit.position);
            let epoch = tick.state.epoch.clone();

            // Body-frame measurements.
            let Some(b_sun) = sun_body(&tick) else {
                host_env::log(host_env::LogLevel::Debug, "no sun reading; skipping");
                tick_io::send_command(&noop_command());
                continue;
            };
            let Some(b_mag) = mag_body(&tick) else {
                host_env::log(host_env::LogLevel::Debug, "no magnetometer; skipping");
                tick_io::send_command(&noop_command());
                continue;
            };

            // ECI references.
            let r_sun_eci = sun_direction_eci(&epoch);
            let b_field_eci_t = host_env::magnetic_field_eci(
                Vec3 { x: pos_eci_km.x, y: pos_eci_km.y, z: pos_eci_km.z },
                epoch.clone(),
            );
            let r_mag_eci = unit(&vec3_to_na(&b_field_eci_t));

            // Wahba: q-method with 1/sigma^2 weights.
            let rs = [r_sun_eci, r_mag_eci];
            let bs = [unit(&b_sun), unit(&b_mag)];
            let ws = [w_sun, w_mag];
            let q_est = q_method(&rs, &bs, &ws);

            // Compare against truth.
            let q_truth = quat_from_wit(&tick.state.attitude.body_to_inertial);
            let err_deg = ang_error_deg(&q_est, &q_truth);

            host_env::log(
                host_env::LogLevel::Info,
                &format!(
                    "t={:.3}s  err={:.4}°  q_est=[{:.4},{:.4},{:.4},{:.4}]",
                    epoch_seconds_since_j2000(&epoch),
                    err_deg,
                    q_est.x, q_est.y, q_est.z, q_est.w,
                ),
            );

            if cfg.record {
                emit_replay_line(&epoch, &r_sun_eci, &r_mag_eci, &b_sun, &b_mag, &q_truth);
            }

            // We are an estimator, not a controller — issue an empty command.
            tick_io::send_command(&noop_command());
        }
        Ok(())
    }
}

bindings::export!(Component with_types_in bindings);

// ---------- Sensor extraction ----------

fn sun_body(tick: &TickInput) -> Option<Vector3<f64>> {
    let s = tick.sensors.sun_sensors.first()?;
    Some(match &s.output {
        SunSensorOutput::Fine(f) => Vector3::new(f.direction.x, f.direction.y, f.direction.z),
        SunSensorOutput::Coarse(c) => Vector3::new(c.x, c.y, c.z),
    })
}

fn mag_body(tick: &TickInput) -> Option<Vector3<f64>> {
    let m = tick.sensors.magnetometers.first()?;
    Some(Vector3::new(m.field.x, m.field.y, m.field.z))
}

fn quat_from_wit(a: &WitQuat) -> Vector4<f64> {
    Vector4::new(a.x, a.y, a.z, a.w)
}

fn vec3_to_na(v: &Vec3) -> Vector3<f64> { Vector3::new(v.x, v.y, v.z) }

fn noop_command() -> Command {
    Command {
        rw: RwCommand::Torques(vec![]),
        mtq: MtqCommand::Moments(vec![]),
        thrusters: ThrusterCommand::Throttles(vec![]),
    }
}

fn epoch_seconds_since_j2000(e: &Epoch) -> f64 {
    let jd = e.julian_day as f64 + e.day_fraction;
    (jd - J2000_JD) * 86400.0
}

/// Emit a single NDJSON line, prefixed with `REPLAY `, that the browser tool
/// at `tools/triad-quest/index.html` can ingest in its replay mode.
/// Schema (v1):
///   { "v":1, "t": seconds-since-J2000, "jd": julian-day-float,
///     "r_sun_eci":[x,y,z] (unit), "r_mag_eci":[x,y,z] (unit),
///     "b_sun_body":[x,y,z] (unit), "b_mag_body":[x,y,z] (unit),
///     "q_truth":[x,y,z,w] }
fn emit_replay_line(
    epoch: &Epoch,
    r_sun_eci: &Vector3<f64>,
    r_mag_eci: &Vector3<f64>,
    b_sun_body: &Vector3<f64>,
    b_mag_body: &Vector3<f64>,
    q_truth: &Vector4<f64>,
) {
    let jd = epoch.julian_day as f64 + epoch.day_fraction;
    let t = (jd - J2000_JD) * 86400.0;
    let line = format!(
        "REPLAY {{\"v\":1,\"t\":{:.6},\"jd\":{:.9},\
        \"r_sun_eci\":[{:.6},{:.6},{:.6}],\
        \"r_mag_eci\":[{:.6},{:.6},{:.6}],\
        \"b_sun_body\":[{:.6},{:.6},{:.6}],\
        \"b_mag_body\":[{:.6},{:.6},{:.6}],\
        \"q_truth\":[{:.6},{:.6},{:.6},{:.6}]}}",
        t, jd,
        r_sun_eci.x, r_sun_eci.y, r_sun_eci.z,
        r_mag_eci.x, r_mag_eci.y, r_mag_eci.z,
        b_sun_body.x, b_sun_body.y, b_sun_body.z,
        b_mag_body.x, b_mag_body.y, b_mag_body.z,
        q_truth.x, q_truth.y, q_truth.z, q_truth.w,
    );
    host_env::log(host_env::LogLevel::Info, &line);
}

// ---------- Wahba / q-method ----------

fn q_method(rs: &[Vector3<f64>], bs: &[Vector3<f64>], ws: &[f64]) -> Vector4<f64> {
    let mut bmat = Matrix3::<f64>::zeros();
    for n in 0..rs.len() {
        bmat += ws[n] * (bs[n] * rs[n].transpose());
    }
    let s = bmat + bmat.transpose();
    let sigma = bmat.trace();
    // Shuster z. Passive Hamilton K below uses -z so the resulting eigen-
    // vector matches the convention of the browser tool's matToQuat/Q.rot.
    let z = Vector3::new(
        bmat[(1, 2)] - bmat[(2, 1)],
        bmat[(2, 0)] - bmat[(0, 2)],
        bmat[(0, 1)] - bmat[(1, 0)],
    );

    let mut k = Matrix4::<f64>::zeros();
    let s_minus_sigma = s - sigma * Matrix3::<f64>::identity();
    for i in 0..3 {
        for j in 0..3 {
            k[(i, j)] = s_minus_sigma[(i, j)];
        }
        k[(i, 3)] = -z[i];
        k[(3, i)] = -z[i];
    }
    k[(3, 3)] = sigma;

    let eig = SymmetricEigen::new(k);
    let mut i_max = 0usize;
    let mut v_max = eig.eigenvalues[0];
    for i in 1..4 {
        if eig.eigenvalues[i] > v_max {
            v_max = eig.eigenvalues[i];
            i_max = i;
        }
    }
    let mut q = eig.eigenvectors.column(i_max).into_owned();
    let n = q.norm();
    if n > 0.0 { q /= n; }
    if q[3] < 0.0 { q = -q; }
    q
}

fn ang_error_deg(q_est: &Vector4<f64>, q_truth: &Vector4<f64>) -> f64 {
    let qe = quat_mul(q_est, &quat_conj(q_truth));
    let qw = qe[3].abs().min(1.0);
    2.0 * qw.acos() * RAD2DEG
}

fn quat_mul(a: &Vector4<f64>, b: &Vector4<f64>) -> Vector4<f64> {
    Vector4::new(
        a[3]*b[0] + a[0]*b[3] + a[1]*b[2] - a[2]*b[1],
        a[3]*b[1] - a[0]*b[2] + a[1]*b[3] + a[2]*b[0],
        a[3]*b[2] + a[0]*b[1] - a[1]*b[0] + a[2]*b[3],
        a[3]*b[3] - a[0]*b[0] - a[1]*b[1] - a[2]*b[2],
    )
}

fn quat_conj(q: &Vector4<f64>) -> Vector4<f64> {
    Vector4::new(-q[0], -q[1], -q[2], q[3])
}

fn unit(v: &Vector3<f64>) -> Vector3<f64> {
    let n = v.norm();
    if n < 1e-12 { Vector3::new(1.0, 0.0, 0.0) } else { v / n }
}

// ---------- Sun direction in ECI (Meeus low-precision) ----------
//
// Reproduces Meeus, "Astronomical Algorithms" Ch.25 to within ~0.01°.
// Plenty for Wahba demonstration; swap in a JPL DE ephemeris if the mission
// requires sub-arcsecond accuracy.

fn sun_direction_eci(e: &Epoch) -> Vector3<f64> {
    let jd = e.julian_day as f64 + e.day_fraction;
    let t = (jd - J2000_JD) / 36525.0;  // Julian centuries since J2000

    let l0 = (280.46646 + t * (36000.76983 + t * 0.0003032)).rem_euclid(360.0);
    let m  = (357.52911 + t * (35999.05029 - t * 0.0001537)).rem_euclid(360.0) * DEG2RAD;
    let c =  (1.914602 - t * (0.004817 + t * 0.000014)) * m.sin()
           + (0.019993 - 0.000101 * t) * (2.0 * m).sin()
           + 0.000289 * (3.0 * m).sin();
    let true_long = (l0 + c) * DEG2RAD;
    let eps = (23.0 + (26.0 + 21.448 / 60.0) / 60.0
              - (46.8150 * t + 0.00059 * t * t - 0.001813 * t * t * t) / 3600.0) * DEG2RAD;

    let cl = true_long.cos();
    let sl = true_long.sin();
    Vector3::new(cl, sl * eps.cos(), sl * eps.sin())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sun_at_vernal_equinox_points_toward_aries() {
        // 2000-03-20 07:35 UTC ≈ JD 2451623.816 (vernal equinox 2000).
        let e = Epoch { julian_day: 2_451_623, day_fraction: 0.816 };
        let s = sun_direction_eci(&e);
        // Sun should be ≈ +X (ECI), within 0.5°.
        let dot_x = s.x;
        assert!(dot_x > (0.5f64).to_radians().cos().min(0.99999),
                "sun dot +X = {dot_x}");
    }

    #[test]
    fn q_method_recovers_known_rotation() {
        // Rotate r1=+X, r2=+Y by 30° about Z. Recover q from (b, r).
        let theta = 30.0_f64.to_radians();
        let (s, c) = (theta.sin(), theta.cos());
        let rs = [Vector3::new(1.0, 0.0, 0.0), Vector3::new(0.0, 1.0, 0.0)];
        let bs = [Vector3::new(c, s, 0.0), Vector3::new(-s, c, 0.0)];
        let q = q_method(&rs, &bs, &[1.0, 1.0]);
        // Expected q (passive Hamilton, 30° about +Z): [0, 0, sin(15°), cos(15°)].
        let expected = Vector4::new(0.0, 0.0, (15.0_f64.to_radians()).sin(), (15.0_f64.to_radians()).cos());
        let err = ang_error_deg(&q, &expected);
        assert!(err < 1e-6, "q-method recovery error = {err} deg");
    }
}
