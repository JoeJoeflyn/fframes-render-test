//! Lò vi sóng làm nóng đồ ăn bằng cách nào?: Vox-style paper collage, 1080x1920 @ 30 fps.
//! Flow cutouts on kraft paper, stepped (10 fps) motion. Orange wiggles are always the waves, blue dots are always water.
//! lib.rs is generated from lib.rs.in by ../fill.py: cues are scene-local seconds = 0.15 s audio offset + Whisper t0
//! (apps/tech-short/timings/lo-vi-song-vox.json). Edit lib.rs.in, not lib.rs.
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
        "beef.png" => (602.0, 315.0),
        "burst.png" => (436.0, 350.0),
        "cabinet.png" => (197.0, 369.0),
        "candy.png" => (506.0, 320.0),
        "coffee.png" => (592.0, 141.0),
        "cup.png" => (344.0, 338.0),
        "egg.png" => (240.0, 301.0),
        "engineer.png" => (327.0, 363.0),
        "fork.png" => (81.0, 347.0),
        "glass.png" => (537.0, 322.0),
        "hands.png" => (634.0, 386.0),
        "man.png" => (140.0, 370.0),
        "oven.png" => (529.0, 327.0),
        "ovenopen.png" => (542.0, 333.0),
        "paperbox.png" => (452.0, 372.0),
        "plate.png" => (353.0, 354.0),
        "popcorn.png" => (510.0, 283.0),
        "soup.png" => (430.0, 331.0),
        "towel.png" => (528.0, 326.0),
        "tube.png" => (224.0, 360.0),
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

/// Same, with something drawn on top in the photo's own pixel coordinates (what is in a pot).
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
const D1: f32 = 6.64 + VO + TAIL;
const D2: f32 = 9.96 + VO + TAIL;
const D3: f32 = 8.96 + VO + TAIL;
const D4: f32 = 6.64 + VO + TAIL;
const D5: f32 = 10.83 + VO + TAIL;
const D6: f32 = 8.96 + VO + TAIL;
const D7: f32 = 7.76 + VO + TAIL;
const D8: f32 = 11.52 + VO + TAIL;
const D9: f32 = 15.31 + VO + TAIL;
const D10: f32 = 7.04 + VO + TAIL;

const CAP1: &[(f32, &str)] = &[
    (0.00, "Bạn bỏ tô canh vào lò vi sóng, bấm nút, một hai phút sau canh đã nóng."),
    (3.88, "Trong lò không có lửa."),
    (5.24, "Vậy cái gì làm nóng tô canh?"),
];
const CAP2: &[(f32, &str)] = &[
    (0.00, "Trong lò có một bộ phận phát ra sóng, gần giống sóng của đài phát thanh."),
    (3.96, "Mắt mình không nhìn thấy sóng này."),
    (5.82, "Nó đi xuyên qua tô thủy tinh, qua giấy, qua nhựa, nhưng gặp đồ ăn thì bị giữ lại."),
];
const CAP3: &[(f32, &str)] = &[
    (0.00, "Trong đồ ăn nào cũng có nước."),
    (1.68, "Sóng làm những hạt nước nhỏ xíu rung lên rất nhanh."),
    (4.22, "Chúng cọ vào nhau và nóng lên, giống như khi bạn xoa hai bàn tay."),
    (7.60, "Nước nóng thì đồ ăn nóng theo."),
];
const CAP4: &[(f32, &str)] = &[
    (0.00, "Vậy sao có lúc cái tô cũng nóng?"),
    (1.98, "Phần lớn là do đồ ăn bên trong truyền hơi nóng qua."),
    (4.62, "Cho nên khi lấy tô ra, bạn nhớ lót khăn."),
];
const CAP5: &[(f32, &str)] = &[
    (0.00, "Nhiều người nghĩ lò vi sóng làm chín từ trong ra ngoài."),
    (2.78, "Không phải vậy."),
    (3.74, "Với miếng đồ ăn dày, sóng chủ yếu làm nóng lớp bên ngoài,"),
    (6.40, "rồi hơi nóng mới từ từ đi vào giữa."),
    (8.44, "Vì vậy có khi bên ngoài nóng hổi mà bên trong còn lạnh."),
];
const CAP6: &[(f32, &str)] = &[
    (0.00, "Sóng trong lò cũng không đều, chỗ mạnh chỗ yếu."),
    (2.60, "Cái đĩa phải xoay là để chỗ nào của đồ ăn cũng được hâm."),
    (5.48, "Hâm được nửa chừng, bạn lấy ra trộn lên thì sẽ nóng đều hơn."),
];
const CAP7: &[(f32, &str)] = &[
    (0.00, "Có mấy thứ đừng bỏ vào lò."),
    (1.76, "Cái nĩa kim loại có đầu nhọn, dễ tóe lửa."),
    (4.00, "Trứng còn nguyên vỏ thì hơi nước bên trong không có chỗ thoát, nên trứng có thể nổ."),
];
const CAP8: &[(f32, &str)] = &[
    (0.00, "Hâm một ly nước không cũng phải cẩn thận."),
    (2.14, "Có khi nước đã nóng quá mức sôi mà nhìn vẫn im re."),
    (4.52, "Bạn vừa nhấc ly lên là nước bắn ra, gây bỏng tay và mặt."),
    (7.94, "Hãy bỏ sẵn cà phê hay đường vào trước khi hâm, và đừng hâm quá lâu."),
];
const CAP9: &[(f32, &str)] = &[
    (0.00, "Người nghĩ ra lò vi sóng là một người Mỹ phải nghỉ học từ nhỏ để đi làm."),
    (3.92, "Người ta kể rằng, khoảng năm 1945,"),
    (6.48, "ông đứng gần một cái máy phát sóng thì thấy thanh kẹo trong túi áo bị chảy ra."),
    (10.20, "Ông thử với hạt bắp, bắp nổ."),
    (12.20, "Ông thử với quả trứng, trứng nổ ngay vào mặt một người làm chung."),
];
const CAP10: &[(f32, &str)] = &[
    (0.00, "Cái lò đầu tiên được bán ra cao gần 2 mét, nặng hơn 300 ký."),
    (3.46, "Còn ông thì không được chia tiền bán lò, công ty chỉ thưởng cho ông đúng 2 đô la."),
];

