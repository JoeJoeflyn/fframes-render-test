//! Mắt tuần lộc: Vox-style paper collage, 1080x1920 @ 30 fps.
//! Flow cutouts on kraft paper, stepped (10 fps) motion. Gold is always summer, blue is always winter.
//! lib.rs is generated from lib.rs.in by ../fill.py: cues are scene-local seconds = 0.15 s audio offset + Whisper t0
//! (apps/tech-short/timings/mat-tuan-loc-vox.json). Edit lib.rs.in, not lib.rs.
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
const GOLD: &str = "#B8770A";
const LIGHT: &str = "#FFD65A";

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
        "car.png" => (538.0, 460.0),
        "cat.png" => (351.0, 617.0),
        "door.png" => (199.0, 330.0),
        "eye_deer.png" => (492.0, 375.0),
        "eye_human.png" => (492.0, 371.0),
        "head.png" => (420.0, 625.0),
        "mirror.png" => (199.0, 330.0),
        "night.jpg" | "summer.jpg" => (1228.0, 712.0),
        "reindeer.png" => (515.0, 528.0),
        "rope.png" => (359.0, 74.0),
        "sleigh.png" => (602.0, 368.0),
        "torch.png" => (360.0, 199.0),
        "wolf.png" | "wolf_dark.png" => (608.0, 390.0),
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
    piece_with(ctx, t, name, x, y, w, rot, at, seed, empty())
}

/// Same, with something drawn on top in the photo's own pixel coordinates (an eye's shine).
fn piece_with<'a>(
    ctx: &FFramesContext<'a, '_>, t: f32, name: &'static str, x: f32, y: f32, w: f32, rot: f32,
    at: f32, seed: u32, top: Svgr<'a>,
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
    let k = format!("scale({})", w / iw);
    fframes::svgr!(
        <g transform={tr} opacity={o}>
            <image href={img.href()} width={w} height={h} filter="url(#sh)" />
            <g transform={k}>{top}</g>
        </g>
    )
}

/// Paper texture plus the shared filters and gradients.
fn backdrop<'a>(ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let paper = ctx.get_image("paper.jpg").expect("media/paper.jpg").href();
    fframes::svgr!(
        <g>
            <defs>
                <filter id="sh" x="-20%" y="-20%" width="140%" height="160%">
                    <feDropShadow dx="0" dy="12" stdDeviation="9" flood-color="#5a3a1a" flood-opacity="0.42" />
                </filter>
                <filter id="blur" x="-20%" y="-20%" width="140%" height="140%">
                    <feGaussianBlur stdDeviation="11" />
                </filter>
                <radialGradient id="goldeye">
                    <stop offset="0" stop-color="#FFF6C4" />
                    <stop offset="0.45" stop-color="#FFD03E" />
                    <stop offset="1" stop-color="#C77A08" />
                </radialGradient>
                <radialGradient id="blueeye">
                    <stop offset="0" stop-color="#D6F0FF" />
                    <stop offset="0.45" stop-color="#3F9BF0" />
                    <stop offset="1" stop-color="#0B3E96" />
                </radialGradient>
                <radialGradient id="goldhalo">
                    <stop offset="0.35" stop-color="#FFD03E" stop-opacity="0.75" />
                    <stop offset="1" stop-color="#FFD03E" stop-opacity="0" />
                </radialGradient>
                <radialGradient id="bluehalo">
                    <stop offset="0.35" stop-color="#4FA8FF" stop-opacity="0.75" />
                    <stop offset="1" stop-color="#4FA8FF" stop-opacity="0" />
                </radialGradient>
            </defs>
            <rect width={WIDTH} height={HEIGHT} fill="#d9b98a" />
            <image href={paper} width={WIDTH} height={HEIGHT} preserveAspectRatio="xMidYMid slice" />
        </g>
    )
}

/// Light coming back out of a pupil. Gold is always summer, blue is always winter.
fn shine<'a>(x: f32, y: f32, rx: f32, ry: f32, gold: f32, blue: f32) -> Svgr<'a> {
    fframes::svgr!(
        <g>
            <g opacity={gold}>
                <ellipse cx={x} cy={y} rx={rx * 1.9} ry={ry * 1.9} fill="url(#goldhalo)" />
                <ellipse cx={x} cy={y} rx={rx} ry={ry} fill="url(#goldeye)" />
            </g>
            <g opacity={blue}>
                <ellipse cx={x} cy={y} rx={rx * 1.9} ry={ry * 1.9} fill="url(#bluehalo)" />
                <ellipse cx={x} cy={y} rx={rx} ry={ry} fill="url(#blueeye)" />
            </g>
        </g>
    )
}

/// Close-up reindeer eye; pupil centre measured on eye_deer.png.
fn deer_eye<'a>(ctx: &FFramesContext<'a, '_>, t: f32, x: f32, y: f32, w: f32, at: f32, seed: u32, gold: f32, blue: f32) -> Svgr<'a> {
    piece_with(ctx, t, "eye_deer.png", x, y, w, 0.0, at, seed, shine(236.0, 191.0, 50.0, 46.0, gold, blue))
}

/// Mirror image of a layer about the vertical line at `x`.
fn flipped<'a>(x: f32, s: Svgr<'a>) -> Svgr<'a> {
    fframes::svgr!(<g transform={format!("translate({} 0) scale(-1 1)", 2.0 * x)}>{s}</g>)
}

