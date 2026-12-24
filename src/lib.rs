//! Nồi cơm điện: Vox-style paper collage, 1080x1920 @ 30 fps.
//! Flow cutouts on kraft paper, stepped (10 fps) motion. Blue is always water, orange is always heat.
//! lib.rs is generated from lib.rs.in by ../fill.py: cues are scene-local seconds = 0.15 s audio offset + Whisper t0
//! (apps/tech-short/timings/noi-com-dien-vox.json). Edit lib.rs.in, not lib.rs.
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
        "bath.jpg" => (1228.0, 712.0),
        "burner.png" => (531.0, 248.0),
        "can.png" => (257.0, 328.0),
        "chao.png" => (384.0, 294.0),
        "chip.png" => (372.0, 309.0),
        "clock.png" => (310.0, 310.0),
        "cloth.png" => (398.0, 306.0),
        "cooker.png" => (504.0, 421.0),
        "digital.png" => (426.0, 424.0),
        "disc.png" => (332.0, 220.0),
        "fumiko.png" => (497.0, 629.0),
        "glass.png" => (241.0, 327.0),
        "grain.png" => (330.0, 227.0),
        "inner.png" => (404.0, 289.0),
        "lift.png" => (637.0, 573.0),
        "magnet.png" => (268.0, 325.0),
        "nail.png" => (545.0, 123.0),
        "nail_cold.png" => (545.0, 123.0),
        "old.png" => (492.0, 406.0),
        "open.png" => (432.0, 673.0),
        "pot.png" => (597.0, 358.0),
        "ring.png" => (352.0, 241.0),
        "roof.jpg" => (1228.0, 712.0),
        "snow.jpg" => (1228.0, 712.0),
        "spring.png" => (192.0, 326.0),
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
const D1: f32 = 9.75 + VO + TAIL;
const D2: f32 = 12.21 + VO + TAIL;
const D3: f32 = 10.16 + VO + TAIL;
const D4: f32 = 14.77 + VO + TAIL;
const D5: f32 = 12.09 + VO + TAIL;
const D6: f32 = 11.91 + VO + TAIL;
const D7: f32 = 13.91 + VO + TAIL;
const D8: f32 = 14.44 + VO + TAIL;
const D9: f32 = 13.44 + VO + TAIL;
const D10: f32 = 10.79 + VO + TAIL;

