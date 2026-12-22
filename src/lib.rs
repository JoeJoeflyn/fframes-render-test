//! Nguyên lý đòn bẩy của Archimedes: Vox-style paper collage, 1080x1920 @ 30 fps.
//! Flow cutouts on kraft paper, stepped (12 fps) motion, cream caption strip.
//! Cue times are scene-local seconds = 0.15 s audio offset + Whisper t0
//! (apps/tech-short/timings/don-bay-archimedes-vox.json).
use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, FontQuery, Frame,
    Overlap, Scene, Scenes, Svgr, Video, include_media_dir,
};

include_media_dir!(pub struct FframesVidMedia, "media");

pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;

const TITLE: &str = "Oswald";
const HAND: &str = "Shantell Sans";
const SANS: &str = "Be Vietnam Pro";

const RED: &str = "#B8372A";
const ARROW: &str = "#D4402B";
const CREAM: &str = "#F6EBD3";
const INK: &str = "#3A2614";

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
        "archimedes.png" => (269.0, 328.0),
        "bottle.png" => (116.0, 329.0),
        "boulder.png" => (393.0, 244.0),
        "child.png" => (288.0, 259.0),
        "crowbar.png" => (581.0, 154.0),
        "earth.png" => (328.0, 329.0),
        "father.png" => (384.0, 325.0),
        "fist.png" => (333.0, 210.0),
        "hand_flat.png" => (415.0, 191.0),
        "opener.png" => (492.0, 179.0),
        "pebble.png" => (192.0, 98.0),
        "plank.png" => (592.0, 94.0),
        "pliers.png" => (464.0, 196.0),
        "scissors.png" => (512.0, 286.0),
        "seesaw.png" => (560.0, 235.0),
        "wedge.png" => (399.0, 199.0),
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
    if t < at {
        return empty();
    }
    let (e, o) = drop_in(t, at);
    let s = 0.6 + 0.4 * e;
    let tr = format!("translate({x} {y}) rotate({rot}) scale({s})");
    fframes::svgr!(
        <g transform={tr} opacity={o}>
            <text x="0" y="0" font-family={HAND} font-size={size} font-weight="700" fill={INK} text-anchor="middle">{text}</text>
        </g>
    )
}

/// Red marker arrow drawn on from (x1,y1) to (x2,y2) over 0.4 s starting at `at`.
fn arrow<'a>(t: f32, x1: f32, y1: f32, x2: f32, y2: f32, at: f32) -> Svgr<'a> {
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
        fframes::svgr!(<polygon points={pts} fill={ARROW} />)
    } else {
        empty()
    };
    fframes::svgr!(
        <g>
            <line x1={x1} y1={y1} x2={ex} y2={ey} stroke={ARROW} stroke-width="10" stroke-linecap="round" />
            {head}
        </g>
    )
}

/// Red marker arc around (cx, cy) of radius r from angle a0 to a1 (degrees), drawn on.
fn arc<'a>(t: f32, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let p = ease(t, at, 0.5);
    let steps = 24;
    let mut d = String::new();
    for i in 0..=steps {
        let a = (a0 + (a1 - a0) * p * i as f32 / steps as f32).to_radians();
        let (x, y) = (cx + r * a.cos(), cy + r * a.sin());
        d.push_str(&format!("{}{x},{y} ", if i == 0 { "M" } else { "L" }));
    }
    fframes::svgr!(<path d={d} fill="none" stroke={ARROW} stroke-width="9" stroke-linecap="round" stroke-dasharray="1 18" />)
}