/// Translucent light cone, flickering on in 0.15 s.
fn beam<'a>(t: f32, pts: &'static str, at: f32, until: f32) -> Svgr<'a> {
    if t < at || t >= until {
        return empty();
    }
    fframes::svgr!(<polygon points={pts} fill="#FFF7D6" opacity={0.5 * ease(t, at, 0.15)} />)
}

/// Light ray drawn along `pts` over `dur` seconds, arrowhead when it lands.
fn ray<'a>(t: f32, pts: &[(f32, f32)], at: f32, dur: f32, color: &'static str) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let len = |a: (f32, f32), b: (f32, f32)| ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    let total: f32 = pts.windows(2).map(|w| len(w[0], w[1])).sum();
    let p = ((t - at) / dur).clamp(0.0, 1.0);
    let mut left = total * p;
    let mut d = format!("M{},{}", pts[0].0, pts[0].1);
    let (mut end, mut ang) = (pts[0], 0.0_f32);
    for w in pts.windows(2) {
        let l = len(w[0], w[1]);
        let f = (left / l).clamp(0.0, 1.0);
        if f <= 0.0 {
            break;
        }
        end = (w[0].0 + (w[1].0 - w[0].0) * f, w[0].1 + (w[1].1 - w[0].1) * f);
        ang = (w[1].1 - w[0].1).atan2(w[1].0 - w[0].0);
        d.push_str(&format!(" L{},{}", end.0, end.1));
        left -= l;
    }
    let tip = |k: f32, a: f32| format!("{},{}", end.0 + k * (ang + a).cos(), end.1 + k * (ang + a).sin());
    let head = format!("{} {} {}", tip(20.0, 0.0), tip(34.0, 2.5), tip(34.0, -2.5));
    fframes::svgr!(
        <g>
            <path d={d.clone()} fill="none" stroke={INK} stroke-width="22" stroke-linecap="round" stroke-linejoin="round" />
            <path d={d} fill="none" stroke={color} stroke-width="13" stroke-linecap="round" stroke-linejoin="round" />
            <polygon points={head} fill={color} stroke={INK} stroke-width="5" stroke-linejoin="round" />
        </g>
    )
}

/// Paper section through an eye, front on the left, mirror layer at the back.
#[derive(Clone, Copy)]
struct Side {
    x: f32,
    y: f32,
    r: f32,
    open: f32,  // pupil, 0 small .. 1 wide
    blue: f32,  // mirror layer, 0 gold .. 1 blue
    swell: f32, // pressure
    block: f32, // drain closed
    water: f32, // trapped water
    layer: f32, // opacity of the mirror layer
}

const SIDE: Side = Side { x: 540.0, y: 870.0, r: 300.0, open: 0.4, blue: 0.0, swell: 0.0, block: 0.0, water: 0.0, layer: 1.0 };

