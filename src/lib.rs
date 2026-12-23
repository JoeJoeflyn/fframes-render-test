//! Bếp từ: Vox-style paper collage, 1080x1920 @ 30 fps.
//! Flow cutouts on kraft paper, stepped (10 fps) motion. Blue is always electricity, orange is always heat.
//! Cue times are scene-local seconds = 0.15 s audio offset + Whisper t0
//! (apps/tech-short/timings/bep-tu-vox.json).
use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, FontQuery, Frame,
    Overlap, Scene, Scenes, Svgr, Video, include_media_dir,
};

include_media_dir!(pub struct FframesVidMedia, "media");

pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;

const TITLE: &str = "Oswald";
const HAND: &str = "Shantell Sans";

const RED: &str = "#B8372A";
const ARROW: &str = "#D4402B";
const CREAM: &str = "#F6EBD3";
const BLUE: &str = "#1F5F99";
const INK: &str = "#3A2614";
const HEAT: &str = "#CF4413";

const VO: f32 = 0.15; // voice track start inside each scene
const TAIL: f32 = 0.5;

/// Cue: scene-local time of a spoken word.
const fn c(t0: f32) -> f32 {
    VO + t0
}

/// Stepped time: motion moves on every third frame (Vox cut-out feel).
fn stepped(frame: &Frame) -> f32 {
    let f = (frame.seconds() * 30.0).round();
    (f / 3.0).floor() * 3.0 / 30.0
}

fn hash(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x % 1000) as f32 / 1000.0
}

/// Deterministic ±0.4° wobble per piece and step.
fn wobble(seed: u32, t: f32) -> f32 {
    (hash(seed, (t * 10.0).round() as u32) - 0.5) * 0.8
}

/// Back-out drop-in over 9 frames: (progress 0..1 eased, opacity).
fn drop_in(t: f32, at: f32) -> (f32, f32) {
    // what opens a scene is already in place on its first frame
    let at = if at < 0.11 { at - 0.4 } else { at };
    let p = ((t - at) / 0.3).clamp(0.0, 1.0);
    let c1 = 1.6;
    let q = p - 1.0;
    let e = 1.0 + (c1 + 1.0) * q * q * q + c1 * q * q;
    (e, (p * 3.0).min(1.0))
}

fn ease(t: f32, at: f32, dur: f32) -> f32 {
    let p = ((t - at) / dur).clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}

fn dims(name: &str) -> (f32, f32) {
    match name {
        "alu.png" => (544.0, 285.0),
        "burner.png" => (531.0, 248.0),
        "bus.png" => (572.0, 209.0),
        "clay.png" => (544.0, 294.0),
        "coil.png" => (562.0, 192.0),
        "copper.png" => (545.0, 283.0),
        "dryer.png" => (487.0, 529.0),
        "egg.png" => (575.0, 261.0),
        "glass.png" => (534.0, 294.0),
        "hand.png" => (456.0, 183.0),
        "hob.png" => (853.0, 187.0),
        "ice.png" => (283.0, 306.0),
        "iron.png" => (555.0, 289.0),
        "magnet.png" => (268.0, 325.0),
        "newspaper.png" => (1184.0, 146.0),
        "plug.png" => (324.0, 143.0),
        "pot.png" => (597.0, 358.0),
        "stove53.png" => (407.0, 527.0),
        "stove70.png" => (407.0, 526.0),
        "women.png" => (513.0, 325.0),
        _ => (100.0, 100.0),
    }
}

fn empty<'a>() -> Svgr<'a> {
    fframes::svgr!(<g />)
}

/// A photo cutout centred on (x, y), `w` wide, dropping in at `at`.
fn piece<'a>(
    ctx: &FFramesContext<'a, '_>, t: f32, name: &'static str, x: f32, y: f32, w: f32, rot: f32,
    at: f32, seed: u32,
) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let Some(img) = ctx.get_image(name) else { return empty() };
    let (iw, ih) = dims(name);
    let h = w * ih / iw;
    let (e, o) = drop_in(t, at);
    let dy = (1.0 - e) * -160.0;
    let r = rot + wobble(seed, t);
    let tr = format!("translate({x} {}) rotate({r}) translate({} {})", y + dy, -w / 2.0, -h / 2.0);
    fframes::svgr!(
        <g transform={tr} opacity={o}>
            <image href={img.href()} width={w} height={h} filter="url(#sh)" />
        </g>
    )
}

/// Paper texture plus the shared shadow filter.
fn backdrop<'a>(ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let paper = ctx.get_image("paper.jpg").expect("media/paper.jpg").href();
    fframes::svgr!(
        <g>
            <defs>
                <filter id="sh" x="-20%" y="-20%" width="140%" height="160%">
                    <feDropShadow dx="0" dy="12" stdDeviation="9" flood-color="#5a3a1a" flood-opacity="0.42" />
                </filter>
                <linearGradient id="heat" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0" stop-color="#FF8A2B" stop-opacity="0" />
                    <stop offset="0.6" stop-color="#FF6A1A" stop-opacity="0.75" />
                    <stop offset="1" stop-color="#FFB23D" stop-opacity="1" />
                </linearGradient>
            </defs>
            <rect width={WIDTH} height={HEIGHT} fill="#d9b98a" />
            <image href={paper} width={WIDTH} height={HEIGHT} preserveAspectRatio="xMidYMid slice" />
        </g>
    )
}

/// Torn red title strip with cream Oswald text.
fn title<'a>(t: f32, text: &'static str, seed: u32) -> Svgr<'a> {
    let (e, o) = drop_in(t, 0.05);
    let (y0, y1) = (150.0, 290.0);
    let mut pts = String::new();
    let n = 24;
    for i in 0..=n {
        let x = 40.0 + i as f32 * 1000.0 / n as f32;
        pts.push_str(&format!("{x},{} ", y0 + hash(seed, i) * 14.0));
    }
    for i in (0..=n).rev() {
        let x = 40.0 + i as f32 * 1000.0 / n as f32;
        pts.push_str(&format!("{x},{} ", y1 - hash(seed + 7, i) * 14.0));
    }
    let tr = format!("translate({} 0) rotate({} 540 220)", (1.0 - e) * -300.0, -1.2 + wobble(seed, t));
    fframes::svgr!(
        <g transform={tr} opacity={o}>
            <polygon points={pts} fill={RED} filter="url(#sh)" />
            <text x="540" y="248" font-family={TITLE} font-size="76" font-weight="700" fill={CREAM} text-anchor="middle" letter-spacing="1">{text}</text>
        </g>
    )
}

