// Taiwan rainfall frequency / IDF tool.
// Horner formula I = a / (t + b)^c  (I: mm/hr, t: minutes)
// Built-in example stations are transcribed from public documents that cite
// the Water Resources Agency (WRA) Horner parameter analyses; see README for
// sources. They are examples only -- always verify against the latest
// parameters announced / adopted by the competent authority for your site.

// Global allocator: mimalloc (feature `mimalloc`, on by default;
// build with --no-default-features to fall back to the system allocator).
#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Json},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::net::SocketAddr;

const INDEX: &str = include_str!("index.html");
const RETURN_PERIODS: [u32; 6] = [2, 5, 10, 25, 50, 100];

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct HornerParams {
    return_period: u32,
    a: f64,
    b: f64,
    c: f64,
}

#[derive(Serialize)]
struct Station {
    id: &'static str,
    name_zh: &'static str,
    name_en: &'static str,
    source_zh: &'static str,
    source_en: &'static str,
    params: Vec<HornerParams>,
}

fn p(return_period: u32, a: f64, b: f64, c: f64) -> HornerParams {
    HornerParams { return_period, a, b, c }
}

fn stations() -> Vec<Station> {
    vec![
        Station {
            id: "taoyuan",
            name_zh: "桃園測站（範例）",
            name_en: "Taoyuan station (example)",
            source_zh: "桃園市政府水務局「出流管制系統操作手冊」表 2-4，引水利署民國 107 年「台灣地區雨量測站降雨強度—延時 Horner 公式分析」對數皮爾遜三型採用值。",
            source_en: "Taoyuan City Water Resources Bureau, Runoff-control system operation manual, Table 2-4, citing the WRA 2018 Horner parameter analysis (log-Pearson type III values).",
            params: vec![
                p(2, 761.761, 9.662, 0.652),
                p(5, 819.693, 10.508, 0.605),
                p(10, 750.704, 9.623, 0.554),
                p(25, 616.940, 7.259, 0.478),
                p(50, 514.604, 4.803, 0.417),
                p(100, 422.237, 1.907, 0.354),
            ],
        },
        Station {
            id: "bade",
            name_zh: "八德測站（範例）",
            name_en: "Bade station (example)",
            source_zh: "桃園市政府水務局「出流管制系統操作手冊」表 2-5，引水利署民國 107 年「台灣地區雨量測站降雨強度—延時 Horner 公式分析」對數皮爾遜三型採用值。",
            source_en: "Taoyuan City Water Resources Bureau, Runoff-control system operation manual, Table 2-5, citing the WRA 2018 Horner parameter analysis (log-Pearson type III values).",
            params: vec![
                p(2, 540.823, 7.240, 0.594),
                p(5, 644.842, 8.405, 0.567),
                p(10, 728.356, 10.516, 0.550),
                p(25, 829.546, 14.249, 0.525),
                p(50, 884.702, 17.566, 0.502),
                p(100, 904.655, 20.957, 0.472),
            ],
        },
        Station {
            id: "puxin",
            name_zh: "埔心雨量站（範例）",
            name_en: "Puxin rain gauge (example)",
            source_zh: "「逕流分擔推動程序與做法」表 2（桃園航空城出流管制先期報告採用），引經濟部水利署民國 106 年 12 月「台灣地區雨量測站降雨強度-延時 Horner 公式參數分析」。",
            source_en: "Runoff-sharing implementation paper, Table 2 (adopted in the Taoyuan Aerotropolis runoff-control preliminary reports), citing the WRA December 2017 Horner parameter analysis.",
            params: vec![
                p(2, 1565.136, 23.715, 0.752),
                p(5, 1504.712, 21.876, 0.685),
                p(10, 1272.369, 17.262, 0.628),
                p(25, 943.320, 9.256, 0.549),
                p(50, 739.372, 3.391, 0.490),
                p(100, 622.442, 0.000, 0.442),
            ],
        },
    ]
}

/// Horner intensity (mm/hr) for duration `t_min` minutes, before climate factor.
fn horner(a: f64, b: f64, c: f64, t_min: f64) -> f64 {
    a / (t_min + b).powf(c)
}

fn validate_params(a: f64, b: f64, c: f64) -> Result<(), String> {
    if !a.is_finite() || a <= 0.0 {
        return Err("a must be a positive number".into());
    }
    if !b.is_finite() || b < 0.0 {
        return Err("b must be a non-negative number".into());
    }
    if !c.is_finite() || c <= 0.0 || c >= 2.0 {
        return Err("c must be between 0 and 2 (exclusive)".into());
    }
    Ok(())
}