fn lerp_hex(a: (f32, f32, f32), b: (f32, f32, f32), p: f32) -> String {
    let m = |a: f32, b: f32| (a + (b - a) * p) as u8;
    format!("#{:02x}{:02x}{:02x}", m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

fn eye_side<'a>(t: f32, s: Side) -> Svgr<'a> {
    let (x, y) = (s.x, s.y);
    let r = s.r * (1.0 + 0.07 * s.swell);
    let (cx, cy) = (0.788 * r, 0.616 * r); // corner between white and clear front
    let ball = format!("M{},{} A{r},{r} 0 1 1 {},{} Q{},{y} {},{} Z", x - cx, y - cy, x - cx, y + cy, x - 1.42 * r, x - cx, y - cy);
    let a = 50.0_f32.to_radians();
    let m = 0.89 * r;
    let mirror = format!("M{},{} A{m},{m} 0 0 1 {},{}", x + m * a.cos(), y - m * a.sin(), x + m * a.cos(), y + m * a.sin());
    let color = lerp_hex((240.0, 176.0, 32.0), (47.0, 128.0, 224.0), s.blue);
    let gap = r * (0.10 + 0.32 * s.open);
    let iw = r * (0.09 + 0.08 * s.open);
    let half = |k: f32| {
        // iris leaf, then the drain at its root (k = -1 top, 1 bottom)
        let leaf = format!("M{},{} L{},{}", x - cx + 0.05 * r, y + k * (cy - 0.05 * r), x - 0.80 * r, y + k * gap);
        let (dx, dy) = (x - cx, y + k * cy);
        let tube = format!("M{dx},{dy} L{},{}", dx - 0.17 * r, dy + k * 0.17 * r);
        let drops: Vec<Svgr> = (0..3)
            .map(|i| {
                let u = (t * 0.9 + i as f32 / 3.0).fract();
                let o = (1.0 - s.block) * (1.0 - u * u);
                fframes::svgr!(<circle cx={dx - (0.10 + 0.42 * u) * r} cy={dy + k * (0.10 + 0.42 * u) * r} r={0.036 * r} fill="#3F9BF0" stroke={CREAM} stroke-width="4" opacity={o} />)
            })
            .collect();
        let (qx, qy, q) = (dx - 0.13 * r, dy + k * 0.13 * r, 0.12 * r * s.block);
        let cross = format!("M{},{} L{},{} M{},{} L{},{}", qx - q, qy - q, qx + q, qy + q, qx - q, qy + q, qx + q, qy - q);
        fframes::svgr!(
            <g>
                <path d={tube.clone()} fill="none" stroke={CREAM} stroke-width={0.15 * r} stroke-linecap="round" />
                <path d={tube} fill="none" stroke="#7FB9E6" stroke-width={0.08 * r} stroke-linecap="round" />
                {drops}
                <path d={leaf.clone()} fill="none" stroke={CREAM} stroke-width={iw + 14.0} stroke-linecap="round" />
                <path d={leaf} fill="none" stroke="#7A4A22" stroke-width={iw} stroke-linecap="round" />
                <path d={cross} fill="none" stroke={ARROW} stroke-width={0.055 * r} stroke-linecap="round" opacity={s.block} />
            </g>
        )
    };
    let trapped: Vec<Svgr> = (0..34)
        .map(|i| {
            let (u, v) = (hash(i, 91), hash(i, 17));
            let (rad, ang) = (0.74 * r * u.sqrt(), std::f32::consts::TAU * v);
            let jig = 5.0 * (t * 9.0 + i as f32).sin() * s.swell;
            let o = ((s.water * 34.0 - i as f32).clamp(0.0, 1.0)) * 0.85;
            fframes::svgr!(<circle cx={x - 0.04 * r + rad * ang.cos() + jig} cy={y + rad * ang.sin()} r={0.036 * r} fill="#3F9BF0" stroke={CREAM} stroke-width="4" opacity={o} />)
        })
        .collect();
    fframes::svgr!(
        <g>
            <path d={ball.clone()} fill="#EEF1E8" stroke={CREAM} stroke-width="26" stroke-linejoin="round" filter="url(#sh)" />
            <path d={ball.clone()} fill="#8CC4EE" opacity={0.18 + 0.30 * s.water} />
            <path d={ball} fill="none" stroke={INK} stroke-width="6" stroke-linejoin="round" />
            <g opacity={s.layer}>
                <path d={mirror.clone()} fill="none" stroke={INK} stroke-width={0.15 * r + 10.0} stroke-linecap="round" />
                <path d={mirror} fill="none" stroke={color} stroke-width={0.15 * r} stroke-linecap="round" />
            </g>
            <ellipse cx={x - 0.56 * r} cy={y} rx={0.13 * r} ry={0.34 * r} fill="#FFFFFF" stroke={INK} stroke-width="4" opacity="0.55" />
            {half(-1.0)}
            {half(1.0)}
            {trapped}
        </g>
    )
}

/// Dark paper card for night-time pieces.
fn card<'a>(x: f32, y: f32, w: f32, h: f32, fill: &'static str) -> Svgr<'a> {
    fframes::svgr!(<rect x={x - w / 2.0} y={y - h / 2.0} width={w} height={h} rx="8" fill={fill} stroke={CREAM} stroke-width="14" filter="url(#sh)" />)
}

/// Month card.
fn month<'a>(t: f32, n: &'static str, x: f32, y: f32, rot: f32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let (e, o) = drop_in(t, at);
    let tr = format!("translate({x} {}) rotate({rot})", y - 160.0 * (1.0 - e));
    fframes::svgr!(
        <g transform={tr} opacity={o}>
            <rect x="-72" y="-92" width="144" height="184" rx="8" fill={CREAM} filter="url(#sh)" />
            <rect x="-72" y="-92" width="144" height="56" rx="8" fill={RED} />
            <text x="0" y="-50" font-family={TITLE} font-size="36" font-weight="700" fill={CREAM} text-anchor="middle">{"tháng"}</text>
            <text x="0" y="66" font-family={TITLE} font-size="96" font-weight="700" fill={INK} text-anchor="middle">{n}</text>
        </g>
    )
}

/// `n` equal dots in rows of 40, filling up as `p` goes to 1.
fn dots<'a>(x: f32, y: f32, n: usize, p: f32, step: f32, size: f32, color: &'static str) -> Svgr<'a> {
    let mut d = String::new();
    for i in 0..((n as f32 * p) as usize).min(n) {
        d.push_str(&format!("M{},{}h0.1", x + (i % 40) as f32 * step, y + (i / 40) as f32 * step));
    }
    if d.is_empty() {
        return empty();
    }
    fframes::svgr!(<path d={d} fill="none" stroke={color} stroke-width={size} stroke-linecap="round" />)
}

/// Light spreading inside the eye instead of leaving it, clipped to the ball.
fn scatter<'a>(t: f32, s: Side, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let v: Vec<Svgr> = (0..60)
        .map(|i| {
            let u = (hash(i, 5) + (t - at) * 0.55).fract();
            let ang = std::f32::consts::PI * (0.62 + 0.76 * hash(i, 9));
            let (px, py) = (s.x + 0.72 * s.r + 1.35 * s.r * u * ang.cos(), s.y + 1.35 * s.r * u * ang.sin());
            let inside = ((px - s.x).powi(2) + (py - s.y).powi(2)).sqrt() < 0.80 * s.r;
            let o = if inside { ease(t, at, 0.4) } else { 0.0 };
            fframes::svgr!(<circle cx={px} cy={py} r="10" fill={LIGHT} stroke={INK} stroke-width="3" opacity={o} />)
        })
        .collect();
    fframes::svgr!(<g>{v}</g>)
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
const D1: f32 = 10.10 + VO + TAIL;
const D2: f32 = 17.35 + VO + TAIL;
const D3: f32 = 12.91 + VO + TAIL;
const D4: f32 = 8.08 + VO + TAIL;
const D5: f32 = 9.84 + VO + TAIL;
const D6: f32 = 11.23 + VO + TAIL;
const D7: f32 = 16.59 + VO + TAIL;
const D8: f32 = 10.24 + VO + TAIL;