const CAP1: &[(f32, &str)] = &[
    (0.00, "Cái nồi cơm điện loại một nút không có đồng hồ, cũng không có máy tính bên trong."),
    (4.12, "Vậy mà bạn nấu một lon gạo hay ba lon gạo, nó vẫn tự nhảy nút đúng lúc cơm chín."),
    (8.90, "Sao nó biết hay vậy?"),
];
const CAP2: &[(f32, &str)] = &[
    (0.00, "Thật ra nó không biết cơm chín."),
    (1.80, "Nó chỉ biết trong nồi còn nước hay hết nước."),
    (3.60, "Bạn cứ nhìn một nồi nước đang sôi."),
    (5.86, "Nước sôi ở khoảng 100 độ."),
    (7.42, "Sôi rồi thì bạn vặn lửa to cỡ nào, nước cũng không nóng thêm,"),
    (10.82, "nó chỉ bốc hơi nhanh hơn thôi."),
];
const CAP3: &[(f32, &str)] = &[
    (0.00, "Nồi cơm cũng vậy."),
    (1.44, "Còn nước thì đáy nồi chỉ nóng khoảng 100 độ."),
    (3.56, "Tới khi gạo hút hết nước, đáy nồi mới nóng vọt lên."),
    (6.30, "Vậy là chỉ cần có thứ gì đó nhận ra lúc đáy nồi nóng hơn 100 độ."),
];
const CAP4: &[(f32, &str)] = &[
    (0.00, "Thứ đó là một cục nam châm."),
    (1.74, "Bạn nhấc ruột nồi ra, sẽ thấy ở giữa có một cái nút tròn, ấn xuống được."),
    (6.00, "Trong nút đó có một miếng nhỏ mà nam châm hít được."),
    (8.50, "Khi bạn nhấn cần nấu, cục nam châm ở dưới được đẩy lên, hít chặt vào miếng này."),
    (13.04, "Hai thứ còn dính nhau thì nồi còn nấu."),
];
const CAP5: &[(f32, &str)] = &[
    (0.00, "Nhưng có một chuyện ít người biết."),
    (1.88, "Sắt mà nóng quá thì nam châm không hít được nữa."),
    (4.24, "Sắt thường phải nóng tới hơn 700 độ mới bị như vậy."),
    (7.22, "Còn miếng nhỏ trong nồi cơm được làm riêng,"),
    (9.20, "chỉ cần nóng hơn 100 độ một chút là nam châm hết hít được nó."),
];
const CAP6: &[(f32, &str)] = &[
    (0.00, "Cho nên lúc nồi cạn nước, đáy nồi nóng lên, miếng nhỏ đó nóng theo,"),
    (3.26, "và cục nam châm không bám được nữa."),
    (5.26, "Cái lò xo bên cạnh liền đẩy nó ra, làm cần nấu bật lên."),
    (8.38, "Tách một tiếng."),
    (9.64, "Đó là tiếng nhảy nút mà bạn vẫn nghe mỗi ngày."),
];
const CAP7: &[(f32, &str)] = &[
    (0.00, "Vì vậy, bạn đổ nhiều nước thì nồi nấu lâu hơn, vì nó phải đợi hết nước."),
    (4.30, "Nấu cháo thì đợi mãi nó không nhảy nút, vì nước vẫn còn."),
    (7.78, "Và nhớ lau sạch cái nút tròn ở giữa."),
    (9.92, "Chỉ một hạt cơm kẹt ở đó là nồi đo sai, cơm dễ bị sống hoặc bị khét."),
];
const CAP8: &[(f32, &str)] = &[
    (0.00, "Cái nồi cơm tự tắt đầu tiên bán cho các gia đình lại không dùng nam châm,"),
    (3.38, "mà dùng một cốc nước."),
    (4.70, "Năm 1955, hãng Toshiba của Nhật bán loại nồi có hai lớp."),
    (8.98, "Người ta đổ một cốc nước vào lớp ngoài."),
    (10.94, "Khoảng 20 phút sau, nước cạn, cơm cũng vừa chín, và nồi tự tắt."),
];
const CAP9: &[(f32, &str)] = &[
    (0.00, "Người nấu thử cái nồi đó suốt nhiều năm là bà Fumiko, một người nội trợ có 6 đứa con."),
    (5.18, "Bà nấu trên mái nhà giữa trời nắng, nấu cạnh phòng tắm đầy hơi nước,"),
    (8.86, "rồi nấu ngoài trời giữa mùa đông."),
    (10.42, "Bà chỉ mong phụ nữ khỏi phải mất 3 tiếng mỗi ngày để canh nồi cơm."),
];
const CAP10: &[(f32, &str)] = &[
    (0.00, "Bây giờ, loại nồi có màn hình thì dùng máy tính nhỏ để đo nhiệt độ."),
    (3.52, "Còn cái nồi một nút vài trăm nghìn thì chỉ cần một cục nam châm với một cái lò xo."),
    (7.86, "Nó không biết cơm chín."),
    (9.50, "Nó chỉ đợi tới lúc hết nước."),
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

/// Slice of a clock face, `turn` of a full circle from twelve o'clock.
fn slice<'a>(x: f32, y: f32, r: f32, turn: f32) -> Svgr<'a> {
    if turn <= 0.0 {
        return empty();
    }
    let a = std::f32::consts::TAU * turn;
    let d = format!("M{x},{y} L{x},{} A{r},{r} 0 {} 1 {},{} Z", y - r, if turn > 0.5 { 1 } else { 0 }, x + r * a.sin(), y - r * a.cos());
    fframes::svgr!(<path d={d} fill={ARROW} opacity="0.62" />)
}

/// What is inside a rice pot; `rice` and `water` are fill heights, 0 to 1.
#[derive(Clone, Copy)]
struct Pot {
    rice: f32,
    water: f32,
    boil: bool,
    hot: f32,
}

/// Rice pot with its front cut open, drawn in the pixel coordinates of inner.png.
fn rice_pot<'a>(ctx: &FFramesContext<'a, '_>, t: f32, x: f32, y: f32, w: f32, at: f32, seed: u32, p: Pot) -> Svgr<'a> {
    let (l, r, floor, tall) = (58.0, 346.0, 252.0, 150.0);
    let fill = |top: f32| format!("M{l},{top} L{r},{top} L{r},226 Q{r},{floor} 320,{floor} L84,{floor} Q{l},{floor} {l},226 Z");
    let (rt, wt) = ((floor - tall * p.rice).min(225.0), (floor - tall * p.water).min(225.0));
    let grains: Vec<Svgr> = (0..46)
        .map(|i| {
            let gx = l + 14.0 + (r - l - 28.0) * hash(i, seed + 3);
            let gy = rt + 9.0 + (floor - rt - 18.0).max(0.0) * hash(i, seed + 5);
            let tr = format!("translate({gx} {gy}) rotate({})", 180.0 * hash(i, seed + 9));
            fframes::svgr!(<ellipse cx="0" cy="0" rx="9" ry="4" fill="#FFFEF8" stroke="#CDBF9A" stroke-width="1.5" transform={tr} />)
        })
        .collect();
    let bubbles: Vec<Svgr> = (0..if p.boil && wt < rt - 6.0 { 12 } else { 0 })
        .map(|i| {
            let u = (t * 1.1 + hash(i, 31)).fract();
            fframes::svgr!(<circle cx={l + 18.0 + (r - l - 36.0) * hash(i, 47)} cy={rt - (rt - wt - 6.0) * u} r={3.0 + 4.0 * hash(i, 5)} fill="#EAF6FF" stroke="#4C8FC4" stroke-width="1.5" />)
        })
        .collect();
    let base = "M36,196 L368,196 L366,232 Q362,274 318,274 L86,274 Q42,274 38,232 Z";
    let top = fframes::svgr!(
        <g>
            <rect x="52" y="86" width="300" height="172" rx="28" fill={CREAM} />
            <rect x={l} y="92" width={r - l} height="160" rx="24" fill="#4A3A2C" />
            <path d={fill(wt)} fill="#6FB1E2" opacity={if wt < rt { 0.9 } else { 0.0 }} />
            <path d={fill(rt)} fill="#F3EAD2" />
            {grains}
            {bubbles}
            <path d={base} fill="url(#heat)" opacity={p.hot * (0.9 + 0.1 * (t * 6.0).sin())} />
        </g>
    );
    piece_with(ctx, t, "inner.png", x, y, w, 0.0, at, seed, top)
}

/// Paper thermometer; `temp` 1.0 stands at the 100 mark.
fn thermo<'a>(t: f32, x: f32, y: f32, h: f32, temp: f32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let (_, o) = drop_in(t, at);
    let (top, bot) = (y - h / 2.0, y + h / 2.0);
    let mark = bot - h * 0.62;
    let level = bot - h * 0.62 * temp;
    let red = if temp > 1.05 { HEAT } else { RED };
    fframes::svgr!(
        <g opacity={o}>
            <rect x={x - 36.0} y={top} width="72" height={h + 20.0} rx="36" fill={CREAM} filter="url(#sh)" />
            <circle cx={x} cy={bot + 30.0} r="62" fill={CREAM} filter="url(#sh)" />
            <rect x={x - 15.0} y={top + 22.0} width="30" height={h} rx="15" fill="#D9CDB4" />
            <rect x={x - 15.0} y={level} width="30" height={bot - level + 20.0} rx="15" fill={red} />
            <circle cx={x} cy={bot + 30.0} r="44" fill={red} />
            <line x1={x - 62.0} y1={mark} x2={x + 36.0} y2={mark} stroke={INK} stroke-width="9" stroke-linecap="round" />
            <text x={x - 76.0} y={mark + 20.0} font-family={HAND} font-size="58" font-weight="700" fill={INK} stroke={INK} stroke-width="2" text-anchor="end">{"100°"}</text>
        </g>
    )
}

