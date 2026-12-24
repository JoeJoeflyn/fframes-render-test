//! Sao chim đậu trên dây điện mà không bị giật?: Vox-style paper collage, 1080x1920 @ 30 fps.
//! Flow cutouts on kraft paper, stepped (10 fps) motion. Amber dots are always the current.
//! lib.rs is generated from lib.rs.in by ../fill.py: cues are scene-local seconds = 0.15 s audio offset + Whisper t0
//! (apps/tech-short/timings/chim-day-dien-vox.json). Edit lib.rs.in, not lib.rs.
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
        "eagle.png" => (672.0, 264.0),
        "fall.jpg" => (952.0, 1251.0),
        "heli.jpg" => (952.0, 1221.0),
        "pole.png" => (204.0, 680.0),
        "reach.png" => (177.0, 677.0),
        "sparrow.png" => (496.0, 380.0),
        "stand.png" => (226.0, 625.0),
        "suit.png" => (226.0, 625.0),
        "walker.png" => (313.0, 618.0),
        "worker.jpg" => (952.0, 1003.0),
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
const D1: f32 = 8.00 + VO + TAIL;
const D2: f32 = 6.96 + VO + TAIL;
const D3: f32 = 6.64 + VO + TAIL;
const D4: f32 = 7.92 + VO + TAIL;
const D5: f32 = 7.60 + VO + TAIL;
const D6: f32 = 10.26 + VO + TAIL;
const D7: f32 = 8.24 + VO + TAIL;
const D8: f32 = 11.68 + VO + TAIL;
const D9: f32 = 13.13 + VO + TAIL;
const D10: f32 = 11.49 + VO + TAIL;