const CAP1: &[(f32, &str)] = &[
    (0.00, "Con tuần lộc kéo xe cho ông già Noel có một chuyện lạ mà có thật."),
    (3.08, "Mùa hè, rọi đèn vào thì mắt nó ánh lên màu vàng."),
    (6.10, "Tới mùa đông, cũng con mắt đó lại ánh lên màu xanh."),
    (8.60, "Vì sao mắt nó đổi màu được?"),
];
const CAP2: &[(f32, &str)] = &[
    (0.00, "Bạn để ý con mèo buổi tối."),
    (1.80, "Đèn xe rọi trúng là hai con mắt nó sáng rực lên."),
    (4.50, "Đó là vì ở đáy mắt mèo có một lớp giống như tấm gương."),
    (7.52, "Ánh sáng đi vào, mắt chưa bắt hết thì tấm gương hắt lại cho mắt bắt thêm lần nữa."),
    (11.84, "Nhờ vậy mèo nhìn trong tối tốt hơn mình."),
    (13.72, "Tuần lộc cũng có tấm gương đó, và thứ đổi màu chính là tấm gương."),
];
const CAP3: &[(f32, &str)] = &[
    (0.00, "Nhưng sao nó phải đổi?"),
    (1.30, "Tuần lộc sống ở gần Bắc Cực."),
    (2.86, "Mùa hè ở đó có nắng suốt ngày đêm,"),
    (4.90, "còn mùa đông thì có nơi nhiều tuần liền mặt trời không mọc."),
    (7.74, "Trong cảnh tối mờ mờ đó, chó sói vẫn đi săn."),
    (10.60, "Con tuần lộc nào không nhìn thấy sói thì khó mà sống nổi."),
];
const CAP4: &[(f32, &str)] = &[
    (0.00, "Khi bạn bước vào phòng tối, con ngươi của bạn mở to ra để đón thêm ánh sáng."),
    (4.50, "Mắt tuần lộc cũng vậy, có điều nó phải mở to như thế suốt mấy tháng trời."),
];
const CAP5: &[(f32, &str)] = &[
    (0.00, "Các nhà khoa học cho rằng chính chuyện này làm mắt đổi màu."),
    (2.90, "Con ngươi mở to quá lâu thì chèn vào đường thoát nước của mắt."),
    (5.88, "Nước trong mắt không thoát ra được, nên mắt căng lên và ép vào tấm gương ở phía sau."),
];
const CAP6: &[(f32, &str)] = &[
    (0.00, "Tấm gương đó làm từ rất nhiều sợi nhỏ xếp cạnh nhau."),
    (2.84, "Lúc các sợi nằm thưa, nó hắt ra màu vàng."),
    (5.18, "Bị ép lại sát nhau, nó hắt ra màu xanh."),
    (7.60, "Không có chút màu nhuộm nào ở đây cả, chỉ là các sợi nằm gần nhau hơn thôi."),
];
const CAP7: &[(f32, &str)] = &[
    (0.00, "Khi gương chuyển sang xanh, ánh sáng ít dội thẳng ra ngoài hơn, mà tản ra bên trong mắt,"),
    (4.70, "nên mắt bắt được nhiều hơn."),
    (6.28, "Người ta đo thử thì thấy mắt mùa đông nhạy với ánh sáng hơn mắt mùa hè khoảng 1.000 lần."),
    (10.26, "Bù lại, nó nhìn hơi nhòe."),
    (12.12, "Nhưng trong bóng tối,"),
    (13.28, "thấy được một cái bóng đang tới gần thì quan trọng hơn là nhìn cho rõ nét."),
];
const CAP8: &[(f32, &str)] = &[
    (0.00, "Sang xuân, mặt trời trở lại, con ngươi thu nhỏ, nước trong mắt thoát ra,"),
    (3.70, "và tấm gương lại thành màu vàng."),
    (5.72, "Năm nào cũng vậy."),
    (6.94, "Trong các loài thú, tới giờ người ta mới chỉ thấy tuần lộc làm được chuyện này."),
];