/// Cooker from the side: pot, small piece, magnet, spring and cooking lever.
/// `tilt` 0.28 = pressed down and stuck, -0.16 = popped up.
#[derive(Clone, Copy)]
struct Works {
    tilt: f32,
    pot: Pot,
    disc: f32, // heat of the small piece
    on: f32,   // heating plate
}

const STUCK: f32 = 0.28;
const LOOSE: f32 = -0.16;

fn works<'a>(ctx: &FFramesContext<'a, '_>, t: f32, m: Works, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let bar = |x: f32| 1150.0 + (x - 790.0) * m.tilt;
    let (_, o) = drop_in(t, at);
    let spring = ctx.get_image("spring.png").map_or(empty(), |img| {
        let tr = format!("translate(395 862) scale(0.56 {})", (bar(395.0) - 866.0) / 326.0);
        fframes::svgr!(<g transform={tr}><image href={img.href()} x="-96" y="0" width="192" height="326" filter="url(#sh)" /></g>)
    });
    let mix = |a: f32, b: f32| (a + (b - a) * m.on) as u8;
    let plate = format!("#{:02x}{:02x}{:02x}", mix(140.0, 232.0), mix(133.0, 87.0), mix(120.0, 28.0));
    let hot = fframes::svgr!(<ellipse cx="166" cy="110" rx="146" ry="88" fill="#FF6A1A" opacity={0.62 * m.disc} />);
    let knob = format!("translate(955 {}) rotate({})", bar(955.0), m.tilt.atan().to_degrees());
    fframes::svgr!(
        <g>
            <g opacity={o}>
                <line x1="889" y1="850" x2="889" y2="1235" stroke={INK} stroke-width="8" stroke-dasharray="22 16" opacity="0.4" />
                {spring}
                <line x1="365" y1={bar(365.0)} x2="955" y2={bar(955.0)} stroke={CREAM} stroke-width="36" stroke-linecap="round" filter="url(#sh)" />
                <line x1="365" y1={bar(365.0)} x2="955" y2={bar(955.0)} stroke="#6E675C" stroke-width="20" stroke-linecap="round" />
                <circle cx="790" cy="1150" r="24" fill={INK} stroke={CREAM} stroke-width="8" />
                <g transform={knob}>
                    <rect x="-56" y="-34" width="112" height="68" rx="14" fill="#241C16" stroke={CREAM} stroke-width="9" filter="url(#sh)" />
                </g>
                <rect x="250" y="838" width="190" height="28" rx="6" fill={plate.clone()} stroke={CREAM} stroke-width="7" />
                <rect x="640" y="838" width="190" height="28" rx="6" fill={plate} stroke={CREAM} stroke-width="7" />
            </g>
            {rice_pot(ctx, 9.0 + t, 540.0, 640.0, 560.0, 0.0, 41, m.pot)}
            {piece_with(ctx, 9.0 + t, "disc.png", 540.0, 890.0, 190.0, 0.0, 0.0, 42, hot)}
            {piece(ctx, 9.0 + t, "ring.png", 540.0, bar(540.0) - 62.0, 210.0, 0.0, 0.0, 43)}
        </g>
    )
}

/// Pot inside a pot: the outer layer holds one cup of water.
fn double_pot<'a>(ctx: &FFramesContext<'a, '_>, t: f32, water: f32, boil: bool, at: f32) -> Svgr<'a> {
    let (x0, x1, top, bot) = (80.0, 700.0, 790.0, 1270.0);
    let shell = |k: f32| format!("M{},{top} L{},{} Q{},{} {},{} L{},{} Q{},{} {},{} L{},{top} Z",
        x0 + k, x0 + k, bot - 70.0, x0 + k, bot - k, x0 + 70.0 + k, bot - k, x1 - 70.0 - k, bot - k, x1 - k, bot - k, x1 - k, bot - 70.0, x1 - k);
    let level = bot - 24.0 - 190.0 * water;
    let (l, r) = (x0 + 24.0, x1 - 24.0);
    let wet = format!("M{l},{level} L{r},{level} L{r},{} Q{r},{} {},{} L{},{} Q{l},{} {l},{} Z",
        (bot - 70.0).max(level), bot - 24.0, r - 50.0, bot - 24.0, l + 50.0, bot - 24.0, bot - 24.0, (bot - 70.0).max(level));
    let bubbles: Vec<Svgr> = (0..if boil && water > 0.05 { 14 } else { 0 })
        .map(|i| {
            let u = (t * 1.1 + hash(i, 61)).fract();
            fframes::svgr!(<circle cx={l + 30.0 + (r - l - 60.0) * hash(i, 71)} cy={bot - 34.0 - (bot - 44.0 - level) * u} r={6.0 + 6.0 * hash(i, 5)} fill="#EAF6FF" stroke="#4C8FC4" stroke-width="3" />)
        })
        .collect();
    let (_, o) = drop_in(t, at);
    fframes::svgr!(
        <g opacity={if t < at { 0.0 } else { o }}>
            <path d={shell(0.0)} fill={CREAM} filter="url(#sh)" />
            <path d={shell(12.0)} fill="#B9B2A4" />
            <path d={shell(24.0)} fill="#5A4A3A" />
            <path d={wet} fill="#6FB1E2" opacity={if water > 0.02 { 0.95 } else { 0.0 }} />
            {bubbles}
        </g>
    )
}

