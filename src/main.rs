use dioxus::document::{Link, Meta, Stylesheet, Title};
use dioxus::prelude::*;
use serde::Deserialize;

const API: &str = "https://api.open-meteo.com/v1/forecast?latitude=36.47&longitude=2.83&timezone=Africa%2FAlgiers&forecast_days=8&wind_speed_unit=kmh&current=temperature_2m,weather_code,relative_humidity_2m,wind_speed_10m,apparent_temperature,wind_direction_10m,wind_gusts_10m,pressure_msl,dew_point_2m,is_day&hourly=is_day,temperature_2m,weather_code,precipitation_probability&daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,sunrise,sunset,uv_index_max";

const CSS: Asset = asset!("/assets/main.css");
const GEIST_LATIN: Asset = asset!("/assets/fonts/geist-latin.woff2");
const GEIST_LATIN_EXT: Asset = asset!("/assets/fonts/geist-latin-ext.woff2");
const ICON_ICO: Asset = asset!("/assets/icon-dark.ico");
const ICON_192: Asset = asset!("/assets/icon-dark-192.png");

const CLOUD: &str = "M7 18h10a4 4 0 0 0 .5-8A6 6 0 0 0 6 10.5 3.8 3.8 0 0 0 7 18z";

// ---------- data ----------

#[allow(dead_code)]
#[derive(Deserialize, Clone, PartialEq, Debug)]
struct Current {
    time: String,
    temperature_2m: f64,
    weather_code: i32,
    relative_humidity_2m: f64,
    wind_speed_10m: f64,
    apparent_temperature: f64,
    wind_direction_10m: f64,
    wind_gusts_10m: f64,
    pressure_msl: f64,
    dew_point_2m: f64,
    is_day: i32,
}

#[allow(dead_code)]
#[derive(Deserialize, Clone, PartialEq, Debug)]
struct Hourly {
    time: Vec<String>,
    is_day: Vec<i32>,
    temperature_2m: Vec<f64>,
    weather_code: Vec<i32>,
    precipitation_probability: Vec<Option<f64>>,
}

#[allow(dead_code)]
#[derive(Deserialize, Clone, PartialEq, Debug)]
struct Daily {
    time: Vec<String>,
    weather_code: Vec<i32>,
    temperature_2m_max: Vec<f64>,
    temperature_2m_min: Vec<f64>,
    precipitation_probability_max: Vec<Option<f64>>,
    sunrise: Vec<String>,
    sunset: Vec<String>,
    uv_index_max: Vec<Option<f64>>,
}

#[derive(Deserialize, Clone, PartialEq, Debug)]
struct ApiResp {
    current: Current,
    hourly: Hourly,
    daily: Daily,
}

#[derive(Clone, PartialEq)]
struct Day {
    name: String,
    kind: &'static str,
    high: i64,
    low: i64,
    rain: f64,
}

#[derive(Clone, PartialEq)]
struct Live {
    h: Hourly,
    d: Daily,
    now: String,
}

#[derive(Clone, PartialEq)]
struct SunInfo {
    pct: f64,
    sunrise: String,
    sunset: String,
}

#[derive(Clone, PartialEq)]
struct HourItem {
    label: String,
    kind: &'static str,
    temp: String,
}

#[derive(Clone, PartialEq)]
struct BarRow {
    title: String,
    top: String,
    height: String,
    bottom: String,
}

#[derive(Clone, PartialEq)]
struct DayRow {
    name: String,
    kind: &'static str,
    rain: String,
    range: String,
    pressed: bool,
}

#[derive(Clone, PartialEq)]
struct CurveText {
    x: f64,
    y: f64,
    label: String,
}

#[derive(Clone, PartialEq)]
struct DetailRow {
    label: String,
    value: String,
}

struct SnapDay {
    name: &'static str,
    kind: &'static str,
    high: i64,
    low: i64,
    rain: i64,
    gust: i64,
}