const CAP1: &[(f32, &str)] = &[
    (0.00, "Người mà chạm vào dây điện cao thế là chết."),
    (2.56, "Vậy mà ngày nào cũng có mấy con chim đậu trên đó, đứng rỉa lông như không có chuyện gì."),
    (6.74, "Chân chim có gì đặc biệt hả?"),
];
const CAP2: &[(f32, &str)] = &[
    (0.00, "Không có gì đặc biệt hết."),
    (1.42, "Chân chim vẫn dẫn điện, và sợi dây nó đang đậu thường không hề có vỏ bọc."),
    (5.56, "Nó không sao là nhờ chỗ nó đứng."),
];
const CAP3: &[(f32, &str)] = &[
    (0.00, "Bạn cứ nghĩ tới nước."),
    (1.30, "Nước chỉ chảy từ chỗ cao xuống chỗ thấp."),
    (3.20, "Điện cũng vậy, phải có một đầu cao, một đầu thấp thì điện mới chạy."),
];
const CAP4: &[(f32, &str)] = &[
    (0.00, "Con chim đậu hai chân trên cùng một sợi dây, nên hai chân nó cao bằng nhau."),
    (4.14, "Không có chênh lệch thì điện không chạy qua người nó, mà cứ đi tiếp theo sợi dây."),
];
const CAP5: &[(f32, &str)] = &[
    (0.00, "Còn bạn thì đứng dưới đất, mà đất là chỗ thấp."),
    (2.40, "Bạn đưa tay chạm vào dây thì một đầu cao, một đầu thấp,"),
    (5.60, "và điện chạy thẳng qua người bạn xuống đất."),
];
const CAP6: &[(f32, &str)] = &[
    (0.00, "Con chim cũng vậy."),
    (1.24, "Chỉ cần một cánh chạm sang sợi dây thứ hai, hoặc chạm vào cột sắt, là nó chết ngay."),
    (6.04, "Vì vậy chim lớn như đại bàng hay bị điện giật hơn chim sẻ, do sải cánh của nó dài."),
];
const CAP7: &[(f32, &str)] = &[
    (0.00, "Và có những người làm đúng y như con chim."),
    (2.38, "Họ ngồi ngoài máy bay trực thăng, bay tới sát đường dây mấy trăm nghìn vôn,"),
    (6.34, "rồi dùng tay sửa trong lúc điện vẫn đang chạy."),
];
const CAP8: &[(f32, &str)] = &[
    (0.00, "Trước khi chạm vào, họ đưa một cây gậy kim loại ra, tia điện xẹt một cái."),
    (4.04, "Từ lúc đó, cả người, cả máy bay đều cao bằng sợi dây."),
    (6.92, "Họ còn mặc một bộ đồ có dệt sợi kim loại, để điện chạy ở bên ngoài bộ đồ,"),
    (10.76, "chứ không đi vào người."),
];
const CAP9: &[(f32, &str)] = &[
    (0.00, "Chuyện này cũng có thể cứu mạng bạn."),
    (1.28, "Mùa mưa bão, dây điện đứt rơi xuống đất thì mặt đất xung quanh cũng có điện."),
    (5.26, "Càng gần sợi dây thì càng cao, càng xa thì càng thấp."),
    (8.18, "Bạn bước một bước dài là một chân cao, một chân thấp,"),
    (10.82, "và điện chạy từ chân này qua chân kia."),
];
const CAP10: &[(f32, &str)] = &[
    (0.00, "Cho nên thấy dây điện rơi thì đứng xa ít nhất 10 mét, rồi gọi điện lực."),
    (4.22, "Lỡ đang đứng gần thì đừng chạy."),
    (5.84, "Hãy chụm hai chân lại, nhích từng chút một ra xa, giống như con chim,"),
    (9.72, "lúc nào hai chân cũng đứng sát nhau."),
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

/// Steel rope between two points, `w` thick.
fn rope<'a>(x1: f32, y1: f32, x2: f32, y2: f32, w: f32) -> Svgr<'a> {
    fframes::svgr!(
        <g>
            <line x1={x1} y1={y1} x2={x2} y2={y2} stroke={CREAM} stroke-width={w + 9.0} />
            <line x1={x1} y1={y1} x2={x2} y2={y2} stroke="#55504A" stroke-width={w} />
            <line x1={x1} y1={y1} x2={x2} y2={y2} stroke="#A9A297" stroke-width={w * 0.5} stroke-dasharray="7 10" />
        </g>
    )
}

/// Steel guide rail, a vertical bar centred on x.
fn rail<'a>(x: f32, y1: f32, y2: f32) -> Svgr<'a> {
    fframes::svgr!(
        <g>
            <rect x={x - 25.0} y={y1} width="50" height={y2 - y1} fill={CREAM} filter="url(#sh)" />
            <rect x={x - 18.0} y={y1} width="36" height={y2 - y1} fill="#837C72" />
            <rect x={x - 5.0} y={y1} width="10" height={y2 - y1} fill="#B9B2A6" />
        </g>
    )
}

/// Paper burst where something hits.
fn burst<'a>(t: f32, x: f32, y: f32, r: f32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let e = drop_in(t, at).0;
    let pts: Vec<String> = (0..22)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / 22.0;
            let q = e * if i % 2 == 0 { r } else { r * 0.55 };
            format!("{},{}", x + q * a.cos(), y + q * a.sin())
        })
        .collect();
    let (outer, inner) = (pts.join(" "), format!("translate({x} {y}) scale(0.62) translate({} {})", -x, -y));
    fframes::svgr!(
        <g>
            <polygon points={outer.clone()} fill={ARROW} stroke={CREAM} stroke-width="10" filter="url(#sh)" />
            <g transform={inner}><polygon points={outer} fill="#F2A03D" /></g>
        </g>
    )
}

/// Sparrow with both feet on a wire at `y`.
fn bird<'a>(ctx: &FFramesContext<'a, '_>, t: f32, x: f32, y: f32, w: f32, at: f32, seed: u32) -> Svgr<'a> {
    piece(ctx, t, "sparrow.png", x, y - 156.0 * w / 496.0, w, 0.0, at, seed)
}

/// Current: amber dots running along a path from the high end to the low end.
fn flow<'a>(t: f32, pts: &[(f32, f32)], at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let len = |p: (f32, f32), q: (f32, f32)| (q.0 - p.0).hypot(q.1 - p.1);
    let total: f32 = pts.windows(2).map(|s| len(s[0], s[1])).sum();
    let run = (t - at) * 300.0;
    let dots: Vec<Svgr> = (0..(total / 90.0).ceil() as u32)
        .filter_map(|i| {
            let mut d = (i as f32 * 90.0 + run) % total;
            if d > run * 3.0 + 40.0 {
                return None;
            }
            for s in pts.windows(2) {
                let l = len(s[0], s[1]);
                if d <= l {
                    let (x, y) = (s[0].0 + (s[1].0 - s[0].0) * d / l, s[0].1 + (s[1].1 - s[0].1) * d / l);
                    return Some(fframes::svgr!(<circle cx={x} cy={y} r="15" fill="#F7B23B" stroke={ARROW} stroke-width="6" />));
                }
                d -= l;
            }
            None
        })
        .collect();
    fframes::svgr!(<g>{dots}</g>)
}