// ─── 1. One button, no clock, no computer ────────────────────────────────
scene!(Hook, "s01_hook.wav", D1, CAP1, |t, ctx| {
    let no_clock = c(1.66);
    let no_chip = c(2.72);
    let one = c(4.72);
    let three = c(5.48);
    let click = c(6.84);
    let ask = c(8.90);
    let jump = if t >= click && t < click + 0.4 { -14.0 * ((t - click) * 8.0).sin().abs() } else { 0.0 };
    let cans = |n: usize, x: f32, at: f32| {
        let v: Vec<Svgr> = (0..n).map(|i| piece(ctx, t, "can.png", x + 150.0 * i as f32, 1270.0, 160.0, 0.0, at + 0.12 * i as f32, 10 + i as u32 + n as u32)).collect();
        fframes::svgr!(<g>{v}</g>)
    };
    vec![
        title(t, "SAO NÓ BIẾT CƠM CHÍN?", 1),
        piece(ctx, t, "cooker.png", 540.0, 760.0 + jump, 700.0, 0.0, 0.0, 2),
        note(t, "chỉ có một nút", 770.0, 1125.0, 64.0, -3.0, c(0.98)),
        if t < one { arrow(t, 720.0, 1070.0, 590.0, 985.0, c(0.98)) } else { empty() },
        if t < one { piece(ctx, t, "clock.png", 200.0, 1290.0, 260.0, 0.0, no_clock, 3) } else { empty() },
        if t < one { cross(t, 200.0, 1290.0, 105.0, no_clock + 0.35) } else { empty() },
        if t < one { piece(ctx, t, "chip.png", 560.0, 1300.0, 300.0, 0.0, no_chip, 4) } else { empty() },
        if t < one { cross(t, 560.0, 1300.0, 105.0, no_chip + 0.35) } else { empty() },
        cans(1, 190.0, one),
        note(t, "hay", 385.0, 1290.0, 66.0, 0.0, three - 0.15),
        cans(3, 560.0, three),
        steam(t, 540.0, 480.0, 300.0, click),
        note_c(t, "tách!", 235.0, 480.0, 120.0, -8.0, click, ARROW),
        note(t, "?", 890.0, 640.0, 300.0, 8.0, ask),
    ]
});

// ─── 2. Boiling water never gets hotter ──────────────────────────────────
scene!(Boil, "s02_boil.wav", D2, CAP2, |t, ctx| {
    let look = c(3.60);
    if t < look {
        let wet = c(2.50);
        let dry = c(3.06);
        vec![
            title(t, "CÒN NƯỚC HAY HẾT?", 5),
            piece(ctx, t, "cooker.png", 540.0, 590.0, 460.0, 0.0, 0.0, 6),
            note_c(t, "không biết cơm chín", 540.0, 880.0, 82.0, -2.0, c(0.54), ARROW),
            rice_pot(ctx, t, 285.0, 1150.0, 420.0, wet, 7, Pot { rice: 0.35, water: 0.75, boil: true, hot: 0.0 }),
            note_c(t, "còn nước?", 285.0, 1400.0, 78.0, -2.0, wet, BLUE),
            rice_pot(ctx, t, 795.0, 1150.0, 420.0, dry, 8, Pot { rice: 0.6, water: 0.0, boil: false, hot: 0.0 }),
            note_c(t, "hết nước?", 795.0, 1400.0, 78.0, 2.0, dry, HEAT),
        ]
    } else {
        let hundred = c(5.86);
        let more = c(8.26);
        let same = c(9.54);
        let fast = c(11.06);
        let up = ease(t, more, 0.6);
        vec![
            title(9.0, "NƯỚC SÔI: 100 ĐỘ", 5),
            steam(t, 390.0, 640.0, 330.0, look),
            if t >= fast { steam(t * 2.2, 390.0, 600.0, 460.0, fast * 2.2) } else { empty() },
            piece(ctx, t, "burner.png", 390.0, 1165.0, 600.0, 0.0, look, 10),
            flames(t, 390.0, 1140.0, 290.0 + 170.0 * up, 110.0 + 130.0 * up, 8, look + 0.2),
            piece(ctx, t, "pot.png", 390.0, 860.0, 600.0, 0.0, look, 9),
            thermo(t, 930.0, 880.0, 560.0, 0.55 + 0.45 * ease(t, look + 0.3, hundred + 0.6 - look), look),
            note(t, "nước đang sôi", 390.0, 440.0, 72.0, -2.0, c(5.00)),
            note_c(t, "lửa to hơn", 270.0, 1385.0, 72.0, -2.0, more, HEAT),
            note_c(t, "vẫn 100 độ!", 775.0, 1385.0, 78.0, 2.0, same, ARROW),
            arrow(t, 880.0, 1310.0, 925.0, 1245.0, same),
        ]
    }
});