// Snapshot taken 14 Dec 2026, used when live data can't be reached.
// [day, condition, high, low, rain %, gust km/h]
const SNAP: [SnapDay; 8] = [
    SnapDay { name: "Mon", kind: "Clear", high: 15, low: 8, rain: 0, gust: 19 },
    SnapDay { name: "Tue", kind: "Cloudy", high: 17, low: 7, rain: 10, gust: 16 },
    SnapDay { name: "Wed", kind: "Cloudy", high: 17, low: 10, rain: 10, gust: 19 },
    SnapDay { name: "Thu", kind: "Cloudy", high: 16, low: 10, rain: 15, gust: 35 },
    SnapDay { name: "Fri", kind: "Rain", high: 16, low: 11, rain: 65, gust: 43 },
    SnapDay { name: "Sat", kind: "Clear", high: 17, low: 12, rain: 0, gust: 53 },
    SnapDay { name: "Sun", kind: "Rain", high: 11, low: 8, rain: 65, gust: 69 },
    SnapDay { name: "Mon", kind: "Rain", high: 10, low: 8, rain: 55, gust: 58 },
];

// ---------- logic ported from the old JS ----------

fn r(x: f64) -> i64 {
    x.round() as i64
}

/// Print a number like JavaScript does: 15, not 15.0.
fn num(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        format!("{}", v)
    }
}

fn kind(w: i32) -> &'static str {
    if w < 2 {
        "Clear"
    } else if w < 4 {
        "Cloudy"
    } else if w < 50 {
        "Fog"
    } else if w > 94 {
        "Storm"
    } else if (w > 70 && w < 78) || w == 85 || w == 86 {
        "Snow"
    } else {
        "Rain"
    }
}

fn sky(h: &Hourly, i: usize) -> &'static str {
    let k = kind(h.weather_code.get(i).copied().unwrap_or(0));
    if k == "Clear" && h.is_day.get(i).copied().unwrap_or(1) == 0 {
        "Night"
    } else {
        k
    }
}

fn weekday_short(date: &str) -> &'static str {
    let y: i32 = date.get(0..4).and_then(|s| s.parse().ok()).unwrap_or(1970);
    let m: i32 = date.get(5..7).and_then(|s| s.parse().ok()).unwrap_or(1);
    let d: i32 = date.get(8..10).and_then(|s| s.parse().ok()).unwrap_or(1);
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let yy = if m < 3 { y - 1 } else { y };
    let idx = (m - 1).clamp(0, 11) as usize;
    let w = (yy + yy / 4 - yy / 100 + yy / 400 + T[idx] + d).rem_euclid(7);
    ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][w as usize]
}

fn snapshot_days() -> Vec<Day> {
    SNAP.iter()
        .map(|x| Day {
            name: x.name.to_string(),
            kind: x.kind,
            high: x.high,
            low: x.low,
            rain: x.rain as f64,
        })
        .collect()
}

/// Curve points for the temperature SVG (same math as the old `curve`).
fn curve_points(t: &[f64]) -> Vec<(f64, f64)> {
    if t.len() < 2 {
        return Vec::new();
    }
    let lo = t.iter().cloned().fold(f64::INFINITY, f64::min);
    let hi = t.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let span = if hi - lo == 0.0 { 1.0 } else { hi - lo };
    t.iter()
        .enumerate()
        .map(|(i, v)| {
            let x = 12.0 + i as f64 * 576.0 / (t.len() as f64 - 1.0);
            let y = 84.0 - (v - lo) / span * 60.0;
            (x, y)
        })
        .collect()
}

fn mins_of_day(x: &str) -> f64 {
    let hh: f64 = x.get(11..13).and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let mm: f64 = x.get(14..16).and_then(|v| v.parse().ok()).unwrap_or(0.0);
    hh * 60.0 + mm
}

#[derive(Clone, Copy)]
struct Store {
    temp: Signal<String>,
    cond: Signal<String>,
    details: Signal<Vec<DetailRow>>,
    sun: Signal<Option<SunInfo>>,
    days: Signal<Vec<Day>>,
    live: Signal<Option<Live>>,
    status: Signal<String>,
}

