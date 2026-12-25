//! Túi khí xe hơi bung nhanh hơn cái chớp mắt bằng cách nào?: Vox-style paper collage, 1080x1920 @ 30 fps.
//! Flow cutouts on kraft paper, stepped (10 fps) motion. White is always the airbag and its gas, red marker is the warning.
//! lib.rs is generated from lib.rs.in by ../fill.py: cues are scene-local seconds = 0.15 s audio offset + Whisper t0
//! (apps/tech-short/timings/tui-khi-vox.json). Edit lib.rs.in, not lib.rs.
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
        "bag.png" => (356.0, 358.0),
        "bagside.png" => (353.0, 353.0),
        "ball.png" => (332.0, 331.0),
        "belt.png" => (637.0, 146.0),
        "boy.png" => (412.0, 359.0),
        "can.png" => (342.0, 280.0),
        "car.png" => (617.0, 233.0),
        "column.png" => (363.0, 352.0),
        "crash.png" => (619.0, 231.0),
        "driver.png" => (518.0, 358.0),
        "family.png" => (627.0, 354.0),
        "father.png" => (356.0, 389.0),
        "head.png" => (335.0, 346.0),
        "oldcar.png" => (678.0, 266.0),
        "open.png" => (388.0, 296.0),
        "patent.png" => (691.0, 538.0),
        "pills.png" => (356.0, 277.0),
        "powder.png" => (518.0, 311.0),
        "pump.png" => (252.0, 322.0),
        "rock.png" => (484.0, 352.0),
        "sensor.png" => (304.0, 251.0),
        "shut.png" => (391.0, 292.0),
        "wheel.png" => (356.0, 360.0),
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
const D1: f32 = 6.72 + VO + TAIL;
const D2: f32 = 9.28 + VO + TAIL;
const D3: f32 = 9.04 + VO + TAIL;
const D4: f32 = 9.56 + VO + TAIL;
const D5: f32 = 6.00 + VO + TAIL;
const D6: f32 = 10.16 + VO + TAIL;
const D7: f32 = 9.83 + VO + TAIL;
const D8: f32 = 10.67 + VO + TAIL;
const D9: f32 = 19.85 + VO + TAIL;
const D10: f32 = 10.18 + VO + TAIL;