fn validate_climate(f: f64) -> Result<(), String> {
    if !f.is_finite() || f <= 0.0 || f > 3.0 {
        return Err("climate_factor must be in (0, 3]".into());
    }
    Ok(())
}

fn err(msg: String) -> axum::response::Response {
    (StatusCode::BAD_REQUEST, Json(json!({ "error": msg }))).into_response()
}

// ---------- IDF ----------
#[derive(Deserialize)]
struct IdfReq {
    params: Vec<HornerParams>,
    #[serde(default)]
    durations_min: Option<Vec<f64>>,
    #[serde(default = "one")]
    climate_factor: f64,
}
fn one() -> f64 {
    1.0
}

#[derive(Serialize)]
struct IdfCell {
    return_period: u32,
    intensity_mm_hr: f64,
    depth_mm: f64,
}
#[derive(Serialize)]
struct IdfRow {
    duration_min: f64,
    cells: Vec<IdfCell>,
}

fn compute_idf(req: &IdfReq) -> Result<Vec<IdfRow>, String> {
    validate_climate(req.climate_factor)?;
    if req.params.is_empty() || req.params.len() > 12 {
        return Err("params must contain 1..=12 entries".into());
    }
    for prm in &req.params {
        validate_params(prm.a, prm.b, prm.c)?;
        if prm.return_period == 0 || prm.return_period > 1000 {
            return Err("return_period must be in 1..=1000".into());
        }
    }
    let durations = req.durations_min.clone().unwrap_or_else(|| {
        vec![5.0, 10.0, 15.0, 20.0, 30.0, 45.0, 60.0, 90.0, 120.0, 180.0, 240.0, 360.0, 720.0, 1440.0]
    });
    if durations.is_empty() || durations.len() > 64 {
        return Err("durations_min must contain 1..=64 entries".into());
    }
    let mut rows = Vec::new();
    for &t in &durations {
        if !t.is_finite() || t <= 0.0 || t > 10080.0 {
            return Err("each duration must be in (0, 10080] minutes".into());
        }
        let cells = req
            .params
            .iter()
            .map(|prm| {
                let i = horner(prm.a, prm.b, prm.c, t) * req.climate_factor;
                IdfCell { return_period: prm.return_period, intensity_mm_hr: i, depth_mm: i * t / 60.0 }
            })
            .collect();
        rows.push(IdfRow { duration_min: t, cells });
    }
    Ok(rows)
}

async fn api_idf(Json(req): Json<IdfReq>) -> impl IntoResponse {
    match compute_idf(&req) {
        Ok(rows) => Json(json!({
            "formula": "I = a / (t + b)^c * climate_factor",
            "units": {"intensity": "mm/hr", "duration": "min", "depth": "mm"},
            "climate_factor": req.climate_factor,
            "rows": rows,
        }))
        .into_response(),
        Err(m) => err(m),
    }
}

// ---------- Hyetograph (alternating block) ----------
#[derive(Deserialize)]
struct HyetoReq {
    a: f64,
    b: f64,
    c: f64,
    duration_min: f64,
    interval_min: f64,
    #[serde(default = "one")]
    climate_factor: f64,
}

#[derive(Serialize, Clone)]
struct HyetoBlock {
    index: usize,
    start_min: f64,
    end_min: f64,
    depth_mm: f64,
    intensity_mm_hr: f64,
    cumulative_mm: f64,
}