/// Port of the old `offline()`: saved forecast when live data fails.
fn apply_offline(mut s: Store) {
    let t = &SNAP[0];
    s.temp.set("10°".to_string());
    s.cond.set(format!("{}  {}° / {}°", t.kind, t.low, t.high));
    s.details.set(vec![
        DetailRow {
            label: "Precipitation".to_string(),
            value: format!("{}%", t.rain),
        },
        DetailRow {
            label: "Max wind gust".to_string(),
            value: format!("{} km/h", t.gust),
        },
    ]);
    s.sun.set(None);
    s.live.set(None);
    s.days.set(snapshot_days());
    s.status
        .set("Offline. Saved forecast from 14 December 2026".to_string());
}

/// One shared HTTP client (the TLS setup is slow, so build it only once)
/// with timeouts, so a bad connection cannot leave "Updating…" stuck.
#[cfg(not(target_arch = "wasm32"))]
fn http() -> &'static reqwest::Client {
    static CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(6))
            .timeout(std::time::Duration::from_secs(12))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new())
    })
}

async fn fetch_forecast() -> Option<ApiResp> {
    #[cfg(not(target_arch = "wasm32"))]
    let res = http().get(API).send().await;
    #[cfg(target_arch = "wasm32")]
    let res = reqwest::get(API).await;
    match res {
        Ok(r) if r.status().is_success() => r.json::<ApiResp>().await.ok(),
        _ => None,
    }
}

/// Port of the old `load()`: fetch Open-Meteo and fill the page.
async fn load(mut s: Store) {
    s.status.set("Updating…".to_string());

    let Some(api) = fetch_forecast().await else {
        apply_offline(s);
        return;
    };

    let c = &api.current;
    let h = &api.hourly;
    let d = &api.daily;

    let days: Vec<Day> = d
        .time
        .iter()
        .enumerate()
        .map(|(i, t)| Day {
            name: weekday_short(t).to_string(),
            kind: kind(d.weather_code.get(i).copied().unwrap_or(0)),
            high: r(d.temperature_2m_max.get(i).copied().unwrap_or(0.0)),
            low: r(d.temperature_2m_min.get(i).copied().unwrap_or(0.0)),
            rain: d
                .precipitation_probability_max
                .get(i)
                .copied()
                .flatten()
                .unwrap_or(0.0),
        })
        .collect();

    // Daylight bar
    let up = d.sunrise.first().cloned().unwrap_or_default();
    let down = d.sunset.first().cloned().unwrap_or_default();
    let denom = mins_of_day(&down) - mins_of_day(&up);
    let pct = if denom == 0.0 {
        0.0
    } else {
        ((mins_of_day(&c.time) - mins_of_day(&up)) / denom * 100.0).clamp(0.0, 100.0)
    };
    s.sun.set(Some(SunInfo {
        pct,
        sunrise: up.get(11..).unwrap_or("").to_string(),
        sunset: down.get(11..).unwrap_or("").to_string(),
    }));

    let day0_rain = days.first().map(|x| x.rain).unwrap_or(0.0);
    let day0_low = days.first().map(|x| x.low).unwrap_or(0);
    let day0_high = days.first().map(|x| x.high).unwrap_or(0);

    s.temp.set(format!("{}°", r(c.temperature_2m)));
    s.cond.set(format!(
        "{}  {}° / {}°",
        kind(c.weather_code),
        day0_low,
        day0_high
    ));

    const DIRS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let wind_dir = DIRS[((c.wind_direction_10m / 45.0).round() as i64).rem_euclid(8) as usize];

    s.details.set(vec![
        DetailRow {
            label: "Feels like".to_string(),
            value: format!("{}°", r(c.apparent_temperature)),
        },
        DetailRow {
            label: "Precipitation".to_string(),
            value: format!("{}%", num(day0_rain)),
        },
        DetailRow {
            label: "Humidity".to_string(),
            value: format!("{}%", num(c.relative_humidity_2m)),
        },
        DetailRow {
            label: "Wind".to_string(),
            value: format!("{} km/h {}", r(c.wind_speed_10m), wind_dir),
        },
        DetailRow {
            label: "Wind gusts".to_string(),
            value: format!("{} km/h", r(c.wind_gusts_10m)),
        },
        DetailRow {
            label: "Pressure".to_string(),
            value: format!("{} hPa", r(c.pressure_msl)),
        },
        DetailRow {
            label: "Dew point".to_string(),
            value: format!("{}°", r(c.dew_point_2m)),
        },
        DetailRow {
            label: "UV index, today’s peak".to_string(),
            value: format!(
                "{}",
                r(d.uv_index_max.first().copied().flatten().unwrap_or(0.0))
            ),
        },
    ]);

    s.days.set(days);
    s.live.set(Some(Live {
        h: h.clone(),
        d: d.clone(),
        now: c.time.get(..13).unwrap_or("").to_string(),
    }));
    s.status
        .set(format!("Last update {}", c.time.get(11..).unwrap_or("")));
}