// ─── 1. The same eye, gold in summer and blue in winter ──────────────────
scene!(Hook, "s01_hook.wav", D1, CAP1, |t, ctx| {
    let summer = c(3.08);
    let gold = c(4.94);
    let winter = c(6.10);
    let blue = c(7.60);
    let ask = c(8.60);
    let trot = 30.0 * (t / D1) + 5.0 * (t * 7.0).sin();
    let dy = 200.0 * (1.0 - ease(t, summer - 0.15, 0.35)) - 30.0;
    let torch = |lit: bool| fframes::svgr!(
        <g>
            {if lit { beam(t, "495,1262 214,1030 262,955 342,1000", 0.0, 99.0) } else { empty() }}
            {piece(ctx, 9.0 + t, "torch.png", 600.0, 1360.0, 330.0, 50.0, 0.0, 5)}
        </g>
    );
    vec![
        title(t, "MẮT ĐỔI MÀU?", 1),
        fframes::svgr!(<line x1={500.0 + trot} y1={600.0 + dy} x2={760.0 + trot} y2={560.0 + dy} stroke="#8E2A20" stroke-width="9" stroke-linecap="round" />),
        piece(ctx, t, "sleigh.png", 275.0 + trot, 610.0 + dy, 470.0, 0.0, 0.0, 2),
        piece(ctx, t, "reindeer.png", 770.0 + trot, 555.0 + dy, 400.0, 0.0, 0.0, 3),
        if t < summer { note(t, "chuyện lạ mà có thật", 540.0, 1200.0, 92.0, -2.0, 0.3) } else { empty() },
        deer_eye(ctx, t, 285.0, 1010.0, 470.0, summer, 6, ease(t, gold, 0.2), 0.0),
        note_c(t, "mùa hè", 285.0, 822.0, 70.0, -3.0, summer, GOLD),
        deer_eye(ctx, t, 795.0, 1010.0, 470.0, winter, 7, 0.0, ease(t, blue, 0.2)),
        note_c(t, "mùa đông", 795.0, 822.0, 70.0, 3.0, winter, BLUE),
        if t < summer + 0.2 || t >= ask { empty() } else if t < winter { torch(t >= gold) } else { flipped(540.0, torch(t >= blue)) },
        note_c(t, "cùng một con mắt", 540.0, 1330.0, 72.0, -1.0, ask, INK),
        note_c(t, "?", 540.0, 1120.0, 330.0, 6.0, ask, ARROW),
    ]
});

// ─── 2. The mirror at the back of the eye ────────────────────────────────
scene!(Mirror, "s02_mirror.wav", D2, CAP2, |t, ctx| {
    let car = c(1.80);
    let lit = c(3.34);
    let inside = c(4.50);
    let deer = c(13.72);
    if t < inside {
        let eyes = ease(t, lit, 0.12);
        let cat = fframes::svgr!(<g>{shine(134.0, 135.0, 13.0, 13.0, eyes, 0.0)}{shine(212.7, 135.0, 13.0, 13.0, eyes, 0.0)}</g>);
        vec![
            title(t, "MẮT MÈO BUỔI TỐI", 10),
            card(540.0, 890.0, 980.0, 1060.0, "#1B2438"),
            note_c(t, "buổi tối", 230.0, 470.0, 72.0, -3.0, 0.1, CREAM),
            piece(ctx, t, "car.png", 280.0, 1080.0, 420.0, 0.0, car, 11),
            beam(t, "427,1102 640,640 860,790", car + 0.25, 99.0),
            piece_with(ctx, t, "cat.png", 760.0, 890.0, 370.0, 0.0, 0.0, 12, cat),
            note_c(t, "sáng rực!", 740.0, 480.0, 86.0, 3.0, lit, LIGHT),
        ]
    } else if t < deer {
        let back = c(6.62);
        let go = c(7.52);
        let bounce = c(9.72);
        let night = c(11.84);
        let s = Side { x: 570.0, y: 800.0, layer: 0.0, ..SIDE };
        vec![
            title(9.0, "TẤM GƯƠNG TRONG MẮT", 10),
            note(t, "cắt ngang con mắt", 420.0, 410.0, 60.0, -2.0, inside),
            eye_side(t, s),
            note(t, "đáy mắt", 905.0, 1100.0, 56.0, 3.0, c(5.13)),
            arrow(t, 905.0, 1040.0, 870.0, 945.0, c(5.13)),
            piece(ctx, t, "mirror.png", 770.0, 850.0, 185.0, 0.0, back, 13),
            ray(t, &[(50.0, 700.0), (340.0, 780.0), (752.0, 790.0)], go, 0.9, LIGHT),
            ray(t, &[(752.0, 830.0), (430.0, 960.0)], bounce, 0.5, LIGHT),
            note(t, "lần 1", 150.0, 650.0, 60.0, 8.0, go + 0.3),
            note(t, "lần 2", 560.0, 1025.0, 60.0, -14.0, bounce + 0.3),
            note(t, "mắt bắt sáng được hai lần", 540.0, 1215.0, 70.0, -1.0, c(10.68)),
            piece(ctx, t, "cat.png", 165.0, 1375.0, 115.0, 0.0, night, 14),
            note(t, "nhìn trong tối tốt hơn mình", 620.0, 1395.0, 58.0, -1.0, night + 0.3),
        ]
    } else {
        let turn = c(15.90);
        let b = ease(t, turn + 0.3, 0.8);
        let eyes = fframes::svgr!(<g>{shine(163.0, 351.0, 9.0, 9.0, 1.0 - b, b)}{shine(273.0, 350.0, 9.0, 9.0, 1.0 - b, b)}</g>);
        let s = Side { x: 800.0, y: 820.0, r: 195.0, blue: b, ..SIDE };
        vec![
            title(9.0, "TẤM GƯƠNG TRONG MẮT", 10),
            note(t, "tuần lộc cũng có", 540.0, 410.0, 76.0, -2.0, deer),
            piece_with(ctx, t, "head.png", 300.0, 860.0, 480.0, 0.0, deer, 15, eyes),
            eye_side(t, s),
            arrow(t, 930.0, 1130.0, 965.0, 960.0, c(14.60)),
            note(t, "tấm gương", 850.0, 1190.0, 62.0, -2.0, c(14.60)),
            note_c(t, "thứ đổi màu là tấm gương!", 540.0, 1370.0, 68.0, -1.0, turn, ARROW),
        ]
    }
});