/// Red marker cross over something the story rules out.
fn cross<'a>(t: f32, x: f32, y: f32, r: f32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let (p, q) = (ease(t, at, 0.18), ease(t, at + 0.15, 0.18));
    let a = format!("M{},{} L{},{}", x - r, y - r, x - r + 2.0 * r * p, y - r + 2.0 * r * p);
    let b = format!("M{},{} L{},{}", x + r, y - r, x + r - 2.0 * r * q, y - r + 2.0 * r * q);
    fframes::svgr!(
        <g>
            <path d={a} fill="none" stroke={ARROW} stroke-width="24" stroke-linecap="round" opacity="0.92" />
            <path d={b} fill="none" stroke={ARROW} stroke-width="24" stroke-linecap="round" opacity={if q > 0.0 { 0.92 } else { 0.0 }} />
        </g>
    )
}

/// Something that swells from almost nothing to `w` wide over `dur` seconds, with a little overshoot.
fn burst<'a>(ctx: &FFramesContext<'a, '_>, t: f32, name: &'static str, x: f32, y: f32, w: f32, at: f32, dur: f32, seed: u32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let p = ((t - at) / dur).clamp(0.0, 1.0);
    let q = p - 1.0;
    let e = 1.0 + 2.6 * q * q * q + 1.6 * q * q;
    piece(ctx, t, name, x, y, w * (0.12 + 0.88 * e), 0.0, -1.0, seed)
}

/// Gas or dust: soft pale puffs flying from (x, y) in direction (dx, dy), spreading `sp`.
fn puffs<'a>(t: f32, x: f32, y: f32, dx: f32, dy: f32, sp: f32, r: f32, n: u32, at: f32, end: f32) -> Svgr<'a> {
    if t < at || t > end {
        return empty();
    }
    let v: Vec<Svgr> = (0..n)
        .map(|i| {
            let u = ((t - at) * 0.9 + hash(i, 61)).fract();
            let o = (1.0 - u) * ((t - at) * 4.0).min(1.0) * 0.9;
            let (a, b) = (hash(i, 62) - 0.5, hash(i, 63) - 0.5);
            fframes::svgr!(<circle cx={x + dx * u + sp * a * (0.3 + u)} cy={y + dy * u + sp * b * (0.3 + u)} r={r * (0.5 + 0.8 * u)} fill="#FFFDF6" stroke="#B9A98C" stroke-width="3" opacity={o} />)
        })
        .collect();
    fframes::svgr!(<g>{v}</g>)
}