/// Handwritten note, popping in at `at`.
fn note<'a>(t: f32, text: &'static str, x: f32, y: f32, size: f32, rot: f32, at: f32) -> Svgr<'a> {
    note_c(t, text, x, y, size, rot, at, INK)
}

fn note_c<'a>(t: f32, text: &'static str, x: f32, y: f32, size: f32, rot: f32, at: f32, color: &'static str) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let (e, o) = drop_in(t, at);
    let s = 0.6 + 0.4 * e;
    let tr = format!("translate({x} {y}) rotate({rot}) scale({s})");
    fframes::svgr!(
        <g transform={tr} opacity={o}>
            <text x="0" y="0" font-family={HAND} font-size={size} font-weight="700" fill={color} stroke={color} stroke-width="2.5" text-anchor="middle">{text}</text>
        </g>
    )
}

/// Red marker arrow drawn on from (x1,y1) to (x2,y2) over 0.4 s starting at `at`.
fn arrow<'a>(t: f32, x1: f32, y1: f32, x2: f32, y2: f32, at: f32) -> Svgr<'a> {
    arrow_c(t, x1, y1, x2, y2, at, ARROW)
}

fn arrow_c<'a>(t: f32, x1: f32, y1: f32, x2: f32, y2: f32, at: f32, color: &'static str) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let p = ease(t, at, 0.4);
    let (ex, ey) = (x1 + (x2 - x1) * p, y1 + (y2 - y1) * p);
    let ang = (y2 - y1).atan2(x2 - x1);
    let head = if p >= 0.99 {
        let a1 = ang + 2.6;
        let a2 = ang - 2.6;
        let pts = format!(
            "{x2},{y2} {},{} {},{}",
            x2 + 34.0 * a1.cos(), y2 + 34.0 * a1.sin(), x2 + 34.0 * a2.cos(), y2 + 34.0 * a2.sin()
        );
        fframes::svgr!(<polygon points={pts} fill={color} />)
    } else {
        empty()
    };
    fframes::svgr!(
        <g>
            <line x1={x1} y1={y1} x2={ex} y2={ey} stroke={color} stroke-width="10" stroke-linecap="round" />
            {head}
        </g>
    )
}

/// Fade a layer without moving it.
fn fade<'a>(o: f32, s: Svgr<'a>) -> Svgr<'a> {
    fframes::svgr!(<g opacity={o.clamp(0.0, 1.0)}>{s}</g>)
}

/// Heat: orange glow climbing `h` px from the bottom edge `yb` of a pot.
fn glow<'a>(t: f32, x: f32, yb: f32, w: f32, h: f32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let o = ease(t, at, 0.8) * (0.88 + 0.12 * (t * 6.0).sin());
    // rounded like the pot's own base, so no heat shows outside the metal
    let (l, r, top, k) = (x - w / 2.0, x + w / 2.0, yb - h, w * 0.13);
    let d = format!("M{l},{top} L{r},{top} L{r},{} Q{r},{} {},{yb} L{},{yb} Q{l},{} {l},{} Z", yb - k, yb - k * 0.2, r - k * 1.5, l + k * 1.5, yb - k * 0.2, yb - k);
    fframes::svgr!(<path d={d} fill="url(#heat)" opacity={o} />)
}

/// Steam curling up from (x, y).
fn steam<'a>(t: f32, x: f32, y: f32, w: f32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let v: Vec<Svgr> = (0..5)
        .map(|k| {
            let u = ((t - at) * 0.6 + k as f32 * 0.37).fract();
            let x0 = x + (k as f32 / 4.0 - 0.5) * w;
            let y0 = y - u * 90.0;
            let o = (1.0 - u) * ((t - at) * 2.0).min(1.0);
            let d = format!("M{x0},{y0} q-26,-28 0,-56 q26,-28 0,-56");
            fframes::svgr!(<path d={d} fill="none" stroke="#FFFDF6" stroke-width="17" stroke-linecap="round" opacity={o} />)
        })
        .collect();
    fframes::svgr!(<g>{v}</g>)
}

fn flame<'a>(x: f32, y: f32, h: f32, hot: bool, o: f32) -> Svgr<'a> {
    let shape = |k: f32| {
        let (w, h) = (h * 0.34 * k, h * k);
        format!("M{},{y} Q{},{} {x},{} Q{},{} {},{y} Q{x},{} {},{y} Z", x - w * 0.7, x - w * 1.5, y - h * 0.45, y - h, x + w * 1.5, y - h * 0.45, x + w * 0.7, y + h * 0.12, x - w * 0.7)
    };
    let (outer, inner) = if hot { ("#E8571C", "#FFC23D") } else { ("#A99B86", "#CDBFA8") };
    fframes::svgr!(
        <g opacity={o}>
            <path d={shape(1.0)} fill={outer} filter="url(#sh)" />
            <path d={shape(0.55)} fill={inner} />
        </g>
    )
}

/// Row of flickering paper flames, `spread` px wide.
fn flames<'a>(t: f32, x: f32, y: f32, spread: f32, h: f32, n: u32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let v: Vec<Svgr> = (0..n)
        .map(|k| {
            let fx = x + (k as f32 / (n - 1) as f32 - 0.5) * spread;
            let fh = h * ease(t, at, 0.3).max(0.1) * (0.78 + 0.4 * hash(k + 40, (t * 10.0).round() as u32));
            flame(fx, y, fh, true, 1.0)
        })
        .collect();
    fframes::svgr!(<g>{v}</g>)
}

/// Electricity running round a loop. Blue is always electricity.
fn current<'a>(t: f32, x: f32, y: f32, rx: f32, ry: f32, speed: f32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let dots: Vec<Svgr> = (0..6)
        .map(|k| {
            let a = std::f32::consts::TAU * (k as f32 / 6.0 + t * speed);
            fframes::svgr!(<circle cx={x + rx * a.cos()} cy={y + ry * a.sin()} r="11" fill={BLUE} stroke={CREAM} stroke-width="4" />)
        })
        .collect();
    fframes::svgr!(
        <g opacity={ease(t, at, 0.3)}>
            <ellipse cx={x} cy={y} rx={rx} ry={ry} fill="none" stroke={CREAM} stroke-width="13" />
            <ellipse cx={x} cy={y} rx={rx} ry={ry} fill="none" stroke={BLUE} stroke-width="7" />
            {dots}
        </g>
    )
}