// ─── 3. Weeks without a sunrise, and a wolf ──────────────────────────────
scene!(Dark, "s03_dark.wav", D3, CAP3, |t, ctx| {
    let summer = c(2.86);
    let winter = c(5.00);
    let dim = c(7.74);
    if t < dim {
        vec![
            title(t, "Ở GẦN BẮC CỰC", 20),
            if t < summer { piece(ctx, t, "reindeer.png", 540.0, 850.0, 620.0, 0.0, 0.0, 21) } else { empty() },
            if t < summer { note(t, "sao phải đổi màu?", 540.0, 1300.0, 88.0, -2.0, 0.2) } else { empty() },
            piece(ctx, t, "summer.jpg", 540.0, 580.0, 780.0, -2.0, summer, 22),
            note_c(t, "mùa hè: nắng suốt ngày đêm", 540.0, 880.0, 66.0, -1.0, c(3.70), GOLD),
            piece(ctx, t, "night.jpg", 540.0, 1150.0, 780.0, 2.0, winter, 23),
            note_c(t, "mùa đông: nhiều tuần không có nắng", 540.0, 1455.0, 52.0, -1.0, c(5.90), BLUE),
        ]
    } else {
        let hunt = c(9.16);
        let near = ease(t, hunt, 4.0);
        vec![
            title(9.0, "Ở GẦN BẮC CỰC", 20),
            piece(ctx, 9.0 + t, "night.jpg", 540.0, 830.0, 1000.0, 0.0, 0.0, 24),
            piece(ctx, t, "reindeer.png", 265.0, 880.0, 370.0, 0.0, dim, 25),
            if t >= hunt { piece(ctx, 9.0 + t, "wolf.png", 1080.0 - 300.0 * near, 960.0, 430.0, 0.0, 0.0, 26) } else { empty() },
            note(t, "chó sói vẫn đi săn", 540.0, 1290.0, 82.0, -2.0, hunt),
            note_c(t, "không thấy sói thì khó sống", 540.0, 1410.0, 66.0, 1.0, c(11.30), ARROW),
        ]
    }
});

// ─── 4. Pupils wide open for months ──────────────────────────────────────
scene!(Pupil, "s04_pupil.wav", D4, CAP4, |t, ctx| {
    let grow = c(2.02);
    let deer = c(4.50);
    let months = c(7.12);
    let p = ease(t, grow, 0.7);
    let pupil = fframes::svgr!(<circle cx="238.5" cy="184.5" r={23.0 + 33.0 * p} fill="#0A0706" />);
    let q = ease(t, c(6.22), 0.7);
    let ring = fframes::svgr!(<ellipse cx="236" cy="191" rx={26.0 + 38.0 * q} ry={23.0 + 35.0 * q} fill="#05070C" stroke={CREAM} stroke-width="5" stroke-dasharray="12 8" />);
    vec![
        title(t, "CON NGƯƠI MỞ TO", 30),
        piece(ctx, t, "door.png", 195.0, 610.0, 250.0, 0.0, 0.0, 31),
        note(t, "phòng tối", 200.0, 875.0, 56.0, -2.0, c(0.64)),
        piece_with(ctx, t, "eye_human.png", 690.0, 600.0, 640.0, 0.0, 0.0, 32, pupil),
        note(t, "mắt người: mở to ra", 690.0, 900.0, 62.0, -1.0, grow),
        rule(80.0, 950.0, 1000.0, 950.0),
        piece_with(ctx, t, "eye_deer.png", 300.0, 1195.0, 500.0, 0.0, deer, 33, ring),
        note(t, "mắt tuần lộc", 300.0, 1455.0, 60.0, -2.0, deer),
        month(t, "11", 635.0, 1160.0, -5.0, months),
        month(t, "12", 790.0, 1150.0, 2.0, months + 0.25),
        month(t, "1", 943.0, 1165.0, 6.0, months + 0.5),
        note_c(t, "suốt mấy tháng trời", 795.0, 1370.0, 44.0, -2.0, months + 0.3, ARROW),
    ]
});