fn compute_hyetograph(req: &HyetoReq) -> Result<(Vec<HyetoBlock>, f64), String> {
    validate_params(req.a, req.b, req.c)?;
    validate_climate(req.climate_factor)?;
    if !req.duration_min.is_finite() || req.duration_min <= 0.0 || req.duration_min > 10080.0 {
        return Err("duration_min must be in (0, 10080]".into());
    }
    if !req.interval_min.is_finite() || req.interval_min <= 0.0 {
        return Err("interval_min must be positive".into());
    }
    let n_f = req.duration_min / req.interval_min;
    let n = n_f.round() as usize;
    if n == 0 || n > 1440 || (n_f - n as f64).abs() > 1e-9 {
        return Err("duration_min must be an integer multiple of interval_min (max 1440 blocks)".into());
    }
    // Incremental depths for durations dt, 2dt, ..., n*dt (descending by construction
    // for typical Horner parameters; sort descending to be safe).
    let mut increments: Vec<f64> = Vec::with_capacity(n);
    let mut prev_depth = 0.0;
    for k in 1..=n {
        let t = k as f64 * req.interval_min;
        let depth = horner(req.a, req.b, req.c, t) * req.climate_factor * t / 60.0;
        increments.push(depth - prev_depth);
        prev_depth = depth;
    }
    let total = prev_depth;
    if increments.iter().any(|v| *v < -1e-9) {
        return Err("parameters produce decreasing cumulative depth; check a, b, c".into());
    }
    increments.sort_by(|x, y| y.partial_cmp(x).unwrap());
    // Alternating block: largest at centre, then right, left, right, left...
    // (Taiwan runoff-control practice: peak centred, "right first, then left").
    let mut placed: Vec<Option<f64>> = vec![None; n];
    let centre = n / 2;
    placed[centre] = Some(increments[0]);
    let (mut right, mut left) = (centre as i64 + 1, centre as i64 - 1);
    let mut to_right = true;
    for &v in &increments[1..] {
        // Skip exhausted sides.
        if to_right && right >= n as i64 {
            to_right = false;
        }
        if !to_right && left < 0 {
            to_right = true;
        }
        if to_right {
            placed[right as usize] = Some(v);
            right += 1;
        } else {
            placed[left as usize] = Some(v);
            left -= 1;
        }
        to_right = !to_right;
    }
    let mut cum = 0.0;
    let blocks = placed
        .into_iter()
        .enumerate()
        .map(|(i, d)| {
            let depth = d.unwrap_or(0.0);
            cum += depth;
            HyetoBlock {
                index: i + 1,
                start_min: i as f64 * req.interval_min,
                end_min: (i + 1) as f64 * req.interval_min,
                depth_mm: depth,
                intensity_mm_hr: depth / (req.interval_min / 60.0),
                cumulative_mm: cum,
            }
        })
        .collect();
    Ok((blocks, total))
}

async fn api_hyetograph(Json(req): Json<HyetoReq>) -> impl IntoResponse {
    match compute_hyetograph(&req) {
        Ok((blocks, total)) => Json(json!({
            "method": "alternating block (peak centred, right-then-left)",
            "units": {"depth": "mm", "intensity": "mm/hr", "time": "min"},
            "duration_min": req.duration_min,
            "interval_min": req.interval_min,
            "climate_factor": req.climate_factor,
            "total_depth_mm": total,
            "blocks": blocks,
        }))
        .into_response(),
        Err(m) => err(m),
    }
}

// ---------- Rational method ----------
#[derive(Deserialize)]
struct RationalReq {
    runoff_coeff: f64,
    area_ha: f64,
    /// Direct intensity (mm/hr). If omitted, computed from a/b/c at tc_min.
    #[serde(default)]
    intensity_mm_hr: Option<f64>,
    #[serde(default)]
    a: Option<f64>,
    #[serde(default)]
    b: Option<f64>,
    #[serde(default)]
    c: Option<f64>,
    #[serde(default)]
    tc_min: Option<f64>,
    #[serde(default = "one")]
    climate_factor: f64,
}

/// Q (m3/s) = C * I (mm/hr) * A (ha) / 360.
/// Derivation: 1 mm/hr over 1 ha = 10 m3/hr = 1/360 m3/s (approx. 0.00278).
fn rational_q(c: f64, i_mm_hr: f64, area_ha: f64) -> f64 {
    c * i_mm_hr * area_ha / 360.0
}

fn compute_rational(req: &RationalReq) -> Result<(f64, f64), String> {
    validate_climate(req.climate_factor)?;
    if !req.runoff_coeff.is_finite() || req.runoff_coeff <= 0.0 || req.runoff_coeff > 1.0 {
        return Err("runoff_coeff must be in (0, 1]".into());
    }
    if !req.area_ha.is_finite() || req.area_ha <= 0.0 {
        return Err("area_ha must be positive".into());
    }
    let intensity = match req.intensity_mm_hr {
        Some(i) => {
            if !i.is_finite() || i <= 0.0 {
                return Err("intensity_mm_hr must be positive".into());
            }
            i * req.climate_factor
        }
        None => {
            let (a, b, c, tc) = match (req.a, req.b, req.c, req.tc_min) {
                (Some(a), Some(b), Some(c), Some(tc)) => (a, b, c, tc),
                _ => return Err("provide intensity_mm_hr, or a+b+c+tc_min".into()),
            };
            validate_params(a, b, c)?;
            if !tc.is_finite() || tc <= 0.0 || tc > 10080.0 {
                return Err("tc_min must be in (0, 10080]".into());
            }
            horner(a, b, c, tc) * req.climate_factor
        }
    };
    Ok((intensity, rational_q(req.runoff_coeff, intensity, req.area_ha)))
}