/// Magnetic pull through the pot base: arrows that keep flipping up and down.
fn field<'a>(t: f32, xs: &[f32], y0: f32, y1: f32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let up = ((t - at) * 2.5) as i32 % 2 == 0;
    let (a, b, s) = if up { (y0, y1, 1.0) } else { (y1, y0, -1.0) };
    let v: Vec<Svgr> = xs
        .iter()
        .map(|&x| {
            let head = format!("{x},{} {},{} {},{}", b - 14.0 * s, x - 20.0, b + 20.0 * s, x + 20.0, b + 20.0 * s);
            fframes::svgr!(
                <g>
                    <line x1={x} y1={a} x2={x} y2={b + 14.0 * s} stroke={CREAM} stroke-width="17" stroke-linecap="round" />
                    <line x1={x} y1={a} x2={x} y2={b + 14.0 * s} stroke={INK} stroke-width="9" stroke-linecap="round" />
                    <polygon points={head} fill={INK} stroke={CREAM} stroke-width="4" />
                </g>
            )
        })
        .collect();
    fframes::svgr!(<g opacity={ease(t, at, 0.3)}>{v}</g>)
}

/// Power cord from the plug to the back of the stove, with electricity running along it.
fn cord<'a>(t: f32, at: f32) -> Svgr<'a> {
    let (p, q) = ([278.0_f32, 350.0, 130.0, 190.0], [649.0_f32, 700.0, 810.0, 965.0]);
    let d = format!("M{},{} C{},{} {},{} {},{}", p[0], q[0], p[1], q[1], p[2], q[2], p[3], q[3]);
    let bez = |v: &[f32; 4], u: f32| {
        let w = 1.0 - u;
        w * w * w * v[0] + 3.0 * w * w * u * v[1] + 3.0 * w * u * u * v[2] + u * u * u * v[3]
    };
    let dots: Vec<Svgr> = if t < at {
        Vec::new()
    } else {
        (0..4)
            .map(|k| {
                let u = (k as f32 / 4.0 + t * 0.5).fract();
                fframes::svgr!(<circle cx={bez(&p, u)} cy={bez(&q, u)} r="11" fill={BLUE} stroke={CREAM} stroke-width="4" />)
            })
            .collect()
    };
    fframes::svgr!(
        <g>
            <path d={d.clone()} fill="none" stroke={CREAM} stroke-width="24" stroke-linecap="round" />
            <path d={d} fill="none" stroke="#1E1E1E" stroke-width="13" stroke-linecap="round" />
            {dots}
        </g>
    )
}

/// Dryer wire at y: grey, then glowing as `heat` goes to 1, with electricity running along it.
fn wire<'a>(t: f32, x0: f32, x1: f32, y: f32, heat: f32, run: bool, seed: u32) -> Svgr<'a> {
    let n = 14;
    let zig = |i: usize| (x0 + (x1 - x0) * i as f32 / n as f32, y + if i % 2 == 0 { -20.0 } else { 20.0 });
    let mut d = String::new();
    for i in 0..=n {
        let (x, y) = zig(i);
        d.push_str(&format!("{}{x},{y} ", if i == 0 { "M" } else { "L" }));
    }
    let mix = |a: f32, b: f32| (a + (b - a) * heat) as u8;
    let col = format!("#{:02x}{:02x}{:02x}", mix(150.0, 255.0), mix(146.0, 92.0), mix(140.0, 28.0));
    let dots: Vec<Svgr> = (0..if run { 3 } else { 0 })
        .map(|k| {
            let u = (t * 0.7 + k as f32 / 3.0 + seed as f32 * 0.21).fract() * n as f32;
            let (a, b) = (zig(u as usize), zig((u as usize + 1).min(n)));
            let f = u.fract();
            fframes::svgr!(<circle cx={a.0 + (b.0 - a.0) * f} cy={a.1 + (b.1 - a.1) * f} r="10" fill="#4FA3E8" stroke={CREAM} stroke-width="3" />)
        })
        .collect();
    fframes::svgr!(
        <g>
            <path d={d.clone()} fill="none" stroke="#FF6A1A" stroke-width="30" stroke-linejoin="round" opacity={0.35 * heat} />
            <path d={d} fill="none" stroke={col} stroke-width="10" stroke-linejoin="round" />
            {dots}
        </g>
    )
}

/// Ten parts of heat; the first `kept` stay hot after `cut`, the rest go cold.
fn tenths<'a>(t: f32, x: f32, y: f32, kept: f32, at: f32, cut: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let v: Vec<Svgr> = (0..10)
        .map(|i| {
            let (fx, fy) = (x + (i % 5) as f32 * 115.0, y + (i / 5) as f32 * 130.0);
            let o = ((t - at) * 12.0 - i as f32).clamp(0.0, 1.0);
            let part = (kept - i as f32).clamp(0.0, 1.0);
            let lost = if t < cut { 0.0 } else { ease(t, cut, 0.5) * (1.0 - part) };
            fframes::svgr!(<g opacity={o}>{flame(fx, fy, 100.0, false, 0.75)}{flame(fx, fy, 100.0, true, 1.0 - lost)}</g>)
        })
        .collect();
    fframes::svgr!(<g>{v}</g>)
}

/// Red text on a cream paper strip, for words that sit on top of a photo.
fn stamp<'a>(t: f32, text: &'static str, x: f32, y: f32, w: f32, size: f32, rot: f32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let (e, o) = drop_in(t, at);
    let tr = format!("translate({x} {y}) rotate({rot}) scale({})", 0.6 + 0.4 * e);
    fframes::svgr!(
        <g transform={tr} opacity={o}>
            <rect x={-w / 2.0} y={-size * 0.95} width={w} height={size * 1.45} rx="6" fill={CREAM} filter="url(#sh)" />
            <text x="0" y="0" font-family={HAND} font-size={size} font-weight="700" fill={RED} stroke={RED} stroke-width="2" text-anchor="middle">{text}</text>
        </g>
    )
}