// ─── 5. The drain closes and the eye swells ──────────────────────────────
scene!(Pressure, "s05_pressure.wav", D5, CAP5, |t, _ctx| {
    let wide = c(2.90);
    let shut = c(4.28);
    let stuck = c(5.88);
    let swell = c(7.92);
    let push = c(8.50);
    let s = Side {
        x: 570.0,
        y: 850.0,
        r: 320.0,
        open: 0.1 + 0.9 * ease(t, wide + 0.3, 1.2),
        block: ease(t, shut, 0.3),
        water: 0.12 + 0.88 * ease(t, stuck, 1.4),
        swell: ease(t, swell, 0.5),
        blue: ease(t, push + 0.4, 0.9),
        ..SIDE
    };
    let go = |k: f32| ray(t, &[(640.0, 850.0 + 60.0 * k), (800.0, 850.0 + 130.0 * k)], push, 0.35, "#3F9BF0");
    vec![
        title(t, "NƯỚC KẸT TRONG MẮT", 40),
        if t < shut { note(t, "các nhà khoa học cho rằng...", 540.0, 410.0, 60.0, -1.0, 0.1) } else { empty() },
        eye_side(t, s),
        if t < stuck { note(t, "con ngươi mở to quá lâu", 540.0, 1300.0, 70.0, -1.0, wide) } else { empty() },
        note_c(t, "đường thoát nước bị chèn", 450.0, 410.0, 62.0, -1.0, shut, ARROW),
        arrow(t, 250.0, 440.0, 262.0, 540.0, shut),
        note_c(t, "nước kẹt lại", 300.0, 1300.0, 74.0, -2.0, stuck, BLUE),
        note_c(t, "mắt căng lên", 300.0, 1410.0, 74.0, -2.0, swell, ARROW),
        go(-1.0),
        go(0.0),
        go(1.0),
        note(t, "ép vào", 810.0, 1310.0, 74.0, -1.0, push),
        note(t, "tấm gương", 810.0, 1405.0, 74.0, -1.0, push + 0.15),
        arrow(t, 880.0, 1230.0, 868.0, 1035.0, push + 0.3),
    ]
});

// ─── 6. Fibres apart, fibres together ────────────────────────────────────
scene!(Fibres, "s06_fibres.wav", D6, CAP6, |t, ctx| {
    let gold = c(3.96);
    let press = c(5.18);
    let blue = c(6.30);
    let dye = c(7.60);
    let p = ease(t, press, 0.6);
    let gap = 132.0 - 68.0 * p;
    let squeezed = t >= press;
    let ropes: Vec<Svgr> = (0..7)
        .map(|i| piece(ctx, t, "rope.png", 350.0, 890.0 + (i as f32 - 3.0) * gap, 540.0, 0.0, 0.12 * i as f32, 50 + i as u32))
        .collect();
    let (top, bottom) = (890.0 - 3.0 * gap - 70.0, 890.0 + 3.0 * gap + 70.0);
    let light_in = |at: f32| ray(t, &[(1010.0, 520.0), (640.0, 850.0)], at, 0.35, "#FFFDF0");
    vec![
        title(t, "SỢI THƯA, SỢI SÁT", 41),
        fframes::svgr!(<g>{ropes}</g>),
        note(t, "sợi trong tấm gương", 775.0, 430.0, 48.0, 1.0, 0.8),
        if !squeezed { note(t, "nằm thưa", 885.0, 908.0, 62.0, 0.0, c(3.32)) } else { empty() },
        if !squeezed { light_in(gold - 0.3) } else { light_in(blue - 0.3) },
        if !squeezed { ray(t, &[(640.0, 920.0), (1000.0, 1230.0)], gold + 0.05, 0.4, "#FFC21F") } else { empty() },
        if !squeezed { note_c(t, "màu vàng", 840.0, 1330.0, 78.0, -2.0, gold + 0.2, GOLD) } else { empty() },
        arrow(t, 350.0, 390.0, 350.0, top, press),
        arrow(t, 350.0, 1350.0, 350.0, bottom, press),
        note(t, "ép sát lại", 885.0, 908.0, 62.0, 0.0, press),
        ray(t, &[(640.0, 920.0), (1000.0, 1230.0)], blue + 0.05, 0.4, "#3F9BF0"),
        note_c(t, "màu xanh", 840.0, 1330.0, 78.0, -2.0, blue + 0.2, BLUE),
        stamp(t, "không có màu nhuộm", 540.0, 1450.0, 760.0, 70.0, -1.0, dye),
    ]
});

// ─── 7. A thousand times more sensitive, but blurry ──────────────────────
scene!(Sensitive, "s07_sensitive.wav", D7, CAP7, |t, ctx| {
    let measure = c(6.28);
    let blurry = c(10.26);
    if t < measure {
        let spread = c(3.46);
        let s = Side { x: 570.0, y: 830.0, r: 320.0, open: 1.0, blue: 1.0, block: 1.0, ..SIDE };
        vec![
            title(t, "NHẠY HƠN 1.000 LẦN", 60),
            eye_side(t, s),
            ray(t, &[(40.0, 790.0), (820.0, 830.0)], 0.4, 0.7, LIGHT),
            scatter(t, s, spread),
            note(t, "ít dội ra ngoài hơn", 420.0, 410.0, 66.0, -2.0, c(1.74)),
            note(t, "ánh sáng tản ra trong mắt", 540.0, 1270.0, 72.0, -1.0, spread),
            note_c(t, "mắt bắt được nhiều hơn", 540.0, 1390.0, 78.0, 1.0, c(5.00), BLUE),
        ]
    } else if t < blurry {
        let winter = c(7.16);
        let many = c(9.20);
        vec![
            title(9.0, "NHẠY HƠN 1.000 LẦN", 60),
            note_c(t, "mắt mùa hè", 300.0, 500.0, 76.0, -2.0, measure, GOLD),
            if t >= measure { dots(620.0, 475.0, 1, 1.0, 23.0, 17.0, "#D98E04") } else { empty() },
            fframes::svgr!(<circle cx="620" cy="475" r="44" fill="none" stroke={INK} stroke-width="6" opacity={ease(t, measure, 0.3)} />),
            rule(80.0, 580.0, 1000.0, 580.0),
            note_c(t, "mắt mùa đông", 330.0, 690.0, 76.0, -2.0, winter, BLUE),
            dots(92.0, 760.0, 1000, ((t - winter) / (many + 0.9 - winter)).clamp(0.0, 1.0), 23.0, 17.0, BLUE),
            note_c(t, "gấp khoảng 1.000 lần", 540.0, 1440.0, 88.0, -1.0, many, ARROW),
        ]
    } else {
        let dark = c(12.12);
        let near = ease(t, dark, 4.5);
        let w = 230.0 + 330.0 * near;
        let shadow = ctx.get_image("wolf_dark.png").map_or(empty(), |img| {
            let h = w * 390.0 / 608.0;
            fframes::svgr!(<image href={img.href()} x={690.0 - 120.0 * near - w / 2.0} y={1010.0 - h} width={w} height={h} filter="url(#blur)" />)
        });
        vec![
            title(9.0, "NHẠY HƠN 1.000 LẦN", 60),
            note(t, "nhìn hơi nhòe", 540.0, 430.0, 82.0, -2.0, blurry),
            piece(ctx, 9.0 + t, "night.jpg", 540.0, 810.0, 1000.0, 0.0, 0.0, 61),
            shadow,
            note_c(t, "nhưng thấy có gì đó", 540.0, 1230.0, 82.0, -1.0, c(13.28), INK),
            note_c(t, "đang tới gần!", 540.0, 1350.0, 100.0, 2.0, c(14.22), ARROW),
        ]
    }
});