// ─── 3. The base only heats up once the water is gone ────────────────────
scene!(Dry, "s03_dry.wav", D3, CAP3, |t, ctx| {
    let soak = c(3.56);
    let gone = c(4.34);
    let leap = c(5.44);
    let need = c(6.30);
    let out = ease(t, soak, gone + 0.35 - soak);
    let p = Pot { rice: 0.35 + 0.27 * out, water: 0.78 * (1.0 - out), boil: t < gone, hot: 0.25 + 0.75 * ease(t, leap, 0.5) };
    let seek = 14.0 * (t * 3.0).sin();
    vec![
        title(t, "HẾT NƯỚC THÌ NÓNG", 11),
        fade(1.0 - ease(t, gone, 0.6), steam(t, 400.0, 520.0, 330.0, 0.0)),
        rice_pot(ctx, t, 400.0, 790.0, 660.0, 0.0, 12, p),
        thermo(t, 940.0, 730.0, 560.0, 1.0 + 0.42 * ease(t, leap, 0.6), 0.1),
        if t < soak { note_c(t, "còn nước: khoảng 100 độ", 530.0, 1165.0, 64.0, -2.0, c(2.18), BLUE) } else { empty() },
        note_c(t, "hết nước", 240.0, 1165.0, 72.0, -2.0, gone, INK),
        note_c(t, "nóng vọt lên!", 700.0, 1165.0, 76.0, 2.0, leap, HEAT),
        if t >= need { fframes::svgr!(<circle cx={400.0 + seek} cy="1325" r="88" fill={CREAM} stroke={INK} stroke-width="16" filter="url(#sh)" />) } else { empty() },
        note_c(t, "?", 400.0 + seek, 1375.0, 142.0, 0.0, need, ARROW),
        note(t, "cái gì nhận ra", 740.0, 1305.0, 64.0, 1.0, c(7.24)),
        note(t, "được lúc này?", 740.0, 1385.0, 64.0, 1.0, c(7.24)),
    ]
});

// ─── 4. The magnet under the pot ─────────────────────────────────────────
scene!(Magnet, "s04_magnet.wav", D4, CAP4, |t, ctx| {
    let lift = c(1.74);
    let button = c(4.04);
    let inside = c(6.00);
    if t < lift {
        vec![
            title(t, "MỘT CỤC NAM CHÂM", 15),
            piece(ctx, t, "ring.png", 540.0, 860.0, 640.0, 0.0, 0.0, 16),
            note(t, "nam châm", 540.0, 1240.0, 120.0, -2.0, c(0.94)),
        ]
    } else if t < inside {
        let up = 230.0 * (1.0 - ease(t, lift, 0.8));
        let press = 9.0 * (ease(t, c(4.76), 0.2) - ease(t, c(4.76) + 0.35, 0.2));
        vec![
            title(9.0, "MỘT CỤC NAM CHÂM", 15),
            piece(ctx, t, "open.png", 370.0, 930.0, 590.0, 0.0, lift, 17),
            piece(ctx, 9.0 + t, "lift.png", 800.0, 590.0 + up, 600.0, 0.0, 0.0, 18),
            note(t, "nhấc ruột nồi ra", 420.0, 400.0, 70.0, -2.0, lift + 0.2),
            fframes::svgr!(<ellipse cx="408" cy={1087.0 + press} rx="62" ry="40" fill="none" stroke={ARROW} stroke-width="11" opacity={ease(t, button, 0.25)} />),
            arrow(t, 770.0, 1120.0, 490.0, 1090.0, button),
            note_c(t, "nút tròn", 845.0, 1200.0, 74.0, 2.0, button, ARROW),
            note(t, "ấn xuống được", 845.0, 1280.0, 50.0, 2.0, c(4.76)),
        ]
    } else {
        let press = c(8.80);
        let grip = c(11.52);
        let on = c(14.08);
        let m = Works {
            tilt: LOOSE + (STUCK - LOOSE) * ease(t, press + 0.2, grip - press - 0.2),
            pot: Pot { rice: 0.35, water: 0.75, boil: t >= on, hot: 0.4 * ease(t, on, 0.6) },
            disc: 0.0,
            on: ease(t, grip + 0.3, 0.6),
        };
        vec![
            title(9.0, "MỘT CỤC NAM CHÂM", 15),
            works(ctx, t, m, inside),
            note(t, "miếng nhỏ", 768.0, 992.0, 45.0, -2.0, c(6.58)),
            arrow(t, 705.0, 945.0, 642.0, 905.0, c(6.58)),
            note(t, "nam châm", 540.0, 1330.0, 66.0, -1.0, c(7.30)),
            if t < press { arrow(t, 540.0, 1275.0, 540.0, 1205.0, c(7.30)) } else { empty() },
            note(t, "cần nấu", 900.0, 1310.0, 52.0, 2.0, press - 0.1),
            arrow(t, 955.0, 960.0, 955.0, 1070.0, press),
            note_c(t, "hít chặt!", 190.0, 965.0, 62.0, -5.0, grip, ARROW),
            note_c(t, "còn dính nhau = còn nấu", 540.0, 1440.0, 76.0, -1.0, c(13.04), HEAT),
        ]
    }
});

// ─── 5. Hot iron stops sticking ──────────────────────────────────────────
scene!(Curie, "s05_curie.wav", D5, CAP5, |t, ctx| {
    let hot = c(2.18);
    let drop = c(3.08);
    let small = c(7.22);
    let low = c(9.20);
    let free = c(11.18);
    let fall = ease(t, drop, 0.28);
    let slip = ease(t, free, 0.28);
    let warm = fframes::svgr!(<ellipse cx="166" cy="110" rx="146" ry="88" fill="#FF6A1A" opacity={0.62 * ease(t, low, 0.8)} />);
    vec![
        title(t, "NÓNG QUÁ LÀ HẾT HÍT", 20),
        piece(ctx, t, "magnet.png", 290.0, 510.0, 220.0, 180.0, 0.0, 21),
        if t < hot { piece(ctx, t, "nail_cold.png", 290.0, 662.0, 460.0, 0.0, 0.2, 22) } else { empty() },
        if t >= hot { piece(ctx, 9.0 + t, "nail.png", 290.0, 662.0 + 175.0 * fall, 460.0, 6.0 * fall, 0.0, 22) } else { empty() },
        if t < drop { flames(t, 400.0, 850.0, 230.0, 120.0, 6, hot) } else { empty() },
        if t < hot { note(t, "sắt nguội: hít", 780.0, 620.0, 72.0, -2.0, 0.4) } else { empty() },
        note_c(t, "sắt nóng quá:", 780.0, 500.0, 70.0, -2.0, hot, HEAT),
        note_c(t, "hết hít!", 780.0, 600.0, 100.0, -2.0, drop, ARROW),
        note(t, "phải hơn 700 độ", 775.0, 740.0, 56.0, 1.0, c(5.16)),
        if t >= small { rule(80.0, 930.0, 1000.0, 930.0) } else { empty() },
        piece_with(ctx, t, "disc.png", 290.0, 1060.0, 240.0, 0.0, small, 23, warm),
        piece(ctx, t, "ring.png", 290.0, 1195.0 + 150.0 * slip, 260.0, -5.0 * slip, small + 0.15, 24),
        note(t, "miếng nhỏ", 780.0, 1030.0, 70.0, -1.0, small),
        note(t, "trong nồi cơm", 780.0, 1110.0, 64.0, -1.0, small),
        note_c(t, "hơn 100 độ một chút", 765.0, 1235.0, 48.0, 1.0, c(9.56), HEAT),
        note_c(t, "là hết hít!", 780.0, 1370.0, 88.0, -2.0, free, ARROW),
    ]
});