fn rule<'a>(x1: f32, y1: f32, x2: f32, y2: f32) -> Svgr<'a> {
    fframes::svgr!(<line x1={x1} y1={y1} x2={x2} y2={y2} stroke={INK} stroke-width="6" stroke-linecap="round" opacity="0.35" />)
}

/// Cream caption strip, bottom anchored 180 px from the frame bottom, words wrapped.
fn caption<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, t: f32, chunks: &'static [(f32, &'static str)]) -> Svgr<'a> {
    let text = chunks.iter().rev().find(|(at, _)| t >= *at).map_or(chunks[0].1, |(_, s)| *s);
    const SIZE: usize = 50;
    const MAXW: f32 = 900.0;
    let _font = FontQuery { family: TITLE, size: SIZE, weight: 600, ..Default::default() };
    let wrap = |maxw: f32| {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for w in text.split_whitespace() {
        let cand = if cur.is_empty() { w.to_string() } else { format!("{cur} {w}") };
        // shortcut: char-count estimate (text_width needs a context-lifetime str); switch if lines overflow
        let width = cand.chars().count() as f32 * SIZE as f32 * 0.40;
        if width > maxw && !cur.is_empty() {
            lines.push(cur);
            cur = w.to_string();
        } else {
            cur = cand;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
        lines
    };
    let count = wrap(MAXW).len();
    let mut maxw = MAXW;
    while maxw > 200.0 && wrap(maxw - 20.0).len() == count {
        maxw -= 20.0;
    }
    let lines = wrap(maxw);
    let lh = 66.0;
    let h = lines.len() as f32 * lh + 44.0;
    let bottom = HEIGHT as f32 - 180.0;
    let top = bottom - h;
    let rows: Vec<Svgr> = lines
        .into_iter()
        .enumerate()
        .map(|(i, l)| {
            let y = top + 18.0 + 50.0 + i as f32 * lh;
            fframes::svgr!(<text x="540" y={y} font-family={TITLE} font-size={SIZE} font-weight="700" fill={INK} text-anchor="middle">{l}</text>)
        })
        .collect();
    fframes::svgr!(
        <g>
            <rect x="50" y={top} width="980" height={h} rx="6" fill={CREAM} filter="url(#sh)" />
            {rows}
        </g>
    )
}

/// Camera push 1 → 1.07 with slight vertical drift; captions stay outside.
fn camera<'a>(t: f32, dur: f32, layers: Vec<Svgr<'a>>) -> Svgr<'a> {
    let p = (t / dur).clamp(0.0, 1.0);
    let s = 1.0 + 0.07 * p;
    let tr = format!("translate(540 900) scale({s}) translate(-540 {})", -900.0 - 14.0 * p);
    fframes::svgr!(<g transform={tr}>{layers}</g>)
}

fn scene_audio(vo: &'static str) -> AudioMap<'static> {
    AudioMap::from(vec![AudioTrack::new(vo, Second(VO)..Eof).voice()])
}

macro_rules! scene {
    ($name:ident, $vo:expr, $dur:expr, $cap:expr, |$t:ident, $ctx:ident| $body:block) => {
        #[derive(Debug)]
        pub struct $name;
        impl Scene for $name {
            fn duration(&self) -> Duration<'_> {
                Duration::Auto + Duration::Seconds(TAIL)
            }
            fn overlap(&self) -> Overlap {
                Overlap::None
            }
            fn audio(&self) -> AudioMap<'_> {
                scene_audio($vo)
            }
            fn render_frame<'a>(&'a self, mut frame: Frame, $ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
                let $t = stepped(&frame);
                let frame_t = $t;
                let layers: Vec<Svgr<'a>> = $body;
                let cap = caption(&mut frame, $ctx, frame_t, $cap);
                fframes::svgr!(
                    <g>
                        {backdrop($ctx)}
                        {camera($t, $dur, layers)}
                        {cap}
                    </g>
                )
            }
        }
    };
}

// Scene lengths (audio + offset + tail) for the camera push.
const D1: f32 = 7.76 + VO + TAIL;
const D2: f32 = 8.64 + VO + TAIL;
const D3: f32 = 11.59 + VO + TAIL;
const D4: f32 = 14.01 + VO + TAIL;
const D5: f32 = 15.77 + VO + TAIL;
const D6: f32 = 19.40 + VO + TAIL;
const D7: f32 = 11.01 + VO + TAIL;
const D8: f32 = 16.27 + VO + TAIL;
const D9: f32 = 11.51 + VO + TAIL;