async fn api_rational(Json(req): Json<RationalReq>) -> impl IntoResponse {
    match compute_rational(&req) {
        Ok((intensity, q)) => Json(json!({
            "formula": "Q = C * I * A / 360",
            "units": {"Q": "m3/s", "I": "mm/hr", "A": "ha"},
            "runoff_coeff": req.runoff_coeff,
            "area_ha": req.area_ha,
            "intensity_mm_hr": intensity,
            "climate_factor": req.climate_factor,
            "peak_flow_m3_s": q,
        }))
        .into_response(),
        Err(m) => err(m),
    }
}

async fn api_stations() -> impl IntoResponse {
    Json(json!({
        "return_periods": RETURN_PERIODS,
        "note": "Example stations transcribed from public documents citing WRA Horner analyses. Verify against the latest parameters adopted by the competent authority before design use.",
        "stations": stations(),
    }))
}

async fn health() -> impl IntoResponse {
    Json(json!({"status": "ok", "service": "taiwan-idf", "version": env!("CARGO_PKG_VERSION")}))
}

// systemd socket activation + idle auto-exit (no extra dependencies).
static LAST_ACTIVITY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn idle_now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

async fn track_activity(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    LAST_ACTIVITY.store(idle_now_secs(), std::sync::atomic::Ordering::Relaxed);
    next.run(req).await
}

fn spawn_idle_exit() {
    LAST_ACTIVITY.store(idle_now_secs(), std::sync::atomic::Ordering::Relaxed);
    let timeout: u64 = std::env::var("IDLE_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(600);
    if timeout == 0 {
        return;
    }
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(timeout.min(5).max(1)));
        let last = LAST_ACTIVITY.load(std::sync::atomic::Ordering::Relaxed);
        if idle_now_secs().saturating_sub(last) >= timeout {
            println!("idle timeout ({timeout}s) reached, exiting");
            std::process::exit(0);
        }
    });
}