/// Red marker ring around something.
fn ring<'a>(t: f32, x: f32, y: f32, rx: f32, ry: f32, at: f32) -> Svgr<'a> {
    fade(ease(t, at, 0.25), fframes::svgr!(<ellipse cx={x} cy={y} rx={rx} ry={ry} fill="none" stroke={ARROW} stroke-width="12" />))
}

/// Short marker strokes around a hit.
fn bang<'a>(t: f32, x: f32, y: f32, r: f32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let p = ease(t, at, 0.15);
    let v: Vec<Svgr> = (0..9)
        .map(|i| {
            let a = i as f32 * 0.698 + 0.2;
            let (c, s) = (a.cos(), a.sin());
            fframes::svgr!(<line x1={x + c * r} y1={y + s * r} x2={x + c * (r + 0.7 * r.min(130.0) * p)} y2={y + s * (r + 0.7 * r.min(130.0) * p)} stroke={ARROW} stroke-width="14" stroke-linecap="round" />)
        })
        .collect();
    fframes::svgr!(<g>{v}</g>)
}

/// Small print on the picture.
fn credit<'a>(text: &'static str) -> Svgr<'a> {
    fframes::svgr!(<text x="540" y="1800" font-family={TITLE} font-size="26" fill={INK} text-anchor="middle">{text}</text>)
}

/// The oven's waves: an orange wiggle running from (x1, y1) to (x2, y2).
fn wave<'a>(t: f32, x1: f32, y1: f32, x2: f32, y2: f32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let p = ease(t, at, 0.4);
    let (dx, dy) = (x2 - x1, y2 - y1);
    let len = (dx * dx + dy * dy).sqrt();
    let (ux, uy) = (dx / len, dy / len);
    let n = (len * p / 8.0) as usize;
    let mut pts = String::new();
    for i in 0..=n {
        let d = i as f32 * 8.0;
        let a = 24.0 * (d / 17.0 - t * 14.0).sin();
        pts.push_str(&format!("{:.1},{:.1} ", x1 + ux * d - uy * a, y1 + uy * d + ux * a));
    }
    fframes::svgr!(<polyline points={pts} fill="none" stroke="#E8761A" stroke-width="11" stroke-linecap="round" stroke-linejoin="round" />)
}

/// Yellow sparks jumping around (x, y).
fn sparks<'a>(t: f32, x: f32, y: f32, r: f32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let k = (t * 10.0) as u32;
    let v: Vec<Svgr> = (0..9)
        .map(|i| {
            let a = 6.283 * hash(i, k + 80);
            let l = r * (0.5 + 0.5 * hash(i, k + 90));
            let (c, s) = (a.cos(), a.sin());
            let d = format!("M{:.0},{:.0} L{:.0},{:.0} L{:.0},{:.0} L{:.0},{:.0}", x + c * l * 0.2, y + s * l * 0.2, x + c * l * 0.5 - s * 18.0, y + s * l * 0.5 + c * 18.0, x + c * l * 0.6 + s * 14.0, y + s * l * 0.6 - c * 14.0, x + c * l, y + s * l);
            fframes::svgr!(<path d={d} fill="none" stroke="#FFC21A" stroke-width="13" stroke-linecap="round" stroke-linejoin="round" />)
        })
        .collect();
    fframes::svgr!(<g filter="url(#sh)">{v}</g>)
}

/// Water drops thrown up from (x, y) and falling back.
fn splash<'a>(t: f32, x: f32, y: f32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let v: Vec<Svgr> = (0..34u32)
        .map(|i| {
            let u = ((t - at) * 1.1 + hash(i, 31) * 0.5).fract();
            let vx = 900.0 * (hash(i, 32) - 0.5);
            let vy = -900.0 - 500.0 * hash(i, 33);
            fframes::svgr!(<circle cx={x + vx * u} cy={y + vy * u + 1300.0 * u * u} r={12.0 + 16.0 * hash(i, 34)} fill="#4A90C8" stroke={CREAM} stroke-width="4" opacity={1.0 - u * 0.6} />)
        })
        .collect();
    fframes::svgr!(<g>{v}</g>)
}