const CAP1: &[(f32, &str)] = &[
    (0.00, "Đặt một tờ báo lên bếp từ, rồi đặt nồi nước lên trên tờ báo."),
    (3.61, "Bật bếp một lúc, nước trong nồi sôi sùng sục, mà tờ báo vẫn không cháy."),
    (7.17, "Sao lại thế nhỉ?"),
];
const CAP2: &[(f32, &str)] = &[
    (0.00, "Với bếp ga, ngọn lửa nóng trước, rồi lửa mới làm nóng cái nồi."),
    (3.61, "Bếp từ thì khác. Nó không có lửa, mặt bếp cũng không tự nóng lên."),
    (7.13, "Nó làm cho chính cái đáy nồi tự nóng."),
];
const CAP3: &[(f32, &str)] = &[
    (0.00, "Muốn hiểu thì bạn nhìn vào bên trong cái máy sấy tóc."),
    (2.87, "Trong đó có mấy sợi dây kim loại."),
    (4.49, "Khi bật máy, điện chạy qua, dây cản điện lại, nên dây nóng đỏ lên."),
    (8.47, "Đáy nồi trên bếp từ cũng nóng lên vì có điện chạy bên trong như thế."),
];
const CAP4: &[(f32, &str)] = &[
    (0.00, "Bếp thì có cắm điện, nhưng cái nồi thì không có dây điện nào cả."),
    (3.49, "Vậy điện trong đáy nồi ở đâu ra?"),
    (5.65, "Ngay dưới mặt kính của bếp có một cuộn dây đồng."),
    (7.95, "Khi điện chạy qua, cuộn dây biến thành một cái nam châm."),
    (10.99, "Nam châm này đổi chiều liên tục, mấy chục nghìn lần mỗi giây."),
];
const CAP5: &[(f32, &str)] = &[
    (0.00, "Khi một cái nam châm cứ đổi chiều như vậy ở sát miếng kim loại, trong miếng kim loại sẽ tự sinh ra dòng điện."),
    (5.91, "Thế là trong đáy nồi có những dòng điện chạy vòng vòng."),
    (8.63, "Đáy nồi cản chúng lại, nên nóng lên, rồi làm nóng nước."),
    (11.69, "Còn tờ báo không phải kim loại, trong nó không có dòng điện nào, nên nó không tự nóng lên."),
];
const CAP6: &[(f32, &str)] = &[
    (0.00, "Đó cũng là lý do bếp từ kén nồi."),
    (2.33, "Nồi đất, nồi thủy tinh không cho điện chạy qua, nên không nóng."),
    (5.83, "Nồi nhôm, nồi đồng thì ngược lại, điện chạy qua quá dễ, gần như không bị cản, nên cũng chẳng nóng được mấy."),
    (11.55, "Hợp nhất là nồi có đáy bằng sắt, hoặc loại thép hút nam châm."),
    (14.95, "Trước khi mua nồi, bạn cứ lấy cục nam châm thử vào đáy."),
    (17.81, "Nam châm hít chặt thì thường là dùng được."),
];
const CAP7: &[(f32, &str)] = &[
    (0.00, "Nấu bếp ga, lửa tỏa ra xung quanh rất nhiều."),
    (2.41, "Cứ 10 phần nhiệt thì chỉ khoảng 3 phần vào được đồ ăn."),
    (5.05, "Còn bếp từ làm nóng thẳng đáy nồi, nên được hơn 8 phần."),
    (8.51, "Vì thế nấu nhanh hơn, mà bếp cũng đỡ nóng hơn."),
];
const CAP8: &[(f32, &str)] = &[
    (0.00, "Năm 1953, hãng xe hơi Mỹ General Motors mang một cái bếp lạ đi biểu diễn."),
    (5.85, "Họ rán chín một quả trứng, trong khi cốc kem đặt ngay trên mặt bếp vẫn đông cứng."),
    (10.05, "Người xem mê lắm, nhưng cái bếp đó không bao giờ được bán."),
    (12.93, "Phải gần 20 năm sau, một hãng khác mới bắt đầu làm bếp từ để bán."),
];
const CAP9: &[(f32, &str)] = &[
    (0.00, "Tóm lại, bếp từ không đốt nóng cái nồi, mà làm cho cái nồi tự nóng lên."),
    (4.71, "Nhưng nấu xong thì đừng vội đặt tay lên bếp nhé."),
    (7.25, "Mặt kính không tự nóng, nhưng nó bị cái nồi nóng truyền nhiệt sang, nên vẫn làm bạn bỏng được đấy."),
];

// ─── 1. Newspaper under a boiling pot ────────────────────────────────────
scene!(Hook, "s01_hook.wav", D1, CAP1, |t, ctx| {
    let boil = c(4.78);
    let jig = if t >= boil { 4.0 * (t * 37.0).sin() } else { 0.0 };
    vec![
        title(t, "BÁO KHÔNG CHÁY?", 1),
        piece(ctx, t, "hob.png", 540.0, 1200.0, 920.0, 0.0, 0.0, 2),
        piece(ctx, t, "newspaper.png", 540.0, 1128.0, 820.0, 0.0, c(0.42), 3),
        piece(ctx, t, "pot.png", 540.0 + jig, 967.0, 600.0, 0.0, c(1.64), 4),
        steam(t, 540.0, 770.0, 330.0, boil),
        if t < c(7.02) { note(t, "báo có cháy không?", 540.0, 450.0, 84.0, -2.0, 0.1) } else { empty() },
        note(t, "bật bếp", 190.0, 1375.0, 60.0, -3.0, c(3.46)),
        note_c(t, "nước sôi!", 215.0, 620.0, 72.0, -4.0, boil, HEAT),
        note(t, "báo không cháy!", 730.0, 1385.0, 72.0, -2.0, c(5.94)),
        arrow(t, 850.0, 1320.0, 890.0, 1180.0, c(5.94)),
        note(t, "?", 860.0, 620.0, 250.0, 8.0, c(7.02)),
        note(t, "(đừng thử ở nhà)", 540.0, 1470.0, 44.0, 0.0, c(1.64)),
    ]
});

// ─── 2. Gas against induction ────────────────────────────────────────────
scene!(Gas, "s02_gas.wav", D2, CAP2, |t, ctx| {
    let ind = c(3.46);
    vec![
        title(t, "KHÁC BẾP GA", 5),
        rule(540.0, 380.0, 540.0, 1400.0),
        note(t, "bếp ga", 280.0, 460.0, 80.0, -2.0, 0.1),
        piece(ctx, t, "pot.png", 280.0, 905.0, 440.0, 0.0, 0.0, 6),
        glow(t, 280.0, 1026.0, 290.0, 130.0, c(2.38)),
        piece(ctx, t, "burner.png", 280.0, 1130.0, 460.0, 0.0, 0.0, 7),
        flames(t, 280.0, 1108.0, 210.0, 100.0, 7, c(0.72)),
        note_c(t, "lửa nóng trước", 280.0, 1310.0, 54.0, -2.0, c(0.72), HEAT),
        note(t, "rồi nồi mới nóng", 280.0, 1390.0, 54.0, -2.0, c(1.86)),
        arrow(t, 60.0, 1080.0, 85.0, 930.0, c(1.86)),
        note(t, "bếp từ", 800.0, 460.0, 80.0, 2.0, ind),
        piece(ctx, t, "hob.png", 800.0, 1085.0, 480.0, 0.0, ind, 8),
        piece(ctx, t, "pot.png", 800.0, 930.0, 440.0, 0.0, ind, 9),
        note(t, "không có lửa", 800.0, 1230.0, 54.0, 2.0, c(4.72)),
        note(t, "mặt bếp không tự nóng", 790.0, 1310.0, 40.0, 1.0, c(5.40)),
        glow(t, 800.0, 1051.0, 290.0, 120.0, c(7.40)),
        steam(t, 800.0, 775.0, 230.0, c(8.00)),
        note_c(t, "đáy nồi tự nóng!", 795.0, 1390.0, 53.0, 2.0, c(7.40), HEAT),
    ]
});