/// Brown earth, its surface at `y`.
fn ground<'a>(y: f32) -> Svgr<'a> {
    fframes::svgr!(
        <g>
            <rect x="-60" y={y} width="1200" height={1960.0 - y} fill="#8A6239" filter="url(#sh)" />
            <rect x="-60" y={y} width="1200" height="14" fill="#5E7A35" />
        </g>
    )
}

/// Red marker ring around something.
fn ring<'a>(t: f32, x: f32, y: f32, rx: f32, ry: f32, at: f32) -> Svgr<'a> {
    fade(ease(t, at, 0.25), fframes::svgr!(<ellipse cx={x} cy={y} rx={rx} ry={ry} fill="none" stroke={ARROW} stroke-width="12" />))
}

/// Photo credit, inside the camera layer but above its lowest safe line.
fn credit<'a>(text: &'static str) -> Svgr<'a> {
    fframes::svgr!(<text x="540" y="1800" font-family={TITLE} font-size="26" fill={INK} text-anchor="middle">{text}</text>)
}

/// Street pole whose wire has snapped and lies on the ground at (x2, y2).
fn fallen<'a>(ctx: &FFramesContext<'a, '_>, t: f32, x: f32, y2: f32, x2: f32, at: f32) -> Svgr<'a> {
    let top = y2 - 770.0;
    let p = ease(t, at, 0.35);
    let (mx, my) = (x + 70.0 + (x2 - x - 70.0) * 0.75, top + 60.0 + (y2 - top) * 0.25 * p);
    let (ex, ey) = (1100.0 + (x2 - 1100.0) * p, top + 10.0 + (y2 - top - 10.0) * p);
    let d = format!("M{},{} Q{mx},{my} {ex},{ey}", x + 88.0, top + 10.0);
    fframes::svgr!(
        <g>
            {piece(ctx, t, "pole.png", x, y2 - 385.0, 240.0, 0.0, 0.0, 77)}
            <path d={d.clone()} fill="none" stroke={CREAM} stroke-width="25" stroke-linecap="round" />
            <path d={d} fill="none" stroke="#3B3733" stroke-width="15" stroke-linecap="round" />
            {if p >= 1.0 { burst(t, x2, y2 - 6.0, 62.0, at + 0.35) } else { empty() }}
        </g>
    )
}

// ─── 1. Deadly for us, a perch for them ──────────────────────────────────
scene!(Hook, "s01_hook.wav", D1, CAP1, |t, ctx| {
    let birds = c(2.56);
    let feet = c(6.74);
    let preen = c(4.92);
    if t < birds {
        vec![
            rope(-60.0, 540.0, 1140.0, 540.0, 24.0),
            piece(ctx, t, "reach.png", 480.0, 990.0, 240.0, 0.0, 0.0, 3),
            burst(t, 551.0, 552.0, 105.0, c(0.54)),
            title(t, "SAO CHIM KHÔNG BỊ GIẬT?", 1),
            stamp(t, "chết", 800.0, 900.0, 320.0, 130.0, 5.0, c(1.48)),
            note(t, "dây cao thế", 200.0, 480.0, 60.0, -3.0, c(0.84)),
        ]
    } else if t < feet {
        let hop = if t >= preen { 8.0 * ((t - preen) * 9.0).sin() } else { 0.0 };
        vec![
            rope(-60.0, 760.0, 1140.0, 760.0, 24.0),
            rope(-60.0, 1240.0, 1140.0, 1240.0, 24.0),
            bird(ctx, t, 270.0, 760.0, 400.0, birds, 4),
            bird(ctx, t, 760.0, 760.0, 400.0, c(3.42), 5),
            bird(ctx, t, 520.0, 1240.0 + hop.min(0.0), 460.0, c(3.92), 6),
            title(9.0, "SAO CHIM KHÔNG BỊ GIẬT?", 1),
            note(t, "không sao hết!", 540.0, 1400.0, 84.0, -3.0, c(5.60)),
        ]
    } else {
        vec![
            rope(-60.0, 1130.0, 1140.0, 1130.0, 52.0),
            bird(ctx, t, 460.0, 1130.0, 920.0, feet, 7),
            title(9.0, "SAO CHIM KHÔNG BỊ GIẬT?", 1),
            ring(t, 590.0, 1110.0, 260.0, 100.0, feet + 0.4),
            note_c(t, "có gì đặc biệt?", 560.0, 1370.0, 92.0, -3.0, c(7.34), ARROW),
        ]
    }
});