/// Cream caption strip, bottom anchored 180 px from the frame bottom, words wrapped.
fn caption<'a>(frame: &mut Frame, ctx: &FFramesContext<'a, '_>, text: &'static str) -> Svgr<'a> {
    const SIZE: usize = 38;
    const MAXW: f32 = 920.0;
    let _font = FontQuery { family: SANS, size: SIZE, weight: 600, ..Default::default() };
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for w in text.split_whitespace() {
        let cand = if cur.is_empty() { w.to_string() } else { format!("{cur} {w}") };
        // shortcut: char-count estimate (text_width needs a context-lifetime str); switch if lines overflow
        let width = cand.chars().count() as f32 * SIZE as f32 * 0.55;
        if width > MAXW && !cur.is_empty() {
            lines.push(cur);
            cur = w.to_string();
        } else {
            cur = cand;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    let lh = 52.0;
    let h = lines.len() as f32 * lh + 44.0;
    let bottom = HEIGHT as f32 - 180.0;
    let top = bottom - h;
    let rows: Vec<Svgr> = lines
        .into_iter()
        .enumerate()
        .map(|(i, l)| {
            let y = top + 22.0 + 38.0 + i as f32 * lh;
            fframes::svgr!(<text x="540" y={y} font-family={SANS} font-size={SIZE} font-weight="700" fill={INK} text-anchor="middle">{l}</text>)
        })
        .collect();
    fframes::svgr!(
        <g>
            <rect x="50" y={top} width="980" height={h} rx="6" fill={CREAM} filter="url(#sh)" />
            {rows}
        </g>
    )
}

/// A plank lever pivoting on (px, py) at `angle` degrees; `left` is how far the plank
/// extends left of the pivot. Children are drawn in plank coordinates (pivot = 0,0, plank top y = 0).
fn lever<'a>(
    ctx: &FFramesContext<'a, '_>, px: f32, py: f32, len: f32, left: f32, angle: f32,
    kids: Vec<Svgr<'a>>,
) -> Svgr<'a> {
    let plank = ctx.get_image("plank.png").expect("media/plank.png").href();
    let h = 46.0;
    let tr = format!("translate({px} {py}) rotate({angle})");
    fframes::svgr!(
        <g transform={tr}>
            <image href={plank} x={-left} y="0" width={len} height={h} preserveAspectRatio="none" filter="url(#sh)" />
            {kids}
        </g>
    )
}

/// Image placed in lever coordinates: bottom-centre at (x, 0), sitting on the plank.
fn on_plank<'a>(ctx: &FFramesContext<'a, '_>, name: &'static str, x: f32, w: f32, lift: f32) -> Svgr<'a> {
    let Some(img) = ctx.get_image(name) else { return empty() };
    let (iw, ih) = dims(name);
    let h = w * ih / iw;
    fframes::svgr!(<image href={img.href()} x={x - w / 2.0} y={-h + 6.0 - lift} width={w} height={h} filter="url(#sh)" />)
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
                let layers: Vec<Svgr<'a>> = $body;
                let cap = caption(&mut frame, $ctx, $cap);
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
const D1: f32 = 8.32 + VO + TAIL;
const D2: f32 = 6.72 + VO + TAIL;
const D3: f32 = 6.24 + VO + TAIL;
const D4: f32 = 10.16 + VO + TAIL;
const D5: f32 = 8.56 + VO + TAIL;
const D6: f32 = 6.48 + VO + TAIL;
const D7: f32 = 8.80 + VO + TAIL;
const D8: f32 = 8.00 + VO + TAIL;

// ─── 1. Hook: "cho tôi một điểm tựa…" ───────────────────────────────────
scene!(Hook, "s01_hook.wav", D1, "Hơn 2.000 năm trước, Ác-xi-mét nói: “Cho tôi một điểm tựa, tôi sẽ nhấc bổng cả Trái Đất.” Ông ấy dựa vào đâu mà nói thế?", |t, ctx| {
    // Earth sits on the long end; the lever tips Earth up after "nhấc bổng".
    let tip = -6.0 * ease(t, c(5.06), 0.6);
    let lev = if t >= c(3.86) {
        let (e, o) = drop_in(t, c(3.86));
        let kids = vec![if t >= c(5.68) { on_plank(ctx, "earth.png", 330.0, 210.0, 0.0) } else { empty() }];
        let g = lever(ctx, 540.0, 1180.0 + (1.0 - e) * -120.0, 860.0, 430.0, tip, kids);
        fframes::svgr!(<g opacity={o}>{g}</g>)
    } else {
        empty()
    };
    vec![
        title(t, "ÁC-XI-MÉT", 1),
        piece(ctx, t, "archimedes.png", 300.0, 560.0, 330.0, -3.0, c(2.28), 2),
        note(t, "“Cho tôi một điểm tựa…”", 720.0, 500.0, 46.0, 3.0, c(3.36)),
        note(t, "…tôi nhấc bổng cả Trái Đất”", 720.0, 600.0, 42.0, 3.0, c(4.7)),
        piece(ctx, t, "wedge.png", 540.0, 1262.0, 210.0, 0.0, c(3.86), 3),
        lev,
        note(t, "?", 900.0, 1000.0, 150.0, 8.0, c(6.6)),
    ]
});