// ─── 3. The wires in a hair dryer ────────────────────────────────────────
scene!(Dryer, "s03_dryer.wav", D3, CAP3, |t, ctx| {
    let look = c(1.12);
    let run = t >= c(5.08);
    let heat = ease(t, c(7.24), 0.7);
    let pot = c(8.32);
    let wires = if t >= c(3.18) {
        let v: Vec<Svgr> = [(1020.0, 140.0), (1093.0, 180.0), (1167.0, 180.0), (1240.0, 140.0)]
            .iter()
            .enumerate()
            .map(|(i, (y, h))| wire(t, 290.0 - h, 290.0 + h, *y, heat, run, i as u32))
            .collect();
        fframes::svgr!(<g>{v}</g>)
    } else {
        empty()
    };
    let (_, o) = drop_in(t, look);
    let early = t < pot;
    vec![
        title(t, "TRONG MÁY SẤY TÓC", 10),
        piece(ctx, t, "dryer.png", 640.0, 640.0, 480.0, 0.0, 0.0, 11),
        if t >= look { fframes::svgr!(<circle cx="290" cy="1130" r="222" fill="#2B211A" stroke={CREAM} stroke-width="14" filter="url(#sh)" opacity={o} />) } else { empty() },
        arrow(t, 390.0, 590.0, 320.0, 890.0, look),
        wires,
        note(t, "dây kim loại", 290.0, 1425.0, 58.0, -2.0, c(3.18)),
        if early { note_c(t, "điện chạy qua", 790.0, 1040.0, 66.0, -2.0, c(5.08), BLUE) } else { empty() },
        if early { note(t, "dây cản điện lại", 790.0, 1150.0, 62.0, 1.0, c(5.88)) } else { empty() },
        if early { note_c(t, "nóng đỏ lên!", 790.0, 1270.0, 80.0, -2.0, c(7.24), HEAT) } else { empty() },
        piece(ctx, t, "pot.png", 790.0, 1160.0, 460.0, 0.0, pot, 12),
        glow(t, 790.0, 1286.0, 300.0, 130.0, c(9.20)),
        current(t, 790.0, 1255.0, 140.0, 20.0, 0.5, c(10.00)),
        note_c(t, "đáy nồi cũng thế", 780.0, 1425.0, 54.0, 2.0, c(9.20), HEAT),
    ]
});

// ─── 4. The coil under the glass ─────────────────────────────────────────
scene!(Coil, "s04_coil.wav", D4, CAP4, |t, ctx| {
    let flip = c(11.84);
    let turn = if t >= flip { (((t - flip) * 2.5) as i32 % 2) as f32 * 180.0 } else { 0.0 };
    vec![
        title(t, "ĐIỆN Ở ĐÂU RA?", 13),
        note_c(t, "điện trong đáy nồi ở đâu ra?", 540.0, 395.0, 68.0, -1.0, c(3.34), BLUE),
        note(t, "bếp: có cắm điện", 290.0, 540.0, 54.0, -2.0, 0.1),
        cord(t, c(0.50)),
        piece(ctx, t, "plug.png", 170.0, 640.0, 230.0, 0.0, 0.0, 14),
        note(t, "nồi: không có", 875.0, 610.0, 48.0, 1.0, c(1.92)),
        note(t, "dây điện", 875.0, 672.0, 48.0, 1.0, c(1.92)),
        arrow(t, 865.0, 720.0, 770.0, 780.0, c(1.92)),
        piece(ctx, t, "hob.png", 540.0, 1000.0, 860.0, 0.0, 0.0, 15),
        piece(ctx, t, "coil.png", 540.0, 1072.0, 560.0, 0.0, c(6.70), 16),
        piece(ctx, t, "pot.png", 540.0, 815.0, 430.0, 0.0, 0.0, 17),
        current(t, 540.0, 1072.0, 225.0, 62.0, 0.5, c(7.80)),
        field(t, &[400.0, 540.0, 680.0], 1050.0, 890.0, flip),
        note(t, "cuộn dây đồng", 270.0, 1245.0, 54.0, -3.0, c(6.70)),
        arrow(t, 225.0, 1190.0, 290.0, 1120.0, c(6.70)),
        piece(ctx, t, "magnet.png", 915.0, 1310.0, 170.0, turn, c(10.06), 18),
        note(t, "= nam châm", 650.0, 1300.0, 58.0, 1.0, c(10.06)),
        note(t, "đổi chiều liên tục", 380.0, 1385.0, 58.0, -1.0, flip),
        note_c(t, "mấy chục nghìn lần mỗi giây", 410.0, 1465.0, 50.0, -1.0, c(12.82), ARROW),
    ]
});

// ─── 5. Current inside the pot base, none in the paper ───────────────────
scene!(Eddy, "s05_eddy.wav", D5, CAP5, |t, ctx| {
    let paper = c(11.54);
    if t < paper {
        vec![
            title(t, "ĐIỆN TRONG ĐÁY NỒI", 19),
            piece(ctx, t, "hob.png", 540.0, 1190.0, 940.0, 0.0, 0.0, 20),
            piece(ctx, t, "coil.png", 540.0, 1268.0, 600.0, 0.0, 0.0, 21),
            piece(ctx, t, "pot.png", 540.0, 945.0, 640.0, 0.0, 0.0, 22),
            glow(t, 540.0, 1122.0, 420.0, 190.0, c(9.44)),
            field(t, &[290.0, 460.0, 620.0, 790.0], 1250.0, 1130.0, 0.0),
            current(t, 540.0, 1070.0, 195.0, 34.0, 0.45, c(4.28)),
            current(t, 540.0, 1070.0, 105.0, 15.0, 0.6, c(7.26)),
            note(t, "nam châm đổi chiều", 540.0, 1450.0, 58.0, -1.0, 0.2),
            note_c(t, "dòng điện chạy vòng vòng", 540.0, 420.0, 64.0, -2.0, c(4.28), BLUE),
            note_c(t, "bị cản lại nên nóng lên", 540.0, 515.0, 64.0, 1.0, c(8.74), HEAT),
            steam(t, 540.0, 745.0, 340.0, c(10.50)),
            note(t, "nước nóng", 865.0, 650.0, 60.0, 4.0, c(10.50)),
        ]
    } else {
        vec![
            title(9.0, "ĐIỆN TRONG ĐÁY NỒI", 19),
            piece(ctx, 9.0 + t, "pot.png", 540.0, 560.0, 460.0, 0.0, 0.0, 23),
            glow(t, 540.0, 688.0, 300.0, 130.0, 0.0),
            current(t, 540.0, 655.0, 140.0, 20.0, 0.5, 0.0),
            note_c(t, "kim loại: có dòng điện", 540.0, 800.0, 62.0, -1.0, 0.0, BLUE),
            rule(80.0, 860.0, 1000.0, 860.0),
            piece(ctx, t, "newspaper.png", 540.0, 980.0, 900.0, 0.0, paper, 24),
            note(t, "giấy: không phải kim loại", 540.0, 1140.0, 62.0, -1.0, c(11.96)),
            note_c(t, "không có dòng điện", 540.0, 1250.0, 66.0, 1.0, c(13.20), ARROW),
            note(t, "nên không tự nóng", 540.0, 1360.0, 74.0, -2.0, c(14.62)),
        ]
    }
});