// ─── 2. The feet are ordinary ────────────────────────────────────────────
scene!(Feet, "s02_feet.wav", D2, CAP2, |t, ctx| {
    let place = c(5.56);
    let hot = c(1.92);
    vec![
        rope(-60.0, 1060.0, 1140.0, 1060.0, 44.0),
        bird(ctx, t, 500.0, 1060.0, 780.0, 0.0, 8),
        title(t, "CHÂN CHIM BÌNH THƯỜNG", 2),
        if t < place { note(t, "chân chim vẫn dẫn điện", 540.0, 400.0, 68.0, -2.0, c(1.42)) } else { empty() },
        if t < place { flow(t, &[(577.0, 1046.0), (600.0, 960.0), (590.0, 860.0)], hot) } else { empty() },
        if t < place { note_c(t, "dây trần", 250.0, 1240.0, 78.0, -3.0, c(2.90), ARROW) } else { empty() },
        if t < place { arrow(t, 250.0, 1170.0, 235.0, 1095.0, c(2.90) + 0.2) } else { empty() },
        if t < place { note_c(t, "không vỏ bọc", 760.0, 1240.0, 78.0, 2.0, c(4.18), ARROW) } else { empty() },
        ring(t, 625.0, 1045.0, 215.0, 85.0, place),
        stamp(t, "nhờ chỗ nó đứng", 540.0, 1310.0, 800.0, 92.0, -2.0, c(6.14)),
    ]
});

// ─── 3. Water needs a drop, so does current ──────────────────────────────
scene!(Water, "s03_water.wav", D3, CAP3, |t, ctx| {
    let same = c(3.20);
    if t < same {
        vec![
            piece(ctx, t, "fall.jpg", 420.0, 880.0, 700.0, -1.5, 0.0, 9),
            title(t, "HÃY NGHĨ TỚI NƯỚC", 3),
            note_c(t, "cao", 910.0, 540.0, 120.0, 3.0, c(1.96), BLUE),
            arrow_c(t, 910.0, 600.0, 910.0, 1160.0, c(1.96) + 0.3, BLUE),
            note_c(t, "thấp", 910.0, 1290.0, 120.0, -3.0, c(2.52), BLUE),
            credit("Ảnh: Nguyen Duc Loi, CC BY 2.0"),
        ]
    } else {
        let go = c(5.98);
        vec![
            rope(190.0, 620.0, 890.0, 1180.0, 40.0),
            flow(t, &[(190.0, 620.0), (890.0, 1180.0)], go),
            title(9.0, "ĐIỆN CŨNG VẬY", 3),
            note_c(t, "đầu cao", 250.0, 540.0, 100.0, -3.0, c(4.40), ARROW),
            note_c(t, "đầu thấp", 800.0, 1320.0, 100.0, 3.0, c(5.40), ARROW),
            note(t, "điện chạy", 740.0, 800.0, 92.0, -3.0, go),
        ]
    }
});