/// Magnifier view of the water in food: dots that shake harder and turn red as they heat up.
fn water<'a>(t: f32, cx: f32, cy: f32, shake: f32, heat: f32, at: f32) -> Svgr<'a> {
    let v: Vec<Svgr> = (0..19u32)
        .map(|i| {
            let ring = if i == 0 { 0.0 } else if i < 7 { 118.0 } else { 222.0 };
            let a = if i < 7 { i as f32 * 1.047 } else { i as f32 * 0.5236 + 0.26 };
            let k = (t * 10.0) as u32;
            let (jx, jy) = (shake * (hash(i, k + 11) - 0.5), shake * (hash(i, k + 12) - 0.5));
            let (x, y) = (cx + ring * a.cos() + jx, cy + ring * a.sin() + jy);
            fframes::svgr!(<g><circle cx={x} cy={y} r="42" fill="#3E86C2" stroke={INK} stroke-width="4" /><circle cx={x} cy={y} r="42" fill="#E0432B" opacity={heat} /></g>)
        })
        .collect();
    fade(ease(t, at, 0.3), fframes::svgr!(<g><circle cx={cx} cy={cy} r="300" fill="#EAF2F6" stroke={CREAM} stroke-width="16" filter="url(#sh)" />{v}</g>))
}

// ─── 1. Hot without a flame ──────────────────────────────────────────────
scene!(Hook, "s01_hook.wav", D1, CAP1, |t, ctx| {
    let press = c(1.74);
    let hot = c(2.88);
    let glow = 0.45 + 0.15 * (t * 6.0).sin();
    let mut v = if t >= press && t < hot {
        vec![piece_with(ctx, t, "oven.png", 540.0, 850.0, 980.0, 0.0, -1.0, 3, fframes::svgr!(<rect x="75" y="77" width="286" height="163" rx="6" fill="#FFC94D" opacity={glow} />))]
    } else {
        vec![
            piece(ctx, t, "ovenopen.png", 540.0, 850.0, 980.0, 0.0, -1.0, 3),
            piece(ctx, t, "soup.png", 470.0, 890.0, 370.0, 0.0, if t < hot { c(0.44) - 0.1 } else { -1.0 }, 4),
            puffs(t, 470.0, 800.0, 0.0, -300.0, 260.0, 34.0, 12, hot, 99.0),
        ]
    };
    v.push(title(t, "KHÔNG LỬA MÀ NÓNG?", 1));
    v.push(note(t, "không có lửa", 540.0, 1330.0, 100.0, -2.0, c(4.18)));
    v.push(note_c(t, "?", 540.0, 520.0, 220.0, 6.0, c(5.24), ARROW));
    v
});

// ─── 2. The waves ────────────────────────────────────────────────────────
scene!(Wave, "s02_wave.wav", D2, CAP2, |t, ctx| {
    let pass = c(5.82);
    if t < pass {
        let on = c(1.20);
        vec![
            piece(ctx, t, "tube.png", 250.0, 830.0, 380.0, 0.0, 0.0, 5),
            wave(t, 460.0, 620.0, 1010.0, 520.0, on),
            wave(t, 460.0, 780.0, 1010.0, 780.0, on + 0.1),
            wave(t, 460.0, 940.0, 1010.0, 1040.0, on + 0.2),
            title(t, "CÁI GÌ LÀM NÓNG?", 2),
            note_c(t, "sóng", 760.0, 1210.0, 120.0, -3.0, on + 0.3, ARROW),
            stamp(t, "mắt không nhìn thấy", 540.0, 1430.0, 980.0, 100.0, -2.0, c(3.96)),
        ]
    } else {
        let glass = c(6.42);
        let paper = c(7.40);
        let food = c(8.64);
        vec![
            piece(ctx, t, "glass.png", 460.0, 480.0, 420.0, 0.0, glass, 6),
            wave(t, 50.0, 480.0, 1030.0, 480.0, glass + 0.2),
            note(t, "thủy tinh", 880.0, 410.0, 74.0, 2.0, glass + 0.1),
            piece(ctx, t, "paperbox.png", 460.0, 800.0, 340.0, 0.0, paper, 7),
            wave(t, 50.0, 810.0, 1030.0, 810.0, paper + 0.2),
            note(t, "giấy", 880.0, 740.0, 74.0, -2.0, paper + 0.1),
            note(t, "nhựa", 880.0, 910.0, 74.0, 2.0, c(7.88)),
            piece(ctx, t, "soup.png", 640.0, 1180.0, 480.0, 0.0, food, 8),
            wave(t, 50.0, 1190.0, 410.0, 1190.0, food + 0.2),
            title(9.0, "SÓNG ĐI XUYÊN QUA", 2),
            stamp(t, "đồ ăn giữ sóng lại", 540.0, 1480.0, 860.0, 92.0, -2.0, c(9.36)),
        ]
    }
});