// ─── 2. What a lever is ──────────────────────────────────────────────────
scene!(Lever, "s02_lever.wav", D2, "Ông ấy dựa vào đòn bẩy đấy. Đòn bẩy chỉ là một thanh cứng kê lên một điểm, gọi là điểm tựa. Ấn một đầu xuống thì đầu kia bật lên.", |t, ctx| {
    // Press the left end at "Ấn" → left end goes down, right end up.
    let ang = -12.0 * ease(t, c(5.2), 0.5);
    let hand = if t >= c(4.86) {
        let down = 40.0 * ease(t, c(4.86), 0.3);
        on_plank(ctx, "hand_flat.png", -330.0, 260.0, 40.0 - down)
    } else {
        empty()
    };
    let lev = if t >= c(2.56) {
        let (e, o) = drop_in(t, c(2.56));
        let g = lever(ctx, 540.0, 1100.0 + (1.0 - e) * -120.0, 900.0, 450.0, ang, vec![hand]);
        fframes::svgr!(<g opacity={o}>{g}</g>)
    } else {
        empty()
    };
    vec![
        title(t, "ĐÒN BẨY", 4),
        note(t, "thanh cứng", 300.0, 960.0, 52.0, -4.0, c(2.56)),
        piece(ctx, t, "wedge.png", 540.0, 1190.0, 220.0, 0.0, c(3.4), 5),
        lev,
        note(t, "điểm tựa", 790.0, 1400.0, 56.0, 3.0, c(4.14)),
        arrow(t, 700.0, 1360.0, 590.0, 1260.0, c(4.14)),
        arrow(t, 950.0, 940.0, 950.0, 790.0, c(6.16)),
        note(t, "bật lên!", 900.0, 740.0, 54.0, 5.0, c(6.16)),
    ]
});

// ─── 3. Seesaw: father ×2 weight, child ×2 distance ──────────────────────
scene!(Seesaw, "s03_seesaw.wav", D3, "Cái bập bênh ở sân chơi chính là đòn bẩy. Bố nặng gấp đôi con, nhưng nếu con ngồi xa điểm tựa gấp đôi bố, thì hai bên cân nhau.", |t, ctx| {
    // Father alone tips the plank down on his side; the child moving out levels it.
    let tilt_down = -9.0 * ease(t, c(2.08), 0.4);
    let level = 9.0 * ease(t, c(5.36), 0.6);
    let ang = tilt_down + level;
    let mut kids = Vec::new();
    if t >= c(2.08) {
        kids.push(on_plank(ctx, "father.png", -200.0, 240.0, 0.0));
    }
    if t >= c(3.52) {
        // child slides from near to twice father's distance at "xa"
        let x = 160.0 + 240.0 * ease(t, c(3.84), 0.6);
        kids.push(on_plank(ctx, "child.png", x, 170.0, 0.0));
    }
    let lev = if t >= c(0.0) {
        let (e, o) = drop_in(t, c(0.0));
        let g = lever(ctx, 540.0, 1160.0 + (1.0 - e) * -120.0, 960.0, 480.0, ang, kids);
        fframes::svgr!(<g opacity={o}>{g}</g>)
    } else {
        empty()
    };
    vec![
        title(t, "CÁI BẬP BÊNH", 6),
        piece(ctx, t, "wedge.png", 540.0, 1250.0, 200.0, 0.0, c(0.0), 7),
        lev,
        note(t, "nặng ×2", 340.0, 780.0, 54.0, -4.0, c(2.38)),
        note(t, "xa ×2", 840.0, 780.0, 54.0, 4.0, c(4.46)),
        arrow(t, 540.0, 1380.0, 340.0, 1380.0, c(4.46)),
        arrow(t, 540.0, 1440.0, 940.0, 1440.0, c(4.58)),
        note(t, "cân nhau!", 540.0, 640.0, 64.0, -2.0, c(5.66)),
    ]
});