// ─── 4. Two feet on one wire ─────────────────────────────────────────────
scene!(Same, "s04_same.wav", D4, CAP4, |t, ctx| {
    let none = c(4.14);
    let level = c(3.18);
    vec![
        rope(-60.0, 1040.0, 1140.0, 1040.0, 44.0),
        flow(t, &[(-40.0, 1040.0), (1120.0, 1040.0)], none),
        bird(ctx, t, 480.0, 1040.0, 780.0, 0.0, 10),
        title(t, "HAI CHÂN, MỘT SỢI DÂY", 4),
        if t < none { arrow(t, 470.0, 1200.0, 540.0, 1085.0, c(0.62)) } else { empty() },
        if t < none { arrow(t, 770.0, 1200.0, 665.0, 1085.0, c(0.62) + 0.2) } else { empty() },
        if t < none { stamp(t, "cao bằng nhau", 600.0, 1310.0, 720.0, 98.0, -2.0, level) } else { empty() },
        cross(t, 500.0, 760.0, 120.0, c(5.18)),
        note_c(t, "không qua người nó", 540.0, 400.0, 74.0, -2.0, c(5.18), ARROW),
        note(t, "đi tiếp theo dây", 540.0, 1240.0, 92.0, -2.0, c(6.76)),
        arrow_c(t, 260.0, 1310.0, 830.0, 1310.0, c(6.76) + 0.2, INK),
    ]
});

// ─── 5. You stand on the ground ──────────────────────────────────────────
scene!(You, "s05_you.wav", D5, CAP5, |t, ctx| {
    let touch = c(3.06);
    let run = c(5.90);
    let up = 40.0 * (1.0 - ease(t, touch - 0.1, 0.2));
    vec![
        ground(1450.0),
        rope(-60.0, 520.0, 1140.0, 520.0, 26.0),
        piece(ctx, t, "reach.png", 480.0, 985.0 + up * 0.6, 245.0, 0.0, 0.0, 12),
        burst(t, 553.0, 535.0, 78.0, touch),
        flow(t, &[(553.0, 540.0), (548.0, 640.0), (515.0, 760.0), (480.0, 900.0), (475.0, 1150.0), (480.0, 1440.0), (480.0, 1530.0)], run),
        title(t, "CÒN BẠN THÌ SAO?", 5),
        note_c(t, "đất: chỗ thấp", 800.0, 1420.0, 72.0, 0.0, c(1.50), ARROW),
        note_c(t, "đầu cao", 860.0, 640.0, 92.0, 2.0, c(3.96), ARROW),
        arrow(t, 860.0, 575.0, 860.0, 545.0, c(3.96) + 0.1),
        note_c(t, "đầu thấp", 840.0, 1310.0, 92.0, -2.0, c(4.92), ARROW),
        stamp(t, "điện qua người", 780.0, 980.0, 500.0, 66.0, 3.0, c(6.60)),
    ]
});

// ─── 6. One wing is enough ───────────────────────────────────────────────
scene!(Wing, "s06_wing.wav", D6, CAP6, |t, ctx| {
    let second = c(2.26);
    let steel = c(4.04);
    let big = c(6.04);
    if t < big {
        vec![
            rope(500.0, 300.0, 500.0, 1560.0, 26.0),
            rope(868.0, 300.0, 868.0, 1560.0, 26.0),
            if t >= steel - 0.35 { rail(135.0, 300.0, 1560.0) } else { empty() },
            piece(ctx, t, "eagle.png", 500.0, 880.0, 760.0, 0.0, 0.0, 13),
            title(t, "CHẠM THÊM LÀ CHẾT", 6),
            note(t, "dây 1", 610.0, 440.0, 70.0, 0.0, 0.3),
            note(t, "dây 2", 975.0, 440.0, 70.0, 0.0, c(2.10)),
            flow(t, &[(500.0, 900.0), (680.0, 850.0), (868.0, 775.0)], second),
            burst(t, 868.0, 775.0, 85.0, second),
            note_c(t, "cột sắt", 270.0, 440.0, 66.0, 0.0, steel, ARROW),
            flow(t, &[(500.0, 900.0), (320.0, 850.0), (135.0, 775.0)], steel),
            burst(t, 135.0, 775.0, 85.0, steel),
            stamp(t, "chết ngay", 500.0, 1290.0, 560.0, 116.0, -2.0, c(4.60)),
        ]
    } else {
        let far = c(9.16);
        vec![
            rope(110.0, 300.0, 110.0, 1560.0, 26.0),
            rope(970.0, 300.0, 970.0, 1560.0, 26.0),
            piece(ctx, t, "eagle.png", 540.0, 760.0, 900.0, 0.0, big, 14),
            piece(ctx, t, "sparrow.png", 540.0, 1230.0, 230.0, 0.0, c(8.12), 15),
            title(9.0, "SẢI CÁNH DÀI DỄ CHẾT", 6),
            note(t, "đại bàng", 540.0, 500.0, 88.0, -2.0, c(6.86)),
            note(t, "chim sẻ", 540.0, 1420.0, 80.0, 2.0, c(8.12)),
            burst(t, 110.0, 632.0, 80.0, far),
            burst(t, 970.0, 632.0, 80.0, far + 0.1),
            note_c(t, "chạm tới cả hai dây", 540.0, 1010.0, 76.0, -2.0, far + 0.2, ARROW),
        ]
    }
});