// ─── 6. Click ────────────────────────────────────────────────────────────
scene!(Click, "s06_click.wav", D6, CAP6, |t, ctx| {
    let hot = c(1.22);
    let warm = c(2.28);
    let weak = c(4.30);
    let push = c(6.54);
    let up = c(7.52);
    let click = c(8.38);
    let out = ease(t, 0.1, hot - 0.1);
    let shake = if t >= weak && t < push { 0.012 * (t * 40.0).sin() - 0.02 } else { 0.0 };
    let m = Works {
        tilt: STUCK + shake + (LOOSE - STUCK) * ease(t, push, 0.2),
        pot: Pot { rice: 0.45 + 0.17 * out, water: 0.6 * (1.0 - out), boil: t < hot, hot: 0.35 + 0.65 * ease(t, hot, 0.7) - 0.7 * ease(t, click + 0.4, 1.5) },
        disc: ease(t, warm, 0.8) - 0.5 * ease(t, click + 0.6, 1.5),
        on: 1.0 - ease(t, push + 0.1, 0.4),
    };
    vec![
        title(t, "TÁCH! NHẢY NÚT", 30),
        works(ctx, t, m, 0.0),
        note(t, "cạn nước", 230.0, 405.0, 68.0, -3.0, c(0.66)),
        note_c(t, "đáy nồi nóng lên", 745.0, 405.0, 60.0, 2.0, hot, HEAT),
        note_c(t, "nóng theo", 768.0, 975.0, 46.0, -2.0, warm, HEAT),
        note(t, "lò xo đẩy", 185.0, 990.0, 54.0, -4.0, c(5.58)),
        arrow(t, 300.0, 1080.0, 300.0, 1210.0, push),
        if t < up { note(t, "nam châm hết bám", 540.0, 1400.0, 70.0, -1.0, weak) } else { empty() },
        arrow(t, 955.0, 1310.0, 955.0, 1185.0, up),
        note(t, "bật lên", 910.0, 1365.0, 56.0, 2.0, up),
        stamp(t, "TÁCH!", 460.0, 1405.0, 460.0, 150.0, -4.0, click),
    ]
});

// ─── 7. In your kitchen ──────────────────────────────────────────────────
scene!(Kitchen, "s07_kitchen.wav", D7, CAP7, |t, ctx| {
    let porridge = c(4.30);
    let wipe = c(7.78);
    if t < wipe {
        let more = c(1.00);
        let long = c(1.88);
        vec![
            title(t, "NHIỀU NƯỚC, NẤU LÂU", 35),
            rice_pot(ctx, t, 330.0, 640.0, 500.0, 0.0, 36, Pot { rice: 0.3, water: 0.4 + 0.58 * ease(t, more, 0.8), boil: t > long, hot: 0.35 }),
            piece(ctx, t, "glass.png", 640.0, 420.0, 130.0, -38.0, more - 0.2, 37),
            piece(ctx, t, "clock.png", 870.0, 640.0, 260.0, 0.0, long, 38),
            if t >= long { slice(870.0, 640.0, 84.0, 0.75 * ease(t, long + 0.2, 1.2)) } else { empty() },
            note(t, "nấu lâu hơn", 830.0, 850.0, 66.0, -2.0, long),
            note_c(t, "phải đợi hết nước", 330.0, 890.0, 58.0, -1.0, c(3.10), BLUE),
            if t >= porridge { rule(80.0, 960.0, 1000.0, 960.0) } else { empty() },
            piece(ctx, t, "chao.png", 300.0, 1270.0, 430.0, 0.0, porridge, 39),
            steam(t, 300.0, 1165.0, 230.0, porridge + 0.3),
            note(t, "nấu cháo:", 785.0, 1140.0, 66.0, -1.0, porridge),
            note_c(t, "không nhảy nút", 785.0, 1250.0, 60.0, 1.0, c(5.42), ARROW),
            note_c(t, "vì vẫn còn nước", 785.0, 1350.0, 54.0, -1.0, c(6.38), BLUE),
        ]
    } else {
        let stuck = c(9.92);
        let wrong = c(11.38);
        let sway = if t < stuck { 34.0 * ((t - wipe) * 7.0).sin() } else { 330.0 * ease(t, stuck, 0.35) };
        let gone = 1.0 - ease(t, stuck, 0.35);
        vec![
            title(9.0, "NHỚ LAU NÚT TRÒN", 35),
            piece(ctx, t, "open.png", 370.0, 850.0, 600.0, 0.0, wipe, 40),
            fade(gone, piece(ctx, t, "cloth.png", 500.0 + sway, 945.0, 420.0, 0.0, wipe + 0.2, 41)),
            if t < stuck { note(t, "lau sạch chỗ này", 540.0, 1445.0, 80.0, -2.0, c(8.08)) } else { empty() },
            piece(ctx, t, "grain.png", 406.0, 1000.0, 60.0, 0.0, stuck + 0.2, 42),
            if t >= stuck + 0.4 { fframes::svgr!(<g opacity={ease(t, stuck + 0.4, 0.25)}>
                <line x1="455" y1="990" x2="650" y2="860" stroke={INK} stroke-width="9" />
                <circle cx="800" cy="760" r="200" fill="#EADBBB" stroke={CREAM} stroke-width="18" filter="url(#sh)" />
            </g>) } else { empty() },
            piece(ctx, t, "disc.png", 800.0, 830.0, 270.0, 0.0, stuck + 0.4, 43),
            piece(ctx, t, "grain.png", 795.0, 715.0, 170.0, 0.0, c(10.18) + 0.3, 44),
            note_c(t, "nồi đo sai", 850.0, 1070.0, 64.0, -2.0, wrong, ARROW),
            stamp(t, "cơm sống", 290.0, 1445.0, 380.0, 78.0, -3.0, c(12.72)),
            stamp(t, "cơm khét", 780.0, 1445.0, 380.0, 78.0, 3.0, c(13.38)),
        ]
    }
});