const CAP1: &[(f32, &str)] = &[
    (0.00, "Bạn chớp mắt một cái."),
    (1.62, "Chừng đó thời gian là đủ để cái túi khí trong xe hơi bung ra và căng phồng."),
    (5.42, "Làm sao nó nhanh được như vậy?"),
];
const CAP2: &[(f32, &str)] = &[
    (0.00, "Trước hết, vì sao xe cần túi khí?"),
    (2.28, "Khi xe đụng mạnh, chiếc xe dừng lại ngay,"),
    (4.20, "nhưng người ngồi trong xe thì vẫn lao tới trước."),
    (6.68, "Không có gì cản lại, đầu bạn sẽ đập thẳng vào tay lái."),
];
const CAP3: &[(f32, &str)] = &[
    (0.00, "Trong xe có một bộ phận nhỏ, lúc nào cũng canh xem xe có bị dừng lại quá đột ngột không."),
    (4.66, "Bạn thắng gấp thì nó vẫn để yên."),
    (6.58, "Nhưng nếu xe đụng mạnh, nó báo cho túi khí ngay lập tức."),
];
const CAP4: &[(f32, &str)] = &[
    (0.00, "Túi khí không được bơm bằng máy bơm, vì bơm thì chậm quá."),
    (2.74, "Phía sau túi có một cái hộp nhỏ, thường chứa những viên hóa chất."),
    (6.06, "Có điện chạy vào, mấy viên này cháy rất nhanh và tạo ra rất nhiều khí."),
];
const CAP5: &[(f32, &str)] = &[
    (0.00, "Khí tràn vào, túi bung ra khỏi tay lái và căng phồng."),
    (3.26, "Từ lúc xe đụng tới lúc túi căng, chưa tới một phần mười giây."),
];
const CAP6: &[(f32, &str)] = &[
    (0.00, "Nhưng túi khí không được căng cứng mãi,"),
    (1.96, "vì đập đầu vào một quả bóng căng cứng thì cũng đau."),
    (4.44, "Cho nên phía sau túi có mấy cái lỗ."),
    (6.52, "Khi đầu bạn chạm vào, khí thoát ra ngoài, túi xẹp dần và đỡ lấy bạn."),
];
const CAP7: &[(f32, &str)] = &[
    (0.00, "Sau khi túi bung, trong xe thường có bụi trắng bay mù mịt, nhìn giống như khói."),
    (4.46, "Phần lớn đó là bột, giống phấn em bé."),
    (6.74, "Người ta rắc vào để túi không bị dính khi gấp lại suốt nhiều năm."),
];
const CAP8: &[(f32, &str)] = &[
    (0.00, "Túi khí bung rất mạnh, nên ngồi sai cách thì chính nó làm bạn bị thương."),
    (3.66, "Hãy luôn thắt dây an toàn, và ngồi sao cho ngực cách tay lái ít nhất 25 xăng ti mét."),
    (8.28, "Trẻ em từ 12 tuổi trở xuống thì nên ngồi ghế sau."),
];
const CAP9: &[(f32, &str)] = &[
    (0.00, "Một trong những người đầu tiên nghĩ ra túi khí là một người cha ở Mỹ."),
    (3.54, "Năm 1952, ông lái xe chở vợ và con gái 7 tuổi đi chơi,"),
    (7.56, "thì thấy một tảng đá lớn nằm giữa đường."),
    (9.46, "Ông thắng gấp, bẻ lái, và xe lao xuống mương."),
    (12.38, "Lúc đó, cả hai vợ chồng cùng đưa tay ra đỡ cho con khỏi đập đầu."),
    (15.86, "Trên đường về, ông cứ nghĩ mãi: sao không có thứ gì trong xe làm được việc đó?"),
];
const CAP10: &[(f32, &str)] = &[
    (0.00, "Năm 1953, ông được cấp bằng sáng chế."),
    (3.02, "Nhưng lúc đó chưa hãng xe nào chịu làm, nên ông gần như không kiếm được đồng nào."),
    (7.12, "Còn bây giờ, xe hơi mới hầu như chiếc nào cũng có túi khí."),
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

// ─── 1. Faster than a blink ──────────────────────────────────────────────
scene!(Hook, "s01_hook.wav", D1, CAP1, |t, ctx| {
    let blink = c(0.21);
    let shut = t >= blink && t < blink + 0.3;
    vec![
        piece(ctx, t, if shut { "shut.png" } else { "open.png" }, 540.0, 610.0, 580.0, 0.0, 0.0, 3),
        piece(ctx, t, "wheel.png", 540.0, 1180.0, 560.0, 0.0, c(1.62), 4),
        burst(ctx, t, "bag.png", 540.0, 1180.0, 640.0, c(3.84), 0.2, 5),
        title(t, "NHANH HƠN CHỚP MẮT", 1),
        note_c(t, "?", 945.0, 1240.0, 230.0, 8.0, c(5.42), ARROW),
    ]
});

// ─── 2. The car stops, the people do not ─────────────────────────────────
scene!(Why, "s02_why.wav", D2, CAP2, |t, ctx| {
    let hit = c(2.58);
    let on = c(4.20);
    if t < on {
        let x = 330.0 + 100.0 * ((t / hit).clamp(0.0, 1.0)).powi(3);
        vec![
            fframes::svgr!(<rect x="872" y="640" width="130" height="470" rx="6" fill="#8E8478" stroke={CREAM} stroke-width="12" filter="url(#sh)" />),
            fframes::svgr!(<path d="M60,1112 L1020,1112" stroke={INK} stroke-width="10" stroke-linecap="round" opacity="0.6" />),
            piece(ctx, t, if t >= hit { "crash.png" } else { "car.png" }, x, 950.0, 860.0, 0.0, 0.0, 6),
            bang(t, 872.0, 940.0, 90.0, hit),
            title(t, "VÌ SAO CẦN TÚI KHÍ?", 2),
            stamp(t, "xe dừng lại ngay", 540.0, 1370.0, 880.0, 96.0, -2.0, c(3.32)),
        ]
    } else {
        let go = ease(t, c(5.62), 0.5);
        let bump = ease(t, c(8.20), 0.2);
        vec![
            piece(ctx, t, "column.png", 770.0, 1000.0, 560.0, 0.0, -1.0, 7),
            piece(ctx, t, "head.png", 250.0 + 90.0 * go + 90.0 * bump, 830.0, 580.0, 4.0 * go + 5.0 * bump, on, 8),
            arrow(t, 190.0, 450.0, 560.0, 450.0, c(5.62)),
            title(9.0, "NGƯỜI VẪN LAO TỚI", 2),
            bang(t, 760.0, 730.0, 60.0, c(8.20) + 0.15),
            stamp(t, "đập vào tay lái", 540.0, 1400.0, 820.0, 96.0, -2.0, c(8.60)),
        ]
    }
});

// ─── 3. The part that watches ────────────────────────────────────────────
scene!(Sensor, "s03_sensor.wav", D3, CAP3, |t, ctx| {
    let brake = c(4.66);
    let crash = c(6.58);
    if t < brake {
        vec![
            piece(ctx, t, "car.png", 540.0, 1120.0, 920.0, 0.0, 0.0, 9),
            piece(ctx, t, "sensor.png", 540.0, 640.0, 480.0, 0.0, c(0.80), 10),
            arrow(t, 555.0, 845.0, 585.0, 985.0, c(0.80) + 0.4),
            title(t, "AI BÁO CHO TÚI KHÍ?", 3),
            note(t, "lúc nào cũng canh", 540.0, 1385.0, 84.0, -2.0, c(1.74)),
        ]
    } else {
        let tell = c(7.58);
        vec![
            piece(ctx, t, "car.png", 330.0, 590.0, 560.0, 0.0, brake, 9),
            piece(ctx, t, "wheel.png", 850.0, 590.0, 320.0, 0.0, brake + 0.15, 11),
            title(9.0, "THẮNG GẤP HAY ĐỤNG?", 3),
            note(t, "thắng gấp", 330.0, 780.0, 76.0, -2.0, brake + 0.1),
            note(t, "để yên", 850.0, 840.0, 76.0, 2.0, c(5.88)),
            if t >= crash { rule(80.0, 885.0, 1000.0, 885.0) } else { empty() },
            piece(ctx, t, "crash.png", 330.0, 1100.0, 560.0, 0.0, crash, 12),
            note_c(t, "đụng mạnh", 330.0, 1300.0, 76.0, -2.0, c(7.18), ARROW),
            piece(ctx, t, "wheel.png", 850.0, 1130.0, 320.0, 0.0, crash + 0.15, 13),
            arrow(t, 400.0, 960.0, 690.0, 1020.0, tell),
            piece(ctx, t, "sensor.png", 330.0, 965.0, 170.0, 0.0, tell - 0.2, 10),
            burst(ctx, t, "bag.png", 850.0, 1130.0, 390.0, c(8.44), 0.2, 14),
            note_c(t, "bung!", 850.0, 1430.0, 90.0, 3.0, c(8.44) + 0.2, ARROW),
        ]
    }
});

// ─── 4. Not pumped: burnt ────────────────────────────────────────────────
scene!(Gas, "s04_gas.wav", D4, CAP4, |t, ctx| {
    let back = c(2.74);
    if t < back {
        vec![
            piece(ctx, t, "pump.png", 540.0, 860.0, 660.0, 0.0, 0.0, 15),
            title(t, "KHÔNG DÙNG MÁY BƠM", 4),
            cross(t, 540.0, 860.0, 300.0, c(0.40)),
            stamp(t, "chậm quá!", 540.0, 1420.0, 620.0, 108.0, -3.0, c(1.86)),
        ]
    } else {
        let pills = c(4.86);
        let spark = c(6.06);
        let burn = c(7.50);
        let gas = c(8.42);
        let k = 0.75 + 0.25 * hash(5, (t * 10.0) as u32);
        let zig = ease(t, spark, 0.6);
        vec![
            piece(ctx, t, "can.png", 540.0, 640.0, 640.0, 0.0, back, 16),
            piece(ctx, t, "pills.png", 540.0, 1190.0, 560.0, 0.0, pills, 17),
            if t < spark { arrow(t, 540.0, 830.0, 540.0, 950.0, pills + 0.2) } else { empty() },
            if t < gas { note(t, "bên trong", 760.0, 930.0, 64.0, 3.0, pills + 0.3) } else { empty() },
            if t >= burn { fframes::svgr!(<g><ellipse cx="540" cy="1190" rx={330.0 * k} ry={250.0 * k} fill="#FF7A1F" opacity="0.45" /><ellipse cx="540" cy="1200" rx={210.0 * k} ry={150.0 * k} fill="#FFD25A" opacity="0.6" /></g>) } else { empty() },
            if t >= spark { fframes::svgr!(<path d="M190,470 L290,640 L215,665 L330,860 L270,880 L420,1090" fill="none" stroke="#F2B51D" stroke-width="22" stroke-linejoin="round" stroke-linecap="round" stroke-dasharray="1000" stroke-dashoffset={1000.0 * (1.0 - zig)} filter="url(#sh)" />) } else { empty() },
            puffs(t, 540.0, 1120.0, 0.0, -560.0, 900.0, 74.0, 34, gas, 99.0),
            title(9.0, "MỘT CÁI HỘP NHỎ", 4),
            note(t, "điện", 150.0, 440.0, 80.0, -4.0, spark),
            stamp(t, "rất nhiều khí", 540.0, 1450.0, 740.0, 100.0, -2.0, c(8.76)),
        ]
    }
});

// ─── 5. Under a tenth of a second ────────────────────────────────────────
scene!(Fast, "s05_fast.wav", D5, CAP5, |t, ctx| {
    let from = c(3.26);
    if t < from {
        vec![
            piece(ctx, t, "wheel.png", 540.0, 900.0, 800.0, 0.0, 0.0, 18),
            puffs(t, 540.0, 900.0, 0.0, 0.0, 700.0, 40.0, 16, 0.2, c(1.24) + 0.2),
            burst(ctx, t, "bag.png", 540.0, 900.0, 940.0, c(1.24), 0.7, 19),
            title(t, "KHÍ TRÀN VÀO TÚI", 5),
        ]
    } else {
        let end = c(3.88);
        let less = c(4.82);
        vec![
            piece(ctx, t, "crash.png", 290.0, 620.0, 500.0, 0.0, from, 20),
            piece(ctx, t, "wheel.png", 830.0, 610.0, 330.0, 0.0, end, 21),
            burst(ctx, t, "bag.png", 830.0, 610.0, 400.0, c(4.18), 0.2, 22),
            title(9.0, "NHANH CỠ NÀO?", 5),
            arrow(t, 240.0, 880.0, 850.0, 880.0, end),
            stamp(t, "chưa tới 1/10 giây", 540.0, 1050.0, 1000.0, 108.0, -2.0, less),
            piece(ctx, t, "shut.png", 300.0, 1330.0, 360.0, -2.0, less + 0.7, 23),
            note(t, "một cái chớp mắt", 740.0, 1310.0, 62.0, -2.0, less + 0.8),
            note(t, "còn lâu hơn", 740.0, 1395.0, 62.0, -2.0, less + 0.9),
        ]
    }
});

// ─── 6. It has to go soft ────────────────────────────────────────────────
scene!(Holes, "s06_holes.wav", D6, CAP6, |t, ctx| {
    let soft = c(4.44);
    if t < soft {
        let hurt = c(3.66);
        let go = ease(t, hurt - 0.3, 0.3) - 0.45 * ease(t, hurt + 0.25, 0.4);
        vec![
            piece(ctx, t, "ball.png", 760.0, 850.0, 520.0, 0.0, 0.0, 24),
            piece(ctx, t, "head.png", 210.0 + 110.0 * go, 900.0, 500.0, 0.0, 0.0, 25),
            title(t, "KHÔNG ĐƯỢC CỨNG MÃI", 6),
            bang(t, 540.0, 800.0, 55.0, hurt),
            note(t, "căng cứng", 760.0, 1200.0, 84.0, 2.0, c(1.02)),
            stamp(t, "cũng đau!", 540.0, 1410.0, 620.0, 112.0, -3.0, hurt),
        ]
    } else {
        let holes = c(5.46);
        let touch = c(6.92);
        let out = c(7.78);
        let sag = ease(t, c(8.96), 1.2);
        let w = 640.0 - 150.0 * sag;
        let hole = |y: f32| fframes::svgr!(<circle cx="872" cy={y} r="17" fill="#2A211A" stroke={CREAM} stroke-width="5" />);
        vec![
            piece(ctx, t, "column.png", 890.0, 1130.0, 420.0, 0.0, -1.0, 26),
            piece(ctx, t, "bagside.png", 980.0 - w / 2.0, 860.0, w, 0.0, soft, 27),
            fade(ease(t, holes, 0.25), fframes::svgr!(<g>{hole(800.0)}{hole(860.0)}{hole(920.0)}</g>)),
            ring(t, 872.0, 860.0, 70.0, 130.0, holes + 0.1),
            note_c(t, "lỗ", 930.0, 640.0, 96.0, 3.0, holes + 0.2, ARROW),
            puffs(t, 890.0, 860.0, 260.0, -40.0, 190.0, 34.0, 16, out, 99.0),
            piece(ctx, t, "head.png", 60.0 + 100.0 * ease(t, c(6.52), 0.6) + 140.0 * sag, 890.0, 500.0, 5.0 * sag, c(6.52), 25),
            title(9.0, "PHÍA SAU CÓ LỖ", 6),
            if t >= touch && t < c(8.78) { note(t, "khí thoát ra", 760.0, 1400.0, 84.0, -2.0, out) } else { empty() },
            stamp(t, "đỡ lấy bạn", 540.0, 1420.0, 680.0, 108.0, -2.0, c(9.68)),
        ]
    }
});

// ─── 7. The white dust ───────────────────────────────────────────────────
scene!(Powder, "s07_powder.wav", D7, CAP7, |t, ctx| {
    let is = c(4.46);
    let fold = c(6.74);
    if t < is {
        vec![
            piece(ctx, t, "wheel.png", 540.0, 900.0, 640.0, 0.0, 0.0, 28),
            piece(ctx, t, "bag.png", 540.0, 900.0, 720.0, 0.0, 0.0, 29),
            puffs(t, 540.0, 900.0, 0.0, -160.0, 1250.0, 62.0, 46, c(1.86), 99.0),
            title(t, "BỤI TRẮNG LÀ GÌ?", 7),
            stamp(t, "khói hả?", 540.0, 1410.0, 460.0, 108.0, -3.0, c(3.40)),
        ]
    } else {
        let layers: Vec<Svgr> = (0..5)
            .map(|i| {
                let y = 1130.0 + i as f32 * 52.0;
                let x = if i % 2 == 0 { 270.0 } else { 300.0 };
                fframes::svgr!(<rect x={x} y={y} width="510" height="58" rx="29" fill="#F7F4EC" stroke="#A99E8B" stroke-width="5" />)
            })
            .collect();
        let dust: Vec<Svgr> = (0..40u32)
            .map(|i| {
                let u = ((t - fold) * 0.8 + hash(i, 71)).max(0.0).fract();
                fframes::svgr!(<circle cx={270.0 + 540.0 * hash(i, 72)} cy={890.0 + 240.0 * u} r={5.0 + 5.0 * hash(i, 73)} fill="#FFFFFF" stroke="#B9A98C" stroke-width="2" />)
            })
            .collect();
        vec![
            piece(ctx, t, "powder.png", 540.0, 640.0, 800.0, 0.0, is, 30),
            title(9.0, "PHẦN LỚN LÀ BỘT", 7),
            if t < fold { stamp(t, "giống phấn em bé", 540.0, 1130.0, 960.0, 100.0, -2.0, c(5.38)) } else { empty() },
            fade(ease(t, fold, 0.3), fframes::svgr!(<g><g filter="url(#sh)">{layers}</g>{dust}</g>)),
            note(t, "túi gấp lại", 540.0, 1480.0, 70.0, 0.0, c(8.76)),
            note_c(t, "không dính", 850.0, 1040.0, 54.0, 4.0, c(7.84), ARROW),
        ]
    }
});

// ─── 8. Sit right ────────────────────────────────────────────────────────
scene!(Safe, "s08_safe.wav", D8, CAP8, |t, ctx| {
    let belt = c(3.66);
    let kid = c(8.28);
    if t < belt {
        vec![
            piece(ctx, t, "wheel.png", 540.0, 880.0, 720.0, 0.0, 0.0, 31),
            burst(ctx, t, "bag.png", 540.0, 880.0, 780.0, c(0.44), 0.15, 32),
            bang(t, 540.0, 880.0, 415.0, c(0.62)),
            title(t, "NGỒI SAO CHO ĐÚNG?", 8),
            stamp(t, "bung rất mạnh!", 540.0, 1450.0, 860.0, 104.0, -2.0, c(0.62)),
        ]
    } else if t < kid {
        let chest = c(5.66);
        let p = ease(t, chest, 0.4);
        vec![
            piece(ctx, t, "column.png", 890.0, 1040.0, 380.0, 0.0, belt, 33),
            piece(ctx, t, "driver.png", 385.0, 960.0, 730.0, 0.0, belt, 34),
            title(9.0, "NGỒI SAO CHO ĐÚNG?", 8),
            piece(ctx, t, "belt.png", 540.0, 500.0, 760.0, -2.0, c(3.94), 35),
            if t >= chest { fframes::svgr!(<g stroke={ARROW} stroke-width="12" stroke-linecap="round"><line x1="390" y1="1130" x2={390.0 + 330.0 * p} y2="1130" /><line x1="390" y1="1095" x2="390" y2="1165" /><line x1="720" y1="1095" x2="720" y2="1165" opacity={if p > 0.95 { 1.0 } else { 0.0 }} /></g>) } else { empty() },
            stamp(t, "ít nhất 25 cm", 540.0, 1410.0, 840.0, 112.0, -2.0, c(6.42)),
        ]
    } else {
        vec![
            piece(ctx, t, "boy.png", 540.0, 870.0, 860.0, 0.0, kid, 36),
            title(9.0, "TRẺ EM NGỒI GHẾ SAU", 8),
            stamp(t, "12 tuổi trở xuống", 540.0, 1430.0, 960.0, 100.0, -2.0, c(8.60)),
        ]
    }
});

// ─── 9. The father ───────────────────────────────────────────────────────
scene!(Father, "s09_father.wav", D9, CAP9, |t, ctx| {
    let year = c(3.54);
    let arms = c(12.38);
    let home = c(15.86);
    if t < year {
        vec![
            piece(ctx, t, "father.png", 540.0, 870.0, 860.0, 0.0, 0.0, 37),
            title(t, "MỘT NGƯỜI CHA Ở MỸ", 9),
            credit("Hình minh họa"),
        ]
    } else if t < arms {
        let rock = c(7.94);
        let turn = c(10.12);
        let drive = ease(t, year, rock - year);
        let off = ease(t, turn, 1.2);
        let road = if t < turn { "M40,1040 L1060,1040" } else { "M40,1040 L620,1040 Q700,1040 740,1230 L960,1230 Q1000,1040 1060,1040" };
        vec![
            fframes::svgr!(<path d={road} fill="none" stroke={INK} stroke-width="14" stroke-linecap="round" opacity="0.65" />),
            if t < turn { piece(ctx, t, "rock.png", 860.0, 925.0, 330.0, 0.0, rock, 38) } else { empty() },
            piece(ctx, t, "oldcar.png", 270.0 + 90.0 * drive + 330.0 * off, 925.0 + 175.0 * off, 560.0, 17.0 * off, year, 39),
            title(9.0, "ĐI CHƠI CẢ NHÀ", 9),
            stamp(t, "1952", 210.0, 500.0, 300.0, 116.0, -5.0, year),
            if t < turn { note_c(t, "tảng đá!", 860.0, 720.0, 84.0, 3.0, rock + 0.2, ARROW) } else { empty() },
            note(t, "lao xuống mương", 540.0, 1430.0, 88.0, -2.0, c(11.28)),
            credit("Hình minh họa"),
        ]
    } else if t < home {
        vec![
            piece(ctx, t, "family.png", 540.0, 820.0, 1000.0, 0.0, arms, 40),
            title(9.0, "ĐƯA TAY ĐỠ CHO CON", 9),
            arrow(t, 540.0, 1290.0, 540.0, 1030.0, c(13.84)),
            note_c(t, "đỡ cho con", 540.0, 1400.0, 104.0, -2.0, c(14.36), ARROW),
            credit("Hình minh họa"),
        ]
    } else {
        let idea = c(17.74);
        vec![
            piece(ctx, t, "father.png", 330.0, 1130.0, 620.0, 0.0, home, 37),
            title(9.0, "ÔNG CỨ NGHĨ MÃI", 9),
            fade(ease(t, idea, 0.3), fframes::svgr!(<g fill={CREAM} filter="url(#sh)"><ellipse cx="760" cy="600" rx="260" ry="230" /><circle cx="590" cy="840" r="34" /><circle cx="530" cy="910" r="20" /></g>)),
            burst(ctx, t, "bag.png", 760.0, 600.0, 330.0, c(18.28), 0.4, 41),
            note_c(t, "?", 850.0, 1180.0, 330.0, 6.0, c(19.06), ARROW),
            credit("Hình minh họa"),
        ]
    }
});

// ─── 10. Then and now ────────────────────────────────────────────────────
scene!(End, "s10_end.wav", D10, CAP10, |t, ctx| {
    let now = c(7.12);
    if t < now {
        vec![
            piece(ctx, t, "patent.png", 540.0, 800.0, 900.0, -1.5, 0.0, 42),
            title(t, "BẰNG SÁNG CHẾ", 10),
            stamp(t, "1953", 220.0, 500.0, 300.0, 116.0, -5.0, c(0.00)),
            note_c(t, "chưa hãng nào làm", 540.0, 1290.0, 84.0, -2.0, c(3.48), ARROW),
            stamp(t, "gần như 0 đồng", 540.0, 1440.0, 860.0, 104.0, -3.0, c(6.22)),
            credit("Hình minh họa"),
        ]
    } else {
        let has = c(9.46);
        vec![
            piece(ctx, t, "car.png", 540.0, 620.0, 940.0, 0.0, now, 43),
            piece(ctx, t, "wheel.png", 540.0, 1180.0, 520.0, 0.0, c(8.54), 44),
            burst(ctx, t, "bag.png", 540.0, 1180.0, 610.0, has, 0.2, 45),
            title(9.0, "HẦU HẾT XE MỚI ĐỀU CÓ", 10),
        ]
    }
});

// ─── The video ───────────────────────────────────────────────────────────
pub struct FframesVidVideo<'a> {
    pub media: &'a FframesVidMedia,
    s1: Hook,
    s2: Why,
    s3: Sensor,
    s4: Gas,
    s5: Fast,
    s6: Holes,
    s7: Powder,
    s8: Safe,
    s9: Father,
    s10: End,
}

impl<'a> FframesVidVideo<'a> {
    pub fn new(media: &'a FframesVidMedia, _title: &str) -> Self {
        Self { media, s1: Hook, s2: Why, s3: Sensor, s4: Gas, s5: Fast, s6: Holes, s7: Powder, s8: Safe, s9: Father, s10: End }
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