// ─── 3. Water rubbing together ───────────────────────────────────────────
scene!(Water, "s03_water.wav", D3, CAP3, |t, ctx| {
    let dots = c(0.86);
    let shake = c(3.00);
    let hot = c(5.00);
    let hand = c(5.70);
    let back = c(7.60);
    let k = 12.0 + 70.0 * ease(t, shake, 0.4);
    let mut v = if t >= hand && t < back {
        vec![piece(ctx, t, "hands.png", 730.0 + 22.0 * (t * 16.0).sin(), 560.0, 740.0, 0.0, hand, 9), note(t, "xoa hai tay", 250.0, 420.0, 80.0, -4.0, c(6.52))]
    } else {
        vec![piece(ctx, t, "soup.png", 540.0, 560.0, 520.0, 0.0, 0.0, 10), puffs(t, 540.0, 480.0, 0.0, -160.0, 420.0, 34.0, 12, back, 99.0)]
    };
    v.push(water(t, 540.0, 1160.0, k, 0.85 * ease(t, hot, 0.8), dots));
    v.push(title(t, "NƯỚC TRONG ĐỒ ĂN", 3));
    if t < hand {
        v.push(arrow(t, 540.0, 750.0, 540.0, 850.0, dots));
    }
    v.push(note(t, "nước", 150.0, 960.0, 84.0, -4.0, c(2.14)));
    v.push(wave(t, 40.0, 1160.0, 230.0, 1160.0, c(1.68)));
    v.push(note_c(t, "nóng!", 930.0, 960.0, 90.0, 4.0, hot, ARROW));
    v
});

// ─── 4. Why the bowl is hot too ──────────────────────────────────────────
scene!(Bowl, "s04_bowl.wav", D4, CAP4, |t, ctx| {
    let give = c(3.34);
    let take = c(4.62);
    vec![
        piece(ctx, t, "towel.png", 540.0, 1130.0, 860.0, 0.0, c(6.12) - 0.15, 11),
        piece(ctx, t, "soup.png", 540.0, 790.0, 720.0, 0.0, 0.0, 12),
        puffs(t, 540.0, 620.0, 0.0, -260.0, 520.0, 40.0, 14, 0.2, 99.0),
        title(t, "SAO CÁI TÔ CŨNG NÓNG?", 4),
        if t < take { fframes::svgr!(<g>{arrow(t, 380.0, 780.0, 300.0, 950.0, give)}{arrow(t, 540.0, 820.0, 540.0, 1010.0, give + 0.1)}{arrow(t, 700.0, 780.0, 780.0, 950.0, give + 0.2)}</g>) } else { empty() },
        if t < take { note_c(t, "đồ ăn làm nóng tô", 540.0, 1260.0, 96.0, -2.0, give + 0.3, ARROW) } else { empty() },
        stamp(t, "nhớ lót khăn!", 540.0, 1450.0, 760.0, 112.0, -2.0, c(6.12)),
    ]
});