// ---------- animated SVG icons ----------

fn icon(c: &'static str) -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", role: "img", "aria-label": c,
            {match c {
                "Clear" => rsx! {
                    circle { cx: "12", cy: "12", r: "4" }
                    path { class: "spin", d: "M12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M19 5l-2 2M7 17l-2 2" }
                },
                "Night" => rsx! {
                    path { d: "M20 14.5A8.5 8.5 0 0 1 9.5 4a8.5 8.5 0 1 0 10.5 10.5z" }
                },
                "Cloudy" => rsx! {
                    g { class: "drift", path { d: CLOUD } }
                },
                "Fog" => rsx! {
                    path { class: "drift", d: "M4 8h16" }
                    path { class: "drift back", d: "M4 12h16" }
                    path { class: "drift", d: "M4 16h16" }
                },
                "Rain" => rsx! {
                    path { class: "fall", d: "M9 5l-4 7M11 15l-2 4" }
                    path { class: "fall b", d: "M15 5l-4 7M17 15l-2 4" }
                    path { class: "fall c", d: "M21 5l-4 7" }
                },
                "Snow" => rsx! {
                    path { class: "spin", d: "M12 3v18M4 7.5l16 9M20 7.5l-16 9" }
                },
                "Storm" => rsx! {
                    path { class: "flash", d: "M13 2L5 14h6l-1 8 9-13h-6z" }
                },
                _ => rsx! {},
            }}
        }
    }
}

// ---------- smooth wheel scroll for the hourly strip ----------

#[cfg(target_arch = "wasm32")]
mod strip {
    use std::cell::RefCell;
    use std::rc::Rc;
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;
    use web_sys::Element;

    pub struct StripHandle {
        gl: Rc<RefCell<Glide>>,
    }

    struct Glide {
        goal: f64,
        pos: f64,
        last: f64,
        raf: f64,
        cb: Option<Closure<dyn FnMut(f64)>>,
        wheel_cb: Option<Closure<dyn FnMut(web_sys::WheelEvent)>>,
        el: Element,
    }

    impl StripHandle {
        pub fn stop(&self) {
            let raf = self.gl.borrow().raf;
            if raf != 0.0 {
                if let Some(win) = web_sys::window() {
                    let _ = win.cancel_animation_frame(raf as i32);
                }
            }
            self.gl.borrow_mut().raf = 0.0;
        }

        pub fn reset(&self) {
            self.stop();
            self.gl.borrow().el.set_scroll_left(0);
        }
    }