// ─── 7. People who do the same ───────────────────────────────────────────
scene!(Heli, "s07_heli.wav", D7, CAP7, |t, ctx| {
    let fly = c(2.38);
    let fix = c(6.34);
    if t < fly {
        vec![
            rope(-60.0, 1040.0, 1140.0, 1040.0, 44.0),
            bird(ctx, t, 500.0, 1040.0, 720.0, 0.0, 16),
            title(t, "NGƯỜI LÀM Y NHƯ CHIM", 7),
            note(t, "có người làm y như nó", 540.0, 1290.0, 80.0, -2.0, c(0.82)),
        ]
    } else if t < fix {
        vec![
            piece(ctx, t, "heli.jpg", 540.0, 930.0, 860.0, 1.0, fly, 17),
            title(9.0, "NGƯỜI LÀM Y NHƯ CHIM", 7),
            ring(t, 357.0, 582.0, 150.0, 90.0, c(2.88)),
            stamp(t, "mấy trăm nghìn vôn", 540.0, 1450.0, 860.0, 84.0, -2.0, c(5.10)),
            credit("Ảnh minh họa: minicooper93402, CC BY 2.0"),
        ]
    } else {
        vec![
            piece(ctx, t, "worker.jpg", 540.0, 890.0, 960.0, -1.0, fix, 18),
            title(9.0, "NGƯỜI LÀM Y NHƯ CHIM", 7),
            ring(t, 590.0, 800.0, 130.0, 110.0, fix + 0.5),
            note_c(t, "sửa bằng tay", 300.0, 620.0, 72.0, -3.0, fix + 0.6, CREAM),
            stamp(t, "điện vẫn đang chạy", 540.0, 1460.0, 860.0, 88.0, -2.0, c(7.36)),
            credit("Ảnh minh họa: Western Area Power Administration, CC BY 2.0"),
        ]
    }
});