// ─── 5. From the outside in ──────────────────────────────────────────────
scene!(Outside, "s05_outside.wav", D5, CAP5, |t, ctx| {
    let no = c(2.78);
    let real = c(3.74);
    let beef = piece(ctx, t, "beef.png", 540.0, 850.0, 880.0, 0.0, 0.0, 13);
    if t < real {
        let out = c(1.68);
        vec![
            beef,
            arrow(t, 350.0, 850.0, 160.0, 850.0, out),
            arrow(t, 730.0, 850.0, 920.0, 850.0, out),
            arrow(t, 350.0, 820.0, 290.0, 650.0, out + 0.1),
            arrow(t, 730.0, 820.0, 790.0, 650.0, out + 0.1),
            title(t, "CHÍN TỪ TRONG RA?", 5),
            note(t, "từ trong ra ngoài?", 540.0, 1230.0, 96.0, -2.0, out),
            cross(t, 540.0, 850.0, 330.0, no),
            stamp(t, "không phải!", 540.0, 1440.0, 660.0, 112.0, -3.0, no),
        ]
    } else {
        let hit = c(4.54);
        let inn = c(7.04);
        let hot = c(9.06);
        vec![
            beef,
            wave(t, 200.0, 350.0, 230.0, 640.0, hit),
            wave(t, 540.0, 350.0, 540.0, 650.0, hit + 0.1),
            wave(t, 880.0, 350.0, 850.0, 640.0, hit + 0.2),
            wave(t, 230.0, 1330.0, 250.0, 1070.0, hit + 0.1),
            wave(t, 850.0, 1330.0, 830.0, 1070.0, hit + 0.2),
            if t < hot { fframes::svgr!(<g>{arrow(t, 130.0, 860.0, 310.0, 860.0, inn)}{arrow(t, 950.0, 860.0, 770.0, 860.0, inn)}</g>) } else { empty() },
            title(9.0, "NÓNG TỪ NGOÀI VÀO", 5),
            stamp(t, "ngoài nóng hổi", 540.0, 1430.0, 760.0, 104.0, -2.0, hot),
            if t >= hot { ring(t, 350.0, 860.0, 110.0, 130.0, c(10.36) - 0.3) } else { empty() },
            stamp(t, "trong còn lạnh", 540.0, 890.0, 700.0, 92.0, 2.0, c(10.36) - 0.2),
        ]
    }
});

// ─── 6. Why the plate turns ──────────────────────────────────────────────
scene!(Plate, "s06_plate.wav", D6, CAP6, |t, ctx| {
    let turn = c(2.60);
    if t < turn {
        let strong = c(1.60);
        let spots: Vec<Svgr> = [(250.0, 720.0), (470.0, 830.0), (690.0, 720.0), (270.0, 930.0), (680.0, 930.0)]
            .iter()
            .enumerate()
            .map(|(i, (x, y))| fframes::svgr!(<circle cx={*x} cy={*y} r={52.0 + 8.0 * (t * 7.0 + i as f32).sin()} fill="#F0541E" opacity="0.78" />))
            .collect();
        vec![
            piece(ctx, t, "ovenopen.png", 540.0, 830.0, 980.0, 0.0, 0.0, 14),
            fade(ease(t, strong - 0.6, 0.4), fframes::svgr!(<g>{spots}</g>)),
            title(t, "SAO CÁI ĐĨA PHẢI XOAY?", 6),
            note_c(t, "chỗ mạnh", 270.0, 1330.0, 92.0, -3.0, strong, ARROW),
            arrow(t, 270.0, 1240.0, 270.0, 1000.0, strong),
            note(t, "chỗ yếu", 790.0, 1330.0, 92.0, 3.0, c(1.88)),
            arrow_c(t, 760.0, 1240.0, 580.0, 750.0, c(1.88), INK),
        ]
    } else {
        let mix = c(7.46);
        let spin = 34.0 * (t - turn);
        vec![
            piece(ctx, t, "plate.png", 540.0, 880.0, 780.0, spin, turn, 15),
            fade(ease(t, c(3.06), 0.3), fframes::svgr!(<g><path d="M200,560 A470,470 0 0 1 880,560" fill="none" stroke={ARROW} stroke-width="14" stroke-linecap="round" /><polygon points="915,600 895,535 852,578" fill={ARROW} /></g>)),
            title(9.0, "XOAY CHO NÓNG ĐỀU", 6),
            stamp(t, "lấy ra trộn lên", 540.0, 1450.0, 800.0, 108.0, -2.0, mix),
        ]
    }
});