    pub fn attach(el: Element) -> StripHandle {
        let calm = web_sys::window()
            .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
            .map(|m| m.matches())
            .unwrap_or(false);

        let gl: Rc<RefCell<Glide>> = Rc::new(RefCell::new(Glide {
            goal: 0.0,
            pos: 0.0,
            last: 0.0,
            raf: 0.0,
            cb: None,
            wheel_cb: None,
            el: el.clone(),
        }));

        // glide frame
        {
            let gl2 = gl.clone();
            let frame = Closure::<dyn FnMut(f64)>::new(move |t: f64| {
                let mut st = gl2.borrow_mut();
                let dt = (t - st.last).clamp(0.0, 64.0);
                st.last = t;
                st.pos += (st.goal - st.pos) * (1.0 - (-dt / 110.0).exp());
                if (st.goal - st.pos).abs() < 0.5 {
                    st.el.set_scroll_left(st.goal as i32);
                    st.raf = 0.0;
                    return;
                }
                st.el.set_scroll_left(st.pos as i32);
                if let (Some(win), Some(cb)) = (web_sys::window(), st.cb.as_ref()) {
                    st.raf = win
                        .request_animation_frame(cb.as_ref().unchecked_ref())
                        .unwrap_or(0) as f64;
                }
            });
            gl.borrow_mut().cb = Some(frame);
        }

        // wheel handler
        {
            let gl2 = gl.clone();
            let wheel = Closure::<dyn FnMut(web_sys::WheelEvent)>::new(move |e: web_sys::WheelEvent| {
                if e.ctrl_key() {
                    return;
                }
                let dx = e.delta_x().abs();
                let dy = e.delta_y().abs();
                let raw = if dx > dy { e.delta_x() } else { e.delta_y() };
                let d = raw * if e.delta_mode() != 0 { 40.0 } else { 1.0 };
                let mut st = gl2.borrow_mut();
                let max = (st.el.scroll_width() - st.el.client_width()) as f64;
                let from = if st.raf != 0.0 {
                    st.goal
                } else {
                    st.el.scroll_left() as f64
                };
                if (d < 0.0 && from <= 0.0) || (d > 0.0 && from >= max - 1.0) {
                    return;
                }
                e.prevent_default();
                let goal = (from + d * 1.2).clamp(0.0, max);
                st.goal = goal;
                if calm {
                    st.el.set_scroll_left(goal as i32);
                    return;
                }
                if st.raf == 0.0 {
                    st.pos = st.el.scroll_left() as f64;
                    st.last = web_sys::window()
                        .and_then(|w| w.performance())
                        .map(|p| p.now())
                        .unwrap_or(0.0);
                    if let (Some(win), Some(cb)) = (web_sys::window(), st.cb.as_ref()) {
                        st.raf = win
                            .request_animation_frame(cb.as_ref().unchecked_ref())
                            .unwrap_or(0) as f64;
                    }
                }
            });
            let _ = el.add_event_listener_with_callback("wheel", wheel.as_ref().unchecked_ref());
            gl.borrow_mut().wheel_cb = Some(wheel);
        }

        StripHandle { gl }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod strip {
    pub struct StripHandle;
    impl StripHandle {
        pub fn stop(&self) {}
        pub fn reset(&self) {}
    }
}

#[cfg(target_arch = "wasm32")]
use dioxus::web::WebEventExt;

async fn sleep_ms(ms: u32) {
    #[cfg(target_arch = "wasm32")]
    {
        gloo_timers::future::TimeoutFuture::new(ms).await;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        tokio::time::sleep(std::time::Duration::from_millis(ms as u64)).await;
    }
}

// ---------- app ----------

fn font_css() -> String {
    format!(
        "@font-face{{font-family:'Geist';font-style:normal;font-weight:100 900;font-display:block;src:url(\"{}\") format('woff2');unicode-range:U+0000-00FF,U+0131,U+0152-0153,U+02BB-02BC,U+02C6,U+02DA,U+02DC,U+0304,U+0308,U+0329,U+2000-206F,U+20AC,U+2122,U+2191,U+2193,U+2212,U+2215,U+FEFF,U+FFFD}}\n@font-face{{font-family:'Geist';font-style:normal;font-weight:100 900;font-display:block;src:url(\"{}\") format('woff2');unicode-range:U+0100-02BA,U+02BD-02C5,U+02C7-02CC,U+02CE-02D7,U+02DD-02FF,U+0304,U+0308,U+0329,U+1D00-1DBF,U+1E00-1E9F,U+1EF2-1EFF,U+2020,U+20A0-20AB,U+20AD-20C4,U+2113,U+2C60-2C7F,U+A720-A7FF}}",
        GEIST_LATIN, GEIST_LATIN_EXT
    )
}

// Android shell page. It already contains the CSS, the fonts and the Wet
// logo, so the first frame is styled and the logo stays on screen (in the
// same place as the native launch screen) until the app has drawn.
#[cfg(target_os = "android")]
const ANDROID_INDEX: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover">
<meta name="theme-color" content="#000000">
<meta name="color-scheme" content="dark">
<title>Wet</title>
<style>html,body{background:#000;color:#fff;margin:0;padding:0;min-height:100%;color-scheme:dark}#main{background:#000;min-height:100vh}
#boot{position:fixed;left:0;top:0;right:0;bottom:0;z-index:99999;background:#000;display:flex;align-items:center;justify-content:center}
#boot img{width:240px;height:240px}</style>
<style>__FONTS__</style>
<style>__CSS__</style>
</head>
<body>
<div id="main"></div>
<div id="boot"><img alt="" src="__LOGO__"></div>
<script>
(function(){
var main=document.getElementById('main'),boot=document.getElementById('boot'),done=false,n=0;
function told(){
  if(window.WetNative){try{window.WetNative.ready();}catch(e){}return;}
  if(++n<25)setTimeout(told,200);
}
function finish(){
  if(done)return;done=true;
  if(boot&&boot.parentNode)boot.parentNode.removeChild(boot);
  told();
}
function soon(){
  requestAnimationFrame(function(){requestAnimationFrame(finish);});
  setTimeout(finish,500);
}
if(main.firstChild){soon();}
else{
  var mo=new MutationObserver(function(){if(main.firstChild){mo.disconnect();soon();}});
  mo.observe(main,{childList:true});
}
setTimeout(finish,6000);
})();
</script>
</body>
</html>
"##;

#[cfg(target_os = "android")]
fn android_index() -> String {
    ANDROID_INDEX
        .replace("__FONTS__", &font_css())
        .replace("__CSS__", include_str!("../assets/main.css"))
        .replace("__LOGO__", include_str!("../assets/android/splash_logo.b64").trim())
}

fn main() {
    #[cfg(target_os = "android")]
    {
        let cfg = dioxus::mobile::Config::new()
            .with_custom_index(android_index())
            .with_background_color((0, 0, 0, 255));
        dioxus::LaunchBuilder::mobile().with_cfg(cfg).launch(App);
    }
    #[cfg(not(target_os = "android"))]
    {
        dioxus::launch(App);
    }
}

fn App() -> Element {
    let mut sel = use_signal(|| 0usize);
    let temp = use_signal(|| "10°".to_string());
    let cond = use_signal(|| "Clear  8° / 15°".to_string());
    let details: Signal<Vec<DetailRow>> = use_signal(|| {
        vec![
            DetailRow {
                label: "Precipitation".to_string(),
                value: "0%".to_string(),
            },
            DetailRow {
                label: "Max wind gust".to_string(),
                value: "19 km/h".to_string(),
            },
        ]
    });
    let sun: Signal<Option<SunInfo>> = use_signal(|| None);
    let days: Signal<Vec<Day>> = use_signal(snapshot_days);
    let live: Signal<Option<Live>> = use_signal(|| None);
    let status = use_signal(|| "Offline. Saved forecast from 14 December 2026".to_string());
    let mut strip_handle: Signal<Option<std::rc::Rc<strip::StripHandle>>> = use_signal(|| None);

    let store = Store {
        temp,
        cond,
        details,
        sun,
        days,
        live,
        status,
    };

    // First load, then refresh every 15 minutes.
    use_future(move || async move {
        load(store).await;
        loop {
            sleep_ms(900_000).await;
            load(store).await;
        }
    });

    // Reset the hourly strip scroll when the shown day changes (old `show()`).
    use_effect(move || {
        let _ = *sel.read();
        let _ = live.read().is_some();
        let _ = strip_handle.read().is_some();
        if let Some(h) = strip_handle.read().as_ref() {
            h.reset();
        }
    });

    // ----- derived view data (old `show()` + `bars()`) -----
    let sel_idx = *sel.read();
    let days_list = days.read().clone();
    let temp_str = temp.read().clone();
    let cond_str = cond.read().clone();
    let details_list = details.read().clone();
    let sun_info = sun.read().clone();
    let status_str = status.read().clone();
    let live_now = live.read().clone();

    let safe_sel = sel_idx.min(days_list.len().saturating_sub(1));

    let hour_title;
    let mut hour_items: Vec<HourItem> = Vec::new();
    let mut snap_text: Option<String> = None;
    let mut show_curve = false;
    let mut curve_texts: Vec<CurveText> = Vec::new();
    let mut points_str = String::new();
    let bars_title;
    let mut bars_items: Vec<(String, f64)> = Vec::new();

    if let Some(l) = &live_now {
        let name = if sel_idx != 0 {
            days_list
                .get(safe_sel)
                .map(|d| d.name.clone())
                .unwrap_or_default()
        } else {
            "Today".to_string()
        };
        let date = l.d.time.get(safe_sel).cloned().unwrap_or_default();
        let mut list: Vec<usize> = Vec::new();
        if sel_idx != 0 {
            for (i, t) in l.h.time.iter().enumerate() {
                if t.starts_with(&date) {
                    list.push(i);
                }
            }
        } else {
            for (i, t) in l.h.time.iter().enumerate() {
                if t.get(..13).unwrap_or("") >= l.now.as_str() {
                    list.push(i);
                    if list.len() == 24 {
                        break;
                    }
                }
            }
        }

        hour_title = if sel_idx != 0 {
            format!("{}, hour by hour", name)
        } else {
            "Next 24 hours".to_string()
        };
        for &i in &list {
            hour_items.push(HourItem {
                label: format!(
                    "{}:00",
                    l.h.time
                        .get(i)
                        .and_then(|t| t.get(11..13))
                        .unwrap_or("")
                ),
                kind: sky(&l.h, i),
                temp: format!("{}°", r(l.h.temperature_2m.get(i).copied().unwrap_or(0.0))),
            });
        }
        show_curve = true;
        let temps: Vec<f64> = list
            .iter()
            .map(|&i| l.h.temperature_2m.get(i).copied().unwrap_or(0.0))
            .collect();
        let pts = curve_points(&temps);
        points_str = pts
            .iter()
            .map(|(x, y)| format!("{},{}", x, y))
            .collect::<Vec<_>>()
            .join(" ");
        for (i, (x, y)) in pts.iter().enumerate() {
            if i % 3 == 0 {
                curve_texts.push(CurveText {
                    x: *x,
                    y: *y - 10.0,
                    label: format!("{}°", r(temps[i])),
                });
            }
        }
        bars_title = format!(
            "Chance of rain, {}",
            if sel_idx != 0 {
                name
            } else {
                "next 24 hours".to_string()
            }
        );
        for &i in &list {
            bars_items.push((
                l.h.time
                    .get(i)
                    .and_then(|t| t.get(11..13))
                    .unwrap_or("")
                    .to_string(),
                l.h.precipitation_probability
                    .get(i)
                    .copied()
                    .flatten()
                    .unwrap_or(0.0),
            ));
        }
    } else {
        // Snapshot mode
        let x = &SNAP[safe_sel.min(SNAP.len() - 1)];
        hour_title = if sel_idx != 0 {
            x.name.to_string()
        } else {
            "Today".to_string()
        };
        snap_text = Some(format!(
            "{}, {}° / {}°, rain {}%, gusts {} km/h. Hourly detail needs live data.",
            x.kind, x.low, x.high, x.rain, x.gust
        ));
        bars_title = "Chance of rain by day".to_string();
        for d in days_list.iter() {
            bars_items.push((d.name.clone(), d.rain));
        }
    }

    let bar_every = if bars_items.len() > 8 { 3 } else { 1 };
    let bar_rows: Vec<BarRow> = bars_items
        .iter()
        .enumerate()
        .map(|(n, (label, value))| {
            let shown = n % bar_every == 0;
            BarRow {
                title: format!("{}%", num(*value)),
                top: if shown {
                    format!("{}%", num(*value))
                } else {
                    "\u{a0}".to_string()
                },
                height: format!("height:{}%", num(*value)),
                bottom: if shown {
                    label.clone()
                } else {
                    "\u{a0}".to_string()
                },
            }
        })
        .collect();

    let day_rows: Vec<DayRow> = days_list
        .iter()
        .enumerate()
        .map(|(i, d)| DayRow {
            name: d.name.clone(),
            kind: d.kind,
            rain: format!("{}%", num(d.rain)),
            range: format!("{}° / {}°", d.low, d.high),
            pressed: i == sel_idx,
        })
        .collect();

    let sun_shown = sun_info.is_some();

    // On Android the shell page already has the title, viewport, CSS and fonts,
    // so nothing has to be injected at startup.
    let inject_head = !cfg!(target_os = "android");
    let font_style = if inject_head { font_css() } else { String::new() };

    rsx! {
        if inject_head {
            Title { "Wet" }
            Meta { name: "viewport", content: "width=device-width, initial-scale=1, viewport-fit=cover" }
            Meta { name: "theme-color", content: "#000000" }
            Link { rel: "icon", href: ICON_ICO }
            Link { rel: "apple-touch-icon", href: ICON_192 }
            Stylesheet { href: CSS }
            style { "{font_style}" }
        }

        main {
            header {
                h1 { "Blida, Algeria" }
                nav {
                    button {
                        id: "refresh",
                        aria_label: "Refresh",
                        title: "Refresh",
                        onclick: move |_| async move {
                            load(store).await;
                        },
                        svg {
                            view_box: "0 0 24 24",
                            "aria-hidden": "true",
                            path { d: "M20 12a8 8 0 1 1-2.34-5.66L20 8.5M20 3.5v5h-5" }
                        }
                    }
                }
            }
            div {
                div { class: "temp", id: "temp", "{temp_str}" }
                p { class: "cond", id: "cond", "{cond_str}" }
                div { id: "details",
                    for row in details_list.iter() {
                        div { class: "row", span { "{row.label}" } span { "{row.value}" } }
                    }
                }
                section { id: "sun", style: "margin-top:28px", hidden: !sun_shown,
                    if let Some(si) = sun_info {
                        h2 { "Daylight" }
                        div { class: "track", i { style: "width:{num(si.pct)}%" } }
                        div { class: "ends",
                            span { "Sunrise {si.sunrise}" }
                            span { "Sunset {si.sunset}" }
                        }
                    }
                }
            }
            div {
                section { id: "hourSec",
                    h2 { id: "hourTitle", "{hour_title}" }
                    div {
                        class: "strip",
                        id: "hours",
                        tabindex: "0",
                        aria_label: "Hourly forecast",
                        onmounted: move |e| {
                            #[cfg(target_arch = "wasm32")]
                            {
                                let el: web_sys::Element = e.as_web_event();
                                strip_handle.set(Some(std::rc::Rc::new(strip::attach(el))));
                            }
                            #[cfg(not(target_arch = "wasm32"))]
                            {
                                let _ = &e;
                                strip_handle.set(None);
                            }
                        },
                        if let Some(t) = snap_text {
                            p { style: "text-align:left", "{t}" }
                        }
                        for item in hour_items.iter() {
                            div {
                                span { "{item.label}" }
                                {icon(item.kind)}
                                b { "{item.temp}" }
                            }
                        }
                    }
                }
                section { id: "curveSec", hidden: !show_curve,
                    h2 { "Temperature" }
                    svg { id: "curve", view_box: "0 0 600 110", role: "img", "aria-label": "Temperature trend",
                        if show_curve {
                            polyline { points: "{points_str}" }
                            for ct in curve_texts.iter() {
                                text { x: "{ct.x}", y: "{ct.y}", "{ct.label}" }
                            }
                        }
                    }
                }
                section {
                    h2 { id: "rainTitle", "{bars_title}" }
                    div { class: "bars", id: "bars",
                        for b in bar_rows.iter() {
                            div { title: "{b.title}",
                                span { "{b.top}" }
                                em { i { style: "{b.height}" } }
                                span { "{b.bottom}" }
                            }
                        }
                    }
                }
                section {
                    h2 { "Week" }
                    div { id: "week",
                        for (i, d) in day_rows.iter().enumerate() {
                            button {
                                class: "day",
                                aria_pressed: if d.pressed { "true" } else { "false" },
                                onclick: move |_| sel.set(i),
                                span { "{d.name}" }
                                {icon(d.kind)}
                                span { "{d.rain}" }
                                span { "{d.range}" }
                            }
                        }
                    }
                }
            }
            footer { id: "status", role: "status", "{status_str}" }
        }
    }
}