// ─── 6. Which pots work ──────────────────────────────────────────────────
scene!(Pots, "s06_pots.wav", D6, CAP6, |t, ctx| {
    let test = c(14.80);
    if t < test {
        let clay = c(2.18);
        let easy = c(7.56);
        vec![
            title(t, "BẾP TỪ KÉN NỒI", 25),
            if t < clay { piece(ctx, t, "hob.png", 540.0, 960.0, 880.0, 0.0, 0.0, 49) } else { empty() },
            if t < clay { note(t, "nồi nào dùng được?", 540.0, 760.0, 88.0, -2.0, 0.2) } else { empty() },
            piece(ctx, t, "clay.png", 285.0, 470.0, 380.0, 0.0, c(2.18), 26),
            piece(ctx, t, "glass.png", 795.0, 470.0, 380.0, 0.0, c(2.76), 27),
            note_c(t, "điện không chạy qua: không nóng", 540.0, 640.0, 54.0, -1.0, c(3.18), ARROW),
            piece(ctx, t, "alu.png", 285.0, 790.0, 380.0, 0.0, c(5.68), 28),
            piece(ctx, t, "copper.png", 795.0, 790.0, 380.0, 0.0, c(6.42), 29),
            current(t, 285.0, 858.0, 110.0, 15.0, 1.5, easy),
            current(t, 795.0, 858.0, 110.0, 15.0, 1.5, easy),
            note(t, "điện chạy quá dễ: ít nóng", 540.0, 960.0, 56.0, 1.0, easy),
            piece(ctx, t, "iron.png", 540.0, 1140.0, 440.0, 0.0, c(11.40), 30),
            glow(t, 540.0, 1246.0, 270.0, 130.0, c(12.28)),
            current(t, 540.0, 1220.0, 120.0, 17.0, 0.4, c(12.28)),
            note_c(t, "sắt, thép hút nam châm: nóng!", 540.0, 1350.0, 60.0, -1.0, c(12.28), HEAT),
        ]
    } else {
        let snap = c(17.66);
        let y = 1230.0 - 214.0 * ease(t, snap, 0.2);
        vec![
            title(9.0, "BẾP TỪ KÉN NỒI", 25),
            piece(ctx, t, "iron.png", 540.0, 720.0, 640.0, 0.0, test, 31),
            piece(ctx, t, "magnet.png", 540.0, y, 260.0, 0.0, c(16.06), 32),
            note(t, "thử nam châm vào đáy nồi", 540.0, 460.0, 66.0, -2.0, c(16.06)),
            note_c(t, "hít chặt!", 855.0, 1040.0, 78.0, 5.0, snap, ARROW),
            note_c(t, "thường là dùng được", 540.0, 1400.0, 74.0, -2.0, c(18.62), BLUE),
        ]
    }
});

// ─── 7. Where the heat goes ──────────────────────────────────────────────
scene!(Heat, "s07_heat.wav", D7, CAP7, |t, ctx| {
    let ind = c(4.90);
    let out = c(1.10);
    vec![
        title(t, "NHIỆT ĐI ĐÂU?", 33),
        note(t, "bếp ga", 230.0, 420.0, 66.0, -2.0, 0.1),
        piece(ctx, t, "pot.png", 230.0, 585.0, 300.0, 0.0, 0.0, 34),
        piece(ctx, t, "burner.png", 230.0, 745.0, 320.0, 0.0, 0.0, 35),
        flames(t, 230.0, 728.0, 150.0, 75.0, 6, 0.1),
        arrow_c(t, 105.0, 690.0, 65.0, 600.0, out, HEAT),
        arrow_c(t, 355.0, 690.0, 400.0, 600.0, out, HEAT),
        note(t, "10 phần nhiệt", 715.0, 420.0, 60.0, 1.0, c(2.68)),
        tenths(t, 485.0, 570.0, 3.0, c(2.68), c(3.74)),
        note_c(t, "khoảng 3 phần vào đồ ăn", 718.0, 800.0, 46.0, -1.0, c(3.74), HEAT),
        rule(80.0, 860.0, 1000.0, 860.0),
        note(t, "bếp từ", 230.0, 950.0, 66.0, -2.0, ind),
        piece(ctx, t, "hob.png", 230.0, 1208.0, 340.0, 0.0, ind, 36),
        piece(ctx, t, "pot.png", 230.0, 1102.0, 300.0, 0.0, ind, 37),
        glow(t, 230.0, 1184.0, 195.0, 90.0, c(5.60)),
        tenths(t, 485.0, 1050.0, 8.5, ind, c(7.38)),
        note_c(t, "hơn 8 phần", 715.0, 1280.0, 64.0, -1.0, c(7.38), HEAT),
        note(t, "nấu nhanh hơn", 270.0, 1385.0, 54.0, -2.0, c(8.74)),
        note(t, "bếp đỡ nóng hơn", 785.0, 1385.0, 54.0, 2.0, c(9.82)),
        note(t, "Số liệu: ENERGY STAR", 540.0, 1465.0, 34.0, 0.0, c(3.74)),
    ]
});