// ─── 7. What never goes in ───────────────────────────────────────────────
scene!(Never, "s07_never.wav", D7, CAP7, |t, ctx| {
    let fork = c(1.76);
    let egg = c(4.00);
    if t < fork {
        vec![
            piece(ctx, t, "ovenopen.png", 540.0, 830.0, 940.0, 0.0, 0.0, 16),
            title(t, "ĐỪNG BỎ VÀO LÒ", 7),
            cross(t, 480.0, 830.0, 230.0, c(0.60)),
        ]
    } else if t < egg {
        let fire = c(3.18) - 0.1;
        vec![
            piece(ctx, t, "fork.png", 540.0, 860.0, 185.0, 0.0, fork, 17),
            arrow(t, 800.0, 640.0, 610.0, 500.0, c(2.52)),
            note(t, "đầu nhọn", 860.0, 730.0, 84.0, 3.0, c(2.52)),
            sparks(t, 540.0, 480.0, 210.0, fire),
            title(9.0, "NĨA KIM LOẠI", 7),
            stamp(t, "tóe lửa!", 540.0, 1450.0, 520.0, 116.0, -3.0, fire),
        ]
    } else {
        let steam = c(4.88);
        let boom = c(7.12);
        let swell = 1.0 + 0.06 * ease(t, steam, boom - steam);
        vec![
            if t < boom { piece(ctx, t, "egg.png", 540.0, 850.0, 480.0 * swell, 0.0, egg, 18) } else { empty() },
            if t < boom { puffs(t, 540.0, 940.0, 0.0, -190.0, 230.0, 26.0, 14, steam, 99.0) } else { empty() },
            burst(ctx, t, "burst.png", 540.0, 850.0, 900.0, boom, 0.25, 19),
            title(9.0, "TRỨNG CÒN NGUYÊN VỎ", 7),
            if t < boom { note(t, "hơi nước bị nhốt", 540.0, 1290.0, 92.0, -2.0, c(5.66)) } else { empty() },
            stamp(t, "có thể nổ!", 540.0, 1460.0, 620.0, 116.0, -3.0, boom),
        ]
    }
});

// ─── 8. The quiet cup ────────────────────────────────────────────────────
scene!(Cup, "s08_cup.wav", D8, CAP8, |t, ctx| {
    let safe = c(7.94);
    if t < safe {
        let lift = c(5.34);
        let out = c(5.98);
        let up = 90.0 * ease(t, lift, 0.3);
        vec![
            splash(t, 450.0, 760.0 - up, out),
            piece(ctx, t, "cup.png", 510.0, 960.0 - up, 620.0, 0.0, 0.0, 20),
            title(t, "HÂM NƯỚC CŨNG NGUY HIỂM", 8),
            if t < lift { note_c(t, "nóng quá mức sôi", 540.0, 520.0, 92.0, -2.0, c(2.70), ARROW) } else { empty() },
            if t < lift { note(t, "mà vẫn im re", 540.0, 1400.0, 96.0, 2.0, c(4.04)) } else { empty() },
            stamp(t, "coi chừng bỏng!", 540.0, 1450.0, 840.0, 112.0, -2.0, c(6.86)),
        ]
    } else {
        let pour = c(8.62);
        let grains: Vec<Svgr> = (0..26u32)
            .map(|i| {
                let u = ((t - pour) * 1.3 + hash(i, 51)).max(0.0).fract();
                fframes::svgr!(<circle cx={420.0 + 130.0 * hash(i, 52)} cy={640.0 + 250.0 * u} r={5.0 + 4.0 * hash(i, 53)} fill="#5B2F14" />)
            })
            .collect();
        vec![
            piece(ctx, t, "cup.png", 540.0, 1010.0, 500.0, 0.0, safe, 21),
            fade(ease(t, pour, 0.2), fframes::svgr!(<g>{grains}</g>)),
            piece(ctx, t, "coffee.png", 690.0, 560.0, 620.0, -4.0, pour - 0.1, 22),
            title(9.0, "LÀM SAO CHO AN TOÀN?", 8),
            stamp(t, "bỏ vào trước khi hâm", 540.0, 1380.0, 960.0, 96.0, -2.0, c(9.42)),
            note(t, "đừng hâm quá lâu", 540.0, 1510.0, 80.0, 0.0, c(10.60)),
        ]
    }
});