// ─── 4. The law: weight × distance, the lever arm ────────────────────────
scene!(Law, "s04_law.wav", D4, "Ác-xi-mét chứng minh: sức nặng × khoảng cách tới điểm tựa, hai bên phải bằng nhau. Khoảng cách ấy gọi là cánh tay đòn. Cánh tay đòn bên mình càng dài, mình càng đỡ tốn sức.", |t, ctx| {
    let kids = vec![
        on_plank(ctx, "boulder.png", -220.0, 260.0, 0.0),
        if t >= c(8.34) { on_plank(ctx, "hand_flat.png", 420.0, 200.0, 0.0) } else { empty() },
    ];
    let lev = lever(ctx, 470.0, 1150.0, 900.0, 330.0, 0.0, kids);
    vec![
        title(t, "LUẬT ĐÒN BẨY", 8),
        piece(ctx, t, "archimedes.png", 160.0, 520.0, 190.0, -4.0, c(0.58), 9),
        note(t, "sức nặng × khoảng cách", 620.0, 470.0, 50.0, -2.0, c(1.9)),
        note(t, "bên trái  =  bên phải", 600.0, 560.0, 50.0, 1.5, c(4.2)),
        piece(ctx, t, "wedge.png", 470.0, 1240.0, 200.0, 0.0, 0.0, 10),
        lev,
        arrow(t, 470.0, 1330.0, 250.0, 1330.0, c(6.38)),
        arrow(t, 470.0, 1330.0, 890.0, 1330.0, c(6.58)),
        note(t, "cánh tay đòn", 680.0, 1410.0, 50.0, 2.0, c(6.38)),
        note(t, "càng dài → càng đỡ tốn sức", 540.0, 760.0, 50.0, -2.0, c(9.5)),
    ]
});

// ─── 5. Trade-off: the long end travels further ──────────────────────────
scene!(Tradeoff, "s05_tradeoff.wav", D5, "Nhưng chẳng có gì cho không cả. Thanh cứng xoay quanh điểm tựa, nên đầu dài vẽ một vòng to hơn. Muốn nhấc vật nặng lên một tí, tay mình phải đẩy một quãng dài hơn nhiều.", |t, ctx| {
    // Pivot near the boulder; pushing the long end down lifts the boulder a little.
    let ang = -10.0 * ease(t, c(4.76), 1.2);
    let kids = vec![
        on_plank(ctx, "boulder.png", -150.0, 230.0, 0.0),
        on_plank(ctx, "hand_flat.png", 560.0, 210.0, 0.0),
    ];
    let lev = lever(ctx, 330.0, 1150.0, 920.0, 260.0, -ang, kids);
    vec![
        title(t, "CHẲNG CÓ GÌ CHO KHÔNG", 11),
        piece(ctx, t, "wedge.png", 330.0, 1240.0, 180.0, 0.0, 0.0, 12),
        lev,
        arc(t, 330.0, 1150.0, 150.0, 180.0, 200.0, c(3.42)),
        arc(t, 330.0, 1150.0, 600.0, 0.0, 22.0, c(3.64)),
        note(t, "vòng nhỏ", 170.0, 960.0, 46.0, -4.0, c(3.42)),
        note(t, "vòng to", 850.0, 1500.0, 50.0, 3.0, c(4.12)),
        note(t, "nhấc lên một tí", 260.0, 760.0, 50.0, -3.0, c(5.5)),
        arrow(t, 940.0, 1050.0, 940.0, 1380.0, c(7.0)),
        note(t, "đẩy một quãng dài", 760.0, 1000.0, 50.0, 3.0, c(7.18)),
    ]
});

// ─── 6. Everyday levers ──────────────────────────────────────────────────
scene!(Everyday, "s06_everyday.wav", D6, "Ngoài đời mình dùng đòn bẩy suốt mà không để ý. Cái xà beng nạy hòn đá, cái mở nắp chai, cái kéo, cái kìm, đều là đòn bẩy cả.", |t, ctx| {
    vec![
        title(t, "ĐÒN BẨY QUANH TA", 13),
        piece(ctx, t, "boulder.png", 330.0, 640.0, 300.0, 0.0, c(2.74), 14),
        piece(ctx, t, "crowbar.png", 560.0, 720.0, 520.0, -14.0, c(2.74), 15),
        note(t, "xà beng", 820.0, 560.0, 48.0, 4.0, c(2.74)),
        piece(ctx, t, "bottle.png", 250.0, 1050.0, 110.0, 0.0, c(3.96), 16),
        piece(ctx, t, "opener.png", 560.0, 960.0, 380.0, -8.0, c(3.96), 17),
        note(t, "mở nắp chai", 820.0, 1100.0, 46.0, 3.0, c(3.96)),
        piece(ctx, t, "scissors.png", 300.0, 1320.0, 400.0, 6.0, c(4.78), 18),
        piece(ctx, t, "pliers.png", 790.0, 1320.0, 400.0, -6.0, c(5.2), 19),
    ]
});