// ─── 8. The wand and the metal suit ──────────────────────────────────────
scene!(Suit, "s08_suit.wav", D8, CAP8, |t, ctx| {
    let wand = c(1.54);
    let zap = c(2.82);
    let even = c(4.04);
    let suit = c(6.92);
    if t < suit {
        let p = ease(t, wand, 0.4);
        let (ex, ey) = (640.0 + 60.0 * p, 760.0 - 235.0 * p);
        vec![
            rope(-60.0, 510.0, 1140.0, 510.0, 28.0),
            if t >= wand { fframes::svgr!(<g>
                <line x1="640" y1="800" x2={ex} y2={ey} stroke={CREAM} stroke-width="28" stroke-linecap="round" />
                <line x1="640" y1="800" x2={ex} y2={ey} stroke="#8E959C" stroke-width="16" stroke-linecap="round" />
            </g>) } else { empty() },
            piece(ctx, t, "worker.jpg", 540.0, 1090.0, 620.0, 1.0, 0.0, 19),
            title(t, "TRƯỚC KHI CHẠM VÀO", 8),
            if t < even { note(t, "gậy kim loại", 300.0, 690.0, 70.0, -4.0, wand) } else { empty() },
            burst(t, 700.0, 518.0, if t < even { 110.0 } else { 60.0 }, zap),
            if t < even { note_c(t, "xẹt!", 890.0, 660.0, 110.0, 6.0, c(3.09), ARROW) } else { empty() },
            stamp(t, "người = máy bay = dây", 540.0, 1450.0, 900.0, 74.0, -2.0, c(4.54)),
            note_c(t, "cao bằng nhau", 300.0, 680.0, 72.0, -3.0, c(5.62), ARROW),
            credit("Ảnh minh họa: Western Area Power Administration, CC BY 2.0"),
        ]
    } else {
        let out = c(9.18);
        vec![
            rope(-60.0, 390.0, 1140.0, 390.0, 28.0),
            piece(ctx, t, "suit.png", 540.0, 960.0, 370.0, 0.0, suit, 20),
            title(9.0, "BỘ ĐỒ CÓ SỢI KIM LOẠI", 8),
            if t < out { note(t, "có dệt", 190.0, 800.0, 84.0, -3.0, c(7.88)) } else { empty() },
            if t < out { note(t, "sợi", 190.0, 890.0, 84.0, -3.0, c(7.88)) } else { empty() },
            if t < out { note(t, "kim loại", 190.0, 980.0, 84.0, -3.0, c(7.88)) } else { empty() },
            if t < out { arrow(t, 330.0, 870.0, 420.0, 850.0, c(7.88) + 0.2) } else { empty() },
            flow(t, &[(480.0, 390.0), (440.0, 590.0), (335.0, 700.0), (325.0, 1060.0), (410.0, 1120.0), (415.0, 1470.0)], out),
            flow(t, &[(600.0, 390.0), (640.0, 590.0), (745.0, 700.0), (755.0, 1060.0), (670.0, 1120.0), (665.0, 1470.0)], out),
            note_c(t, "chạy bên", 170.0, 860.0, 66.0, -3.0, out, ARROW),
            note_c(t, "ngoài", 170.0, 930.0, 66.0, -3.0, out, ARROW),
            note_c(t, "không vào", 910.0, 860.0, 62.0, 3.0, c(10.76), ARROW),
            note_c(t, "người", 910.0, 930.0, 62.0, 3.0, c(10.76), ARROW),
        ]
    }
});

// ─── 9. A fallen wire makes the ground steep ─────────────────────────────
scene!(Ground, "s09_ground.wav", D9, CAP9, |t, ctx| {
    let storm = c(1.28);
    let down = c(3.00);
    let near = c(5.26);
    let step = c(8.18);
    let run = c(11.20);
    let gy = 1400.0;
    let rain: Vec<Svgr> = if t < storm { vec![] } else {
        (0..26).map(|i| {
            let k = (t * 10.0) as u32;
            let (x, y) = (1160.0 * hash(i, k), 310.0 + 1000.0 * hash(i + 50, k));
            fframes::svgr!(<line x1={x} y1={y} x2={x - 22.0} y2={y + 84.0} stroke={BLUE} stroke-width="5" stroke-linecap="round" opacity="0.4" />)
        }).collect()
    };
    // how "high" the ground is, falling away from the wire
    let bars: Vec<Svgr> = (0..7).map(|i| {
        let h = 330.0 * 0.66f32.powi(i) * ease(t, near + 0.12 * i as f32, 0.3);
        let x = 330.0 + 105.0 * i as f32;
        fframes::svgr!(<rect x={x} y={gy - h} width="92" height={h} fill={HEAT} opacity={if t < step { 0.85 } else { 0.4 }} />)
    }).collect();
    vec![
        fframes::svgr!(<g>{rain}</g>),
        if t >= near { fframes::svgr!(<g>{bars}</g>) } else { empty() },
        ground(gy),
        fallen(ctx, t, 150.0, gy, 330.0, down),
        title(t, "CHUYỆN NÀY CỨU MẠNG BẠN", 9),
        if t < near { note_c(t, "đất cũng có điện", 680.0, 1330.0, 76.0, -2.0, c(3.64), ARROW) } else { empty() },
        if t >= near && t < step { note_c(t, "gần: cao", 520.0, 1000.0, 88.0, -3.0, near, ARROW) } else { empty() },
        if t < step { note_c(t, "xa: thấp", 850.0, 1240.0, 88.0, 3.0, c(7.00), ARROW) } else { empty() },
        piece(ctx, t, "walker.png", 690.0, gy - 325.0, 335.0, 0.0, step, 21),
        flow(t, &[(570.0, gy), (590.0, 1290.0), (665.0, 1090.0), (700.0, 1060.0), (735.0, 1100.0), (800.0, 1290.0), (815.0, gy)], run),
        note_c(t, "chân cao", 480.0, 1500.0, 80.0, -2.0, c(9.54), CREAM),
        note_c(t, "chân thấp", 860.0, 1500.0, 80.0, 2.0, c(10.24), CREAM),
    ]
});