// ─── 9. The man with the melted candy ────────────────────────────────────
scene!(Spencer, "s09_spencer.wav", D9, CAP9, |t, ctx| {
    let tale = c(3.92);
    let corn = c(10.20);
    let egg = c(12.20);
    let mut v = if t < tale {
        vec![
            piece(ctx, t, "engineer.png", 540.0, 820.0, 760.0, 0.0, 0.0, 23),
            title(t, "AI NGHĨ RA LÒ VI SÓNG?", 9),
            note(t, "nghỉ học từ nhỏ", 540.0, 1400.0, 100.0, -2.0, c(1.96)),
        ]
    } else if t < corn {
        let candy = c(8.02);
        vec![
            piece(ctx, t, "tube.png", 210.0, 900.0, 320.0, 0.0, c(7.14) - 0.2, 24),
            piece(ctx, t, "engineer.png", 740.0, 850.0, 580.0, 0.0, tale, 23),
            wave(t, 340.0, 720.0, 560.0, 720.0, c(7.14) + 0.2),
            wave(t, 340.0, 860.0, 560.0, 860.0, c(7.14) + 0.3),
            title(9.0, "THANH KẸO TRONG TÚI", 9),
            stamp(t, "khoảng 1945", 300.0, 470.0, 480.0, 84.0, -4.0, c(4.82)),
            piece(ctx, t, "candy.png", 480.0, 1370.0, 420.0, 0.0, candy, 25),
            arrow(t, 640.0, 1250.0, 800.0, 850.0, c(8.70)),
            note_c(t, "chảy ra!", 890.0, 1400.0, 88.0, 3.0, c(9.06), ARROW),
        ]
    } else if t < egg {
        let pop = c(11.32);
        vec![
            piece(ctx, t, "popcorn.png", 540.0, 880.0, 860.0, 0.0, corn, 26),
            puffs(t, 540.0, 800.0, 0.0, -420.0, 900.0, 40.0, 22, pop, 99.0),
            title(9.0, "THỬ VỚI HẠT BẮP", 9),
            stamp(t, "bắp nổ!", 540.0, 1400.0, 520.0, 120.0, -3.0, pop),
        ]
    } else {
        let boom = c(13.52);
        vec![
            piece(ctx, t, "man.png", 820.0, 890.0, 360.0, 0.0, egg, 27),
            if t < boom { piece(ctx, t, "egg.png", 330.0, 620.0, 300.0, 0.0, egg + 0.2, 28) } else { empty() },
            burst(ctx, t, "burst.png", 400.0, 600.0, 640.0, boom, 0.25, 29),
            title(9.0, "THỬ VỚI QUẢ TRỨNG", 9),
            stamp(t, "nổ ngay vào mặt!", 540.0, 1470.0, 880.0, 108.0, -2.0, c(14.06)),
        ]
    };
    v.push(credit("Hình minh họa"));
    v
});

// ─── 10. Two dollars ─────────────────────────────────────────────────────
scene!(End, "s10_end.wav", D10, CAP10, |t, ctx| {
    let him = c(3.46);
    let mut v = if t < him {
        let tall = c(1.16);
        vec![
            piece(ctx, t, "cabinet.png", 420.0, 830.0, 460.0, 0.0, 0.0, 30),
            piece(ctx, t, "man.png", 820.0, 850.0, 310.0, 0.0, 0.3, 31),
            title(t, "CÁI LÒ ĐẦU TIÊN", 10),
            fade(ease(t, tall, 0.3), fframes::svgr!(<g stroke={ARROW} stroke-width="12" stroke-linecap="round"><line x1="120" y1="420" x2="120" y2="1240" /><line x1="85" y1="420" x2="155" y2="420" /><line x1="85" y1="1240" x2="155" y2="1240" /></g>)),
            note_c(t, "gần 2 mét", 290.0, 1400.0, 92.0, -2.0, tall, ARROW),
            note_c(t, "hơn 300 ký", 790.0, 1400.0, 92.0, 2.0, c(2.32), ARROW),
        ]
    } else {
        vec![
            piece(ctx, t, "engineer.png", 540.0, 780.0, 700.0, 0.0, him, 32),
            title(9.0, "CÒN ÔNG THÌ SAO?", 10),
            note(t, "không được chia tiền", 540.0, 1290.0, 92.0, -2.0, c(4.04)),
            stamp(t, "thưởng 2 đô la", 540.0, 1460.0, 780.0, 116.0, -2.0, c(6.20)),
        ]
    };
    v.push(credit("Hình minh họa"));
    v
});

// ─── The video ───────────────────────────────────────────────────────────
pub struct FframesVidVideo<'a> {
    pub media: &'a FframesVidMedia,
    s1: Hook,
    s2: Wave,
    s3: Water,
    s4: Bowl,
    s5: Outside,
    s6: Plate,
    s7: Never,
    s8: Cup,
    s9: Spencer,
    s10: End,
}

impl<'a> FframesVidVideo<'a> {
    pub fn new(media: &'a FframesVidMedia, _title: &str) -> Self {
        Self { media, s1: Hook, s2: Wave, s3: Water, s4: Bowl, s5: Outside, s6: Plate, s7: Never, s8: Cup, s9: Spencer, s10: End }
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
            &self.s10,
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