// ─── 8. 1955: one cup of water as the timer ──────────────────────────────
scene!(Toshiba, "s08_history.wav", D8, CAP8, |t, ctx| {
    // The old cooker is a generated stand-in, hence the on-screen label.
    let label = note(9.0, "(ảnh minh họa)", 890.0, 350.0, 36.0, 0.0, 0.0);
    let year = c(4.70);
    if t < year {
        let no = c(2.40);
        let cup = c(3.86);
        vec![
            title(t, "NỒI CƠM NĂM 1955", 45),
            label,
            piece(ctx, t, "old.png", 540.0, 680.0, 640.0, 0.0, 0.0, 46),
            note(t, "tự tắt đầu tiên", 540.0, 1035.0, 78.0, -2.0, c(0.60)),
            piece(ctx, t, "ring.png", 280.0, 1260.0, 300.0, 0.0, no, 47),
            cross(t, 280.0, 1260.0, 105.0, no + 0.35),
            piece(ctx, t, "glass.png", 790.0, 1240.0, 230.0, 0.0, cup, 48),
            note_c(t, "một cốc nước!", 780.0, 1465.0, 64.0, 2.0, cup + 0.1, BLUE),
        ]
    } else {
        let two = c(8.08);
        let pour = c(9.22);
        let wait = c(10.94);
        let empty_at = c(11.92);
        let done = c(12.62);
        let off = c(13.96);
        let gone = ease(t, wait, empty_at + 0.3 - wait);
        let water = ease(t, pour + 0.3, 0.9) * (1.0 - gone);
        let tip = ease(t, pour, 0.5);
        let mid = if t < two { 540.0 } else { 695.0 };
        let p = Pot { rice: 0.35 + 0.27 * gone, water: 0.7 * (1.0 - gone), boil: t >= wait && t < empty_at, hot: 0.0 };
        vec![
            title(9.0, "NỒI CƠM NĂM 1955", 45),
            label,
            if t < two { piece(ctx, 9.0 + t, "old.png", 540.0, 1000.0, 680.0, 0.0, 0.0, 49) } else { piece(ctx, 9.0 + t, "old.png", 210.0, 530.0, 290.0, 0.0, 0.0, 49) },
            note_c(t, "năm 1955", mid, 500.0, 104.0, -2.0, year, ARROW),
            note(t, "hãng Toshiba, Nhật", mid, 600.0, 60.0, -1.0, c(5.76)),
            double_pot(ctx, t, water, t >= wait, two),
            rice_pot(ctx, t, 390.0, 985.0, 480.0, two + 0.15, 50, p),
            if t < wait { note(t, "lớp trong", 905.0, 970.0, 52.0, 2.0, two + 0.2) } else { empty() },
            if t < wait { note(t, "lớp ngoài", 905.0, 1225.0, 52.0, -2.0, two + 0.35) } else { empty() },
            if t < wait { arrow(t, 775.0, 1210.0, 700.0, 1215.0, two + 0.4) } else { empty() },
            if t < wait { arrow(t, 775.0, 955.0, 640.0, 955.0, two + 0.3) } else { empty() },
            if t < wait { piece(ctx, t, "glass.png", 775.0, 750.0, 150.0, -55.0 * tip, pour - 0.2, 51) } else { empty() },
            piece(ctx, t, "clock.png", 880.0, 950.0, 270.0, 0.0, wait, 52),
            if t >= wait { slice(880.0, 950.0, 88.0, 0.333 * gone) } else { empty() },
            note(t, "khoảng", 880.0, 1155.0, 60.0, 1.0, wait),
            note(t, "20 phút", 880.0, 1235.0, 74.0, 1.0, wait),
            if t >= wait && t < off { steam(t, 430.0, 800.0, 220.0, wait) } else { empty() },
            note_c(t, "nước cạn", 210.0, 1385.0, 60.0, -2.0, empty_at, BLUE),
            note_c(t, "cơm chín", 490.0, 1385.0, 60.0, 1.0, done, HEAT),
            stamp(t, "nồi tự tắt", 825.0, 1385.0, 360.0, 70.0, -3.0, off),
        ]
    }
});