// ─── 10. Shuffle like a bird ─────────────────────────────────────────────
scene!(Shuffle, "s10_shuffle.wav", D10, CAP10, |t, ctx| {
    let close = c(4.22);
    let tiny = c(5.84);
    let like = c(8.74);
    let gy = 1400.0;
    if t < close {
        let far = c(2.21);
        vec![
            ground(gy),
            fallen(ctx, t, 150.0, gy, 330.0, -1.0),
            piece(ctx, t, "stand.png", 930.0, gy - 262.0, 195.0, 0.0, c(1.40), 22),
            title(t, "THẤY DÂY ĐIỆN RƠI", 10),
            arrow_c(t, 600.0, 1300.0, 400.0, 1300.0, far, INK),
            arrow_c(t, 600.0, 1300.0, 810.0, 1300.0, far, INK),
            note_c(t, "ít nhất 10 mét", 610.0, 1250.0, 64.0, -2.0, c(1.70), ARROW),
            stamp(t, "gọi điện lực", 640.0, 640.0, 640.0, 104.0, -2.0, c(3.10)),
        ]
    } else if t < tiny {
        let no = c(4.98);
        vec![
            ground(gy),
            fallen(ctx, t, 150.0, gy, 330.0, -1.0),
            piece(ctx, t, "walker.png", 720.0, gy - 370.0, 380.0, 0.0, close, 23),
            title(9.0, "LỠ ĐANG ĐỨNG GẦN", 10),
            cross(t, 720.0, 1030.0, 230.0, no),
            stamp(t, "đừng chạy!", 640.0, 560.0, 640.0, 120.0, -2.0, no),
        ]
    } else if t < like {
        let go = c(7.10);
        let n = ((t - go).max(0.0) / 0.4).floor();
        let x = 470.0 + 34.0 * n + 34.0 * (((t - go).max(0.0) / 0.4 - n) * 2.5).min(1.0);
        vec![
            ground(gy),
            fallen(ctx, t, 60.0, gy, 200.0, -1.0),
            piece(ctx, t, "stand.png", x, gy - 470.0, 348.0, 0.0, tiny, 24),
            title(9.0, "CHỤM HAI CHÂN LẠI", 10),
            ring(t, x, gy - 45.0, 125.0, 70.0, tiny + 0.3),
            note_c(t, "nhích", 890.0, 700.0, 84.0, -3.0, go, ARROW),
            note_c(t, "từng chút", 890.0, 790.0, 66.0, -3.0, go, ARROW),
            arrow_c(t, 700.0, 1500.0, 960.0, 1500.0, go + 0.3, CREAM),
        ]
    } else {
        vec![
            ground(gy),
            rope(520.0, 1040.0, 1140.0, 1040.0, 30.0),
            piece(ctx, t, "stand.png", 270.0, gy - 470.0, 348.0, 0.0, like, 24),
            bird(ctx, t, 770.0, 1040.0, 500.0, like, 25),
            title(9.0, "GIỐNG NHƯ CON CHIM", 10),
            ring(t, 270.0, gy - 45.0, 125.0, 70.0, c(9.72)),
            ring(t, 850.0, 1030.0, 140.0, 62.0, c(9.72) + 0.1),
            stamp(t, "hai chân sát nhau", 660.0, 1290.0, 740.0, 80.0, -2.0, c(10.70)),
        ]
    }
});

// ─── The video ───────────────────────────────────────────────────────────
pub struct FframesVidVideo<'a> {
    pub media: &'a FframesVidMedia,
    s1: Hook,
    s2: Feet,
    s3: Water,
    s4: Same,
    s5: You,
    s6: Wing,
    s7: Heli,
    s8: Suit,
    s9: Ground,
    s10: Shuffle,
}

impl<'a> FframesVidVideo<'a> {
    pub fn new(media: &'a FframesVidMedia, _title: &str) -> Self {
        Self { media, s1: Hook, s2: Feet, s3: Water, s4: Same, s5: You, s6: Wing, s7: Heli, s8: Suit, s9: Ground, s10: Shuffle }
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