async fn make_listener(addr: &str) -> std::io::Result<tokio::net::TcpListener> {
    let listen_fds: i32 = std::env::var("LISTEN_FDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    #[cfg(unix)]
    return if listen_fds >= 1 {
        use std::os::unix::io::FromRawFd;
        // systemd passes the listening socket as fd 3.
        let std_listener = unsafe { std::net::TcpListener::from_raw_fd(3) };
        std_listener.set_nonblocking(true)?;
        tokio::net::TcpListener::from_std(std_listener)
    } else {
        tokio::net::TcpListener::bind(&addr).await
    };
    #[cfg(not(unix))]
    {
        let _ = listen_fds;
        tokio::net::TcpListener::bind(&addr).await
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(|| async { Html(INDEX) }))
        .route("/api/health", get(health))
        .route("/api/stations", get(api_stations))
        .route("/api/idf", post(api_idf))
        .route("/api/hyetograph", post(api_hyetograph))
        .route("/api/rational", post(api_rational));
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| format!("127.0.0.1:{}", std::env::var("PORT").ok().and_then(|v| v.parse::<u16>().ok()).unwrap_or(8902)));
    println!("taiwan-idf listening on http://{addr}");
    let listener = match make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    spawn_idle_exit();
    let app = app.layer(axum::middleware::from_fn(track_activity));
    if let Err(e) = axum::serve(listener, app).await { eprintln!("error: server failed: {e}"); std::process::exit(1); }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(got: f64, want: f64, tol: f64) {
        assert!((got - want).abs() <= tol, "got {got}, want {want} (tol {tol})");
    }

    #[test]
    fn horner_hand_calc_taoyuan_10yr() {
        // Hand calc: I = 750.704 / (60 + 9.623)^0.554
        //          = 750.704 / 69.623^0.554 = 750.704 / 10.491... = 71.55 mm/hr
        approx(horner(750.704, 9.623, 0.554, 60.0), 71.546, 0.01);
        // 10 min: 750.704 / 19.623^0.554 = 144.30 mm/hr
        approx(horner(750.704, 9.623, 0.554, 10.0), 144.303, 0.01);
        // 24 h depth: I(1440) * 24 = 319.41 mm
        approx(horner(750.704, 9.623, 0.554, 1440.0) * 24.0, 319.407, 0.05);
    }

    #[test]
    fn horner_b_zero_puxin_100yr() {
        // I = 622.442 / 60^0.442 = 101.90 mm/hr
        approx(horner(622.442, 0.0, 0.442, 60.0), 101.896, 0.01);
    }

    #[test]
    fn idf_table_and_climate_factor() {
        let req = IdfReq {
            params: vec![p(10, 750.704, 9.623, 0.554)],
            durations_min: Some(vec![60.0]),
            climate_factor: 1.14,
        };
        let rows = compute_idf(&req).unwrap();
        approx(rows[0].cells[0].intensity_mm_hr, 71.546 * 1.14, 0.02);
        approx(rows[0].cells[0].depth_mm, 71.546 * 1.14, 0.02); // 60 min -> depth = I
    }

    #[test]
    fn hyetograph_mass_balance_and_peak() {
        let req = HyetoReq {
            a: 750.704,
            b: 9.623,
            c: 0.554,
            duration_min: 120.0,
            interval_min: 10.0,
            climate_factor: 1.0,
        };
        let (blocks, total) = compute_hyetograph(&req).unwrap();
        assert_eq!(blocks.len(), 12);
        // Total = I(120) * 2 hr = 101.41 mm (hand calc).
        approx(total, 101.408, 0.05);
        approx(blocks.iter().map(|b| b.depth_mm).sum(), total, 1e-9);
        approx(blocks.last().unwrap().cumulative_mm, total, 1e-9);
        // Peak block = first 10-min depth = I(10)/6 = 144.303/6 = 24.05 mm,
        // placed at centre index 6 (0-based) of 12.
        approx(blocks[6].depth_mm, 24.051, 0.01);
        assert!(blocks.iter().all(|b| b.depth_mm <= blocks[6].depth_mm + 1e-12));
        // Right-then-left: block right of peak >= block left of peak.
        assert!(blocks[7].depth_mm >= blocks[5].depth_mm);
    }

    #[test]
    fn rational_hand_calc() {
        // Q = C*I*A/360 = 0.8*100*10/360 = 2.2222 m3/s
        approx(rational_q(0.8, 100.0, 10.0), 2.22222, 1e-4);
        let req = RationalReq {
            runoff_coeff: 0.8,
            area_ha: 10.0,
            intensity_mm_hr: None,
            a: Some(750.704),
            b: Some(9.623),
            c: Some(0.554),
            tc_min: Some(60.0),
            climate_factor: 1.0,
        };
        let (i, q) = compute_rational(&req).unwrap();
        approx(i, 71.546, 0.01);
        approx(q, 0.8 * 71.546 * 10.0 / 360.0, 0.001);
    }

    #[test]
    fn validation_rejects_bad_input() {
        assert!(validate_params(-1.0, 0.0, 0.5).is_err());
        assert!(validate_params(100.0, -1.0, 0.5).is_err());
        assert!(validate_params(100.0, 0.0, 0.0).is_err());
        assert!(validate_climate(0.0).is_err());
        let bad = HyetoReq { a: 750.704, b: 9.623, c: 0.554, duration_min: 100.0, interval_min: 30.0, climate_factor: 1.0 };
        assert!(compute_hyetograph(&bad).is_err());
        let bad_q = RationalReq {
            runoff_coeff: 1.5,
            area_ha: 10.0,
            intensity_mm_hr: Some(100.0),
            a: None,
            b: None,
            c: None,
            tc_min: None,
            climate_factor: 1.0,
        };
        assert!(compute_rational(&bad_q).is_err());
    }

    #[test]
    fn builtin_stations_complete() {
        for s in stations() {
            assert_eq!(s.params.len(), 6);
            for (prm, rp) in s.params.iter().zip(RETURN_PERIODS) {
                assert_eq!(prm.return_period, rp);
                validate_params(prm.a, prm.b, prm.c).unwrap();
                // Intensity must decrease with duration.
                assert!(horner(prm.a, prm.b, prm.c, 10.0) > horner(prm.a, prm.b, prm.c, 1440.0));
            }
        }
    }
}