// ─── 9. Fumiko ───────────────────────────────────────────────────────────
scene!(Fumiko, "s09_fumiko.wav", D9, CAP9, |t, ctx| {
    // Woman, cooker and places are generated stand-ins, hence the label.
    let label = note(9.0, "(ảnh minh họa)", 890.0, 350.0, 36.0, 0.0, 0.0);
    let roof = c(5.18);
    let bath = c(7.08);
    let snow = c(8.86);
    let wish = c(10.42);
    if t < roof {
        vec![
            title(t, "BÀ FUMIKO NẤU THỬ", 55),
            label,
            piece(ctx, t, "fumiko.png", 620.0, 850.0, 660.0, 0.0, 0.0, 56),
            piece(ctx, t, "old.png", 235.0, 1130.0, 380.0, 0.0, 0.1, 57),
            steam(t, 235.0, 970.0, 170.0, 0.5),
            note(t, "bà Fumiko", 250.0, 520.0, 82.0, -3.0, c(1.92)),
            note_c(t, "có 6 đứa con", 540.0, 1400.0, 92.0, -1.0, c(4.04), ARROW),
        ]
    } else if t < wish {
        vec![
            title(9.0, "BÀ FUMIKO NẤU THỬ", 55),
            label,
            piece(ctx, t, "roof.jpg", 370.0, 580.0, 620.0, -3.0, roof, 58),
            note(t, "trên mái nhà", 865.0, 560.0, 52.0, 3.0, c(5.48)),
            note_c(t, "trời nắng", 865.0, 640.0, 52.0, 3.0, c(6.22), HEAT),
            piece(ctx, t, "bath.jpg", 700.0, 935.0, 620.0, 2.0, bath, 59),
            note(t, "phòng tắm", 205.0, 925.0, 52.0, -3.0, bath + 0.2),
            note_c(t, "đầy hơi nước", 205.0, 1000.0, 46.0, -3.0, c(8.08), BLUE),
            piece(ctx, t, "snow.jpg", 370.0, 1285.0, 620.0, -2.0, snow, 60),
            note(t, "ngoài trời", 865.0, 1265.0, 52.0, 3.0, snow + 0.2),
            note_c(t, "giữa mùa đông", 865.0, 1340.0, 44.0, 3.0, c(9.68), BLUE),
        ]
    } else {
        let three = c(11.78);
        vec![
            title(9.0, "BÀ FUMIKO NẤU THỬ", 55),
            label,
            piece(ctx, 9.0 + t, "fumiko.png", 325.0, 820.0, 540.0, 0.0, 0.0, 56),
            piece(ctx, t, "clock.png", 800.0, 700.0, 400.0, 0.0, wish, 61),
            if t >= three { slice(800.0, 700.0, 132.0, 0.25 * ease(t, three, 0.6)) } else { empty() },
            note_c(t, "3 tiếng", 800.0, 1010.0, 110.0, -2.0, three, ARROW),
            note(t, "mỗi ngày", 800.0, 1110.0, 76.0, -1.0, c(12.16)),
            note(t, "khỏi phải canh nồi cơm", 540.0, 1375.0, 84.0, -1.0, c(12.48)),
        ]
    }
});

// ─── 10. It only waits for the water to run out ──────────────────────────
scene!(Outro, "s10_outro.wav", D10, CAP10, |t, ctx| {
    let one = c(3.52);
    let magnet = c(6.44);
    let spring = c(7.22);
    let end = c(7.86);
    if t < end {
        vec![
            title(t, "CHỈ ĐỢI HẾT NƯỚC", 65),
            piece(ctx, t, "digital.png", 280.0, 610.0, 420.0, 0.0, 0.0, 66),
            note(t, "có màn hình", 290.0, 874.0, 58.0, -1.0, c(1.42)),
            piece(ctx, t, "chip.png", 790.0, 570.0, 340.0, 0.0, c(2.08), 67),
            note(t, "máy tính nhỏ", 790.0, 780.0, 66.0, -1.0, c(2.08)),
            if t >= one { rule(80.0, 918.0, 1000.0, 918.0) } else { empty() },
            piece(ctx, t, "cooker.png", 280.0, 1140.0, 420.0, 0.0, one, 68),
            piece(ctx, t, "ring.png", 670.0, 1130.0, 270.0, 0.0, magnet, 69),
            note(t, "+", 838.0, 1155.0, 110.0, 0.0, spring - 0.15),
            piece(ctx, t, "spring.png", 945.0, 1130.0, 150.0, 0.0, spring, 70),
            note(t, "nam châm", 670.0, 1330.0, 62.0, -2.0, magnet),
            note(t, "lò xo", 945.0, 1330.0, 62.0, 2.0, spring),
        ]
    } else {
        let wait = c(9.62);
        let out = ease(t, wait, 1.0);
        vec![
            title(9.0, "CHỈ ĐỢI HẾT NƯỚC", 65),
            piece(ctx, 9.0 + t, "cooker.png", 540.0, 700.0, 640.0, 0.0, 0.0, 71),
            note(t, "không biết cơm chín", 540.0, 1060.0, 80.0, -1.0, end),
            rice_pot(ctx, t, 280.0, 1290.0, 380.0, wait - 0.2, 72, Pot { rice: 0.35 + 0.27 * out, water: 0.78 * (1.0 - out), boil: out < 0.95, hot: 0.0 }),
            note_c(t, "chỉ đợi", 770.0, 1250.0, 92.0, -2.0, wait, ARROW),
            note_c(t, "hết nước", 770.0, 1370.0, 104.0, -2.0, c(10.28), ARROW),
        ]
    }
});

// ─── The video ───────────────────────────────────────────────────────────
pub struct FframesVidVideo<'a> {
    pub media: &'a FframesVidMedia,
    s1: Hook,
    s2: Boil,
    s3: Dry,
    s4: Magnet,
    s5: Curie,
    s6: Click,
    s7: Kitchen,
    s8: Toshiba,
    s9: Fumiko,
    s10: Outro,
}

impl<'a> FframesVidVideo<'a> {
    pub fn new(media: &'a FframesVidMedia, _title: &str) -> Self {
        Self { media, s1: Hook, s2: Boil, s3: Dry, s4: Magnet, s5: Curie, s6: Click, s7: Kitchen, s8: Toshiba, s9: Fumiko, s10: Outro }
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