// ─── 8. Spring turns it back to gold ─────────────────────────────────────
scene!(Spring, "s08_spring.wav", D8, CAP8, |t, ctx| {
    let year = c(5.72);
    let last = c(6.94);
    let gold = c(4.10);
    if t < year {
        let drain = c(2.74);
        let s = Side {
            x: 620.0,
            y: 1010.0,
            r: 235.0,
            open: 1.0 - 0.9 * ease(t, c(1.88), 0.8),
            block: 1.0 - ease(t, drain, 0.3),
            water: 1.0 - 0.88 * ease(t, drain, 1.0),
            swell: 1.0 - ease(t, drain, 0.8),
            blue: 1.0 - ease(t, gold, 0.8),
            ..SIDE
        };
        vec![
            title(t, "SANG XUÂN", 70),
            piece(ctx, t, "summer.jpg", 540.0, 490.0, 590.0, -2.0, 0.0, 71),
            note_c(t, "mặt trời trở lại", 800.0, 742.0, 56.0, 3.0, c(0.78), GOLD),
            eye_side(t, s),
            note(t, "con ngươi", 180.0, 985.0, 50.0, -3.0, c(1.88)),
            note(t, "thu nhỏ", 180.0, 1045.0, 50.0, -3.0, c(1.88)),
            note_c(t, "nước thoát ra", 260.0, 1340.0, 56.0, -3.0, drain, BLUE),
            note_c(t, "lại thành màu vàng!", 580.0, 1450.0, 72.0, -1.0, gold, GOLD),
        ]
    } else if t < last {
        let k = (((t - year) / 0.45) as i32) % 2 == 0;
        let (g, b) = if k { (1.0, 0.0) } else { (0.0, 1.0) };
        vec![
            title(9.0, "SANG XUÂN", 70),
            deer_eye(ctx, 9.0 + t, 540.0, 830.0, 820.0, 0.0, 72, g, b),
            note(t, "năm nào cũng vậy", 540.0, 1290.0, 96.0, -2.0, year),
        ]
    } else {
        let only = c(8.98);
        let k = (((t - last) / 0.7) as i32) % 2 == 0;
        let (g, b) = if k { (1.0, 0.0) } else { (0.0, 1.0) };
        let eyes = fframes::svgr!(<g>{shine(163.0, 351.0, 9.0, 9.0, g, b)}{shine(273.0, 350.0, 9.0, 9.0, g, b)}</g>);
        let rest = 1.0 - 0.6 * ease(t, only, 0.4);
        vec![
            title(9.0, "SANG XUÂN", 70),
            fade(rest, piece(ctx, t, "cat.png", 175.0, 960.0, 250.0, 0.0, last, 73)),
            fade(rest, piece(ctx, t, "wolf.png", 850.0, 1030.0, 400.0, 0.0, last + 0.2, 74)),
            if t >= only { piece_with(ctx, t, "head.png", 530.0, 830.0, 620.0, 0.0, only, 75, eyes) } else { empty() },
            note_c(t, "mới chỉ thấy ở tuần lộc", 540.0, 1420.0, 76.0, -1.0, only, ARROW),
        ]
    }
});

// ─── The video ───────────────────────────────────────────────────────────
pub struct FframesVidVideo<'a> {
    pub media: &'a FframesVidMedia,
    s1: Hook,
    s2: Mirror,
    s3: Dark,
    s4: Pupil,
    s5: Pressure,
    s6: Fibres,
    s7: Sensitive,
    s8: Spring,
}

impl<'a> FframesVidVideo<'a> {
    pub fn new(media: &'a FframesVidMedia, _title: &str) -> Self {
        Self { media, s1: Hook, s2: Mirror, s3: Dark, s4: Pupil, s5: Pressure, s6: Fibres, s7: Sensitive, s8: Spring }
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