// ─── 7. Lifting the Earth: absurdly long, absurdly slow ─────────────────
scene!(Earth, "s07_earth.wav", D7, "Còn chuyện nhấc Trái Đất thì sao? Giả sử có điểm tựa thật, cái thanh phải dài khủng khiếp, và tay mình phải đẩy lâu hơn cả tuổi của vũ trụ mới nhấc nó lên được 1 cm.", |t, ctx| {
    // The plank keeps growing to the left past the frame after "dài khủng khiếp".
    let grow = 1200.0 * ease(t, c(3.58), 1.2);
    let kids = vec![
        on_plank(ctx, "earth.png", 140.0, 240.0, 0.0),
        on_plank(ctx, "father.png", -260.0 - grow, 150.0, 0.0),
    ];
    let lev = lever(ctx, 760.0, 1180.0, 420.0 + grow, 280.0 + grow, 3.0, kids);
    vec![
        title(t, "NHẤC TRÁI ĐẤT?", 20),
        piece(ctx, t, "wedge.png", 760.0, 1275.0, 170.0, 0.0, c(2.36), 21),
        lev,
        note(t, "dài khủng khiếp…", 400.0, 1430.0, 54.0, -3.0, c(3.76)),
        note(t, "lâu hơn tuổi vũ trụ", 540.0, 640.0, 56.0, -2.0, c(5.94)),
        note(t, "→ nhấc lên 1 cm", 600.0, 740.0, 56.0, 2.0, c(7.96)),
    ]
});

// ─── 8. Summary: trade distance for force ────────────────────────────────
scene!(Outro, "s08_outro.wav", D8, "Tóm lại, đòn bẩy không làm mình khỏe lên, mà đổi quãng đường để lấy lực. Có điểm tựa với cánh tay đòn đủ dài, chỉ một người thôi cũng nhấc được thứ nặng hơn mình rất nhiều.", |t, ctx| {
    // The child pushes the long end; the boulder rises at "nhấc".
    let ang = -9.0 * ease(t, c(6.46), 0.6);
    let kids = vec![
        on_plank(ctx, "boulder.png", -140.0, 300.0, 0.0),
        if t >= c(5.88) { on_plank(ctx, "child.png", 520.0, 170.0, 0.0) } else { empty() },
    ];
    let lev = lever(ctx, 330.0, 1150.0, 920.0, 240.0, -ang, kids);
    vec![
        title(t, "TÓM LẠI", 22),
        note(t, "đổi quãng đường", 540.0, 560.0, 60.0, -2.0, c(2.3)),
        note(t, "để lấy lực", 540.0, 650.0, 60.0, 2.0, c(3.0)),
        piece(ctx, t, "wedge.png", 330.0, 1240.0, 180.0, 0.0, 0.0, 23),
        lev,
        note(t, "nặng hơn mình rất nhiều!", 540.0, 860.0, 50.0, -2.0, c(6.94)),
    ]
});

// ─── The video ───────────────────────────────────────────────────────────
pub struct FframesVidVideo<'a> {
    pub media: &'a FframesVidMedia,
    s1: Hook,
    s2: Lever,
    s3: Seesaw,
    s4: Law,
    s5: Tradeoff,
    s6: Everyday,
    s7: Earth,
    s8: Outro,
}

impl<'a> FframesVidVideo<'a> {
    pub fn new(media: &'a FframesVidMedia, _title: &str) -> Self {
        Self { media, s1: Hook, s2: Lever, s3: Seesaw, s4: Law, s5: Tradeoff, s6: Everyday, s7: Earth, s8: Outro }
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