// ─── 8. The cold stove of 1953 ───────────────────────────────────────────
scene!(IceCream, "s08_icecream.wav", D8, CAP8, |t, ctx| {
    // Period stoves and bus are generated stand-ins, hence the on-screen label.
    let cook = c(5.70);
    let later = c(12.78);
    let label = note(9.0, "(ảnh minh họa)", 890.0, 350.0, 36.0, 0.0, 0.0);
    if t < cook {
        let x = 540.0 + 900.0 * (1.0 - ease(t, 0.0, 0.9));
        vec![
            title(t, "KEM TRÊN BẾP", 38),
            label,
            note(t, "năm 1953", 260.0, 430.0, 92.0, -3.0, 0.0),
            piece(ctx, 9.0 + t, "bus.png", x, 640.0, 820.0, 0.0, 0.0, 39),
            note(t, "hãng xe General Motors", 540.0, 860.0, 66.0, -1.0, c(2.40)),
            piece(ctx, t, "stove53.png", 400.0, 1150.0, 380.0, 0.0, c(3.86), 40),
            note_c(t, "cái bếp lạ", 820.0, 1130.0, 78.0, 4.0, c(3.86), ARROW),
        ]
    } else if t < later {
        vec![
            title(9.0, "KEM TRÊN BẾP", 38),
            label,
            piece(ctx, 9.0 + t, "stove53.png", 540.0, 1130.0, 640.0, 0.0, 0.0, 40),
            piece(ctx, t, "egg.png", 390.0, 790.0, 380.0, 0.0, cook, 41),
            steam(t, 440.0, 700.0, 170.0, cook + 0.4),
            note_c(t, "trứng chín", 230.0, 480.0, 72.0, -4.0, cook, HEAT),
            piece(ctx, t, "ice.png", 730.0, 755.0, 165.0, 0.0, c(7.48), 42),
            note_c(t, "kem vẫn đông cứng", 790.0, 590.0, 48.0, 3.0, c(8.94), BLUE),
            piece(ctx, t, "women.png", 330.0, 1330.0, 560.0, 0.0, c(9.90), 43),
            stamp(t, "không bao giờ được bán", 620.0, 1060.0, 790.0, 64.0, -5.0, c(11.40)),
        ]
    } else {
        vec![
            title(9.0, "KEM TRÊN BẾP", 38),
            label,
            note(t, "gần 20 năm sau", 540.0, 480.0, 92.0, -2.0, later),
            piece(ctx, t, "stove70.png", 540.0, 910.0, 560.0, 0.0, later + 0.2, 44),
            note_c(t, "bếp từ bắt đầu được bán", 540.0, 1390.0, 68.0, -2.0, c(14.64), BLUE),
        ]
    }
});

// ─── 9. Summary and a warning ────────────────────────────────────────────
scene!(Outro, "s09_outro.wav", D9, CAP9, |t, ctx| {
    let done = c(4.56);
    let lift = ease(t, done, 0.6);
    let k = 1.0 - 0.22 * lift;
    let (px, py) = (540.0 - 210.0 * lift, 945.0 - 235.0 * lift);
    let touch = c(5.58);
    let burn = c(10.74);
    let hx = 1420.0 - 560.0 * ease(t, touch, 0.5) + 90.0 * ease(t, burn, 0.15);
    let conduct = c(9.20);
    let glass = ease(t, conduct, 0.7);
    let before = t < done;
    vec![
        title(t, "TÓM LẠI", 45),
        piece(ctx, t, "hob.png", 540.0, 1190.0, 940.0, 0.0, 0.0, 46),
        fframes::svgr!(<ellipse cx="540" cy="1126" rx="270" ry="26" fill="#FF5A1A" opacity={0.85 * glass} />),
        fframes::svgr!(<ellipse cx="540" cy="1126" rx="170" ry="15" fill="#FFB23D" opacity={0.85 * glass} />),
        piece(ctx, t, "pot.png", px, py, 640.0 * k, 0.0, 0.0, 47),
        glow(t, px, py + 177.0 * k, 420.0 * k, 190.0 * k, c(3.36)),
        if before { current(t, 540.0, 1070.0, 195.0, 34.0, 0.45, c(2.70)) } else { empty() },
        if before { note(t, "không đốt nóng cái nồi", 540.0, 470.0, 66.0, -2.0, c(1.20)) } else { empty() },
        if before { note_c(t, "nồi tự nóng lên!", 540.0, 1400.0, 84.0, -2.0, c(3.36), HEAT) } else { empty() },
        if t >= touch { piece(ctx, 9.0 + t, "hand.png", hx, 1020.0, 460.0, 0.0, 0.0, 48) } else { empty() },
        note_c(t, "khoan đã!", 830.0, 850.0, 74.0, 4.0, touch, ARROW),
        arrow_c(t, 320.0, 880.0, 420.0, 1095.0, conduct, HEAT),
        arrow_c(t, 430.0, 880.0, 530.0, 1095.0, conduct, HEAT),
        note(t, "mặt kính vẫn còn nóng", 540.0, 1390.0, 70.0, -2.0, c(7.10)),
        note_c(t, "bỏng!", 850.0, 660.0, 130.0, -6.0, burn, ARROW),
    ]
});
// ─── The video ───────────────────────────────────────────────────────────
pub struct FframesVidVideo<'a> {
    pub media: &'a FframesVidMedia,
    s1: Hook,
    s2: Gas,
    s3: Dryer,
    s4: Coil,
    s5: Eddy,
    s6: Pots,
    s7: Heat,
    s8: IceCream,
    s9: Outro,
}

impl<'a> FframesVidVideo<'a> {
    pub fn new(media: &'a FframesVidMedia, _title: &str) -> Self {
        Self { media, s1: Hook, s2: Gas, s3: Dryer, s4: Coil, s5: Eddy, s6: Pots, s7: Heat, s8: IceCream, s9: Outro }
    }
}

impl std::fmt::Debug for FframesVidVideo<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FframesVidVideo").finish()
    }
}

impl Video for FframesVidVideo<'_> {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;

    fn duration(&self) -> Duration<'_> {
        Duration::Auto
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::none()
    }

    fn define_scenes(&self) -> Scenes<'_> {
        Scenes::from(vec![
            &self.s1 as &dyn Scene,
            &self.s2,
            &self.s3,
            &self.s4,
            &self.s5,
            &self.s6,
            &self.s7,
            &self.s8,
            &self.s9,
        ])
    }

    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        // Channel logo on the right end of the title strip, clear of the longest title.
        let logo = ctx.get_image("logo.png").expect("media/logo.png").href();
        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" viewBox={format!("0 0 {WIDTH} {HEIGHT}")} width={WIDTH} height={HEIGHT}>
                {ctx.render_scenes(&frame)}
                <image href={logo} x="952" y="120" width="112" height="112" opacity="0.96" />
            </svg>
        )
    }
}
