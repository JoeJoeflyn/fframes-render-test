//! Keo 502 dính mọi thứ, sao không dính vào cái lọ của nó?: Vox-style paper collage, 1080x1920 @ 30 fps.
//! Flow cutouts on kraft paper, stepped (10 fps) motion. Blue is always water, amber is always glue.
//! lib.rs is generated from lib.rs.in by ../fill.py: cues are scene-local seconds = 0.15 s audio offset + Whisper t0
//! (apps/tech-short/timings/keo-502-vox.json). Edit lib.rs.in, not lib.rs.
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
        "body.png" => (225.0, 600.0),
        "bowl.png" => (520.0, 336.0),
        "box.png" => (507.0, 344.0),
        "cap.png" => (72.0, 93.0),
        "cotton.png" => (386.0, 275.0),
        "duck.png" => (318.0, 287.0),
        "men.png" => (654.0, 363.0),
        "mug.png" => (565.0, 296.0),
        "paste.png" => (262.0, 383.0),
        "pinch.png" => (578.0, 300.0),
        "plank.png" => (516.0, 138.0),
        "plate.png" => (461.0, 277.0),
        "point.png" => (602.0, 243.0),
        "pour.png" => (496.0, 366.0),
        "print.jpg" => (952.0, 952.0),
        "scope.png" => (548.0, 203.0),
        "shirt.png" => (409.0, 360.0),
        "torch.png" => (566.0, 200.0),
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
const D1: f32 = 8.96 + VO + TAIL;
const D2: f32 = 6.56 + VO + TAIL;
const D3: f32 = 7.60 + VO + TAIL;
const D4: f32 = 9.36 + VO + TAIL;
const D5: f32 = 10.05 + VO + TAIL;
const D6: f32 = 10.34 + VO + TAIL;
const D7: f32 = 11.51 + VO + TAIL;
const D8: f32 = 15.36 + VO + TAIL;
const D9: f32 = 10.30 + VO + TAIL;
const D10: f32 = 12.51 + VO + TAIL;

const CAP1: &[(f32, &str)] = &[
    (0.00, "Keo 502 dính gỗ, dính nhựa, dính luôn cả ngón tay bạn."),
    (3.72, "Vậy mà nó nằm trong cái lọ nhựa mấy tháng trời vẫn lỏng như nước."),
    (6.80, "Sao nó không dính vào chính cái lọ của nó?"),
];
const CAP2: &[(f32, &str)] = &[
    (0.00, "Nhiều người nghĩ keo phải khô đi thì mới dính, giống như hồ dán giấy."),
    (3.52, "Keo 502 thì ngược lại."),
    (5.28, "Nó phải gặp nước thì mới cứng."),
];
const CAP3: &[(f32, &str)] = &[
    (0.00, "Mà nước thì ở đâu cũng có."),
    (1.78, "Trong không khí có hơi nước,"),
    (2.78, "và hơi nước bám một lớp rất mỏng lên hầu hết mọi thứ quanh bạn."),
    (5.76, "Mỏng tới mức mắt không nhìn thấy."),
];
const CAP4: &[(f32, &str)] = &[
    (0.00, "Keo vừa chạm vào lớp nước đó thì những hạt keo nhỏ xíu nối đuôi nhau thành những sợi rất dài."),
    (4.88, "Chỉ trong vài giây, giọt keo từ lỏng thành cứng, và giữ chặt hai món đồ lại với nhau."),
];
const CAP5: &[(f32, &str)] = &[
    (0.00, "Còn trong cái lọ đậy kín thì không khí rất khô, gần như không có nước."),
    (3.88, "Người ta còn pha thêm một chút axit để giữ cho keo không tự cứng lại."),
    (7.50, "Cho nên keo cứ lỏng mãi, cho tới lúc bạn mở nắp."),
];
const CAP6: &[(f32, &str)] = &[
    (0.00, "Vậy sao ngón tay lại dính nhanh đến vậy?"),
    (2.10, "Vì da bạn lúc nào cũng hơi ẩm."),
    (3.76, "Lỡ dính hai ngón tay thì đừng giật ra, rách da đó."),
    (6.44, "Hãy ngâm tay vào nước ấm pha xà phòng, rồi xoay nhẹ cho hai ngón tay rời ra."),
];
const CAP7: &[(f32, &str)] = &[
    (0.00, "Có một thứ còn phải cẩn thận hơn, đó là vải cotton."),
    (3.14, "Keo 502 đổ nhiều lên vải cotton thì cứng rất nhanh và nóng lên,"),
    (6.76, "có khi nóng tới bốc khói, làm bỏng da."),
    (9.08, "Vì vậy, đừng lấy áo hay bông gòn để lau keo."),
];
const CAP8: &[(f32, &str)] = &[
    (0.00, "Loại keo này được tìm ra là do làm hỏng."),
    (2.28, "Năm 1942, một nhóm người Mỹ muốn làm ống ngắm bằng nhựa trong cho súng."),
    (6.86, "Nhưng thứ họ làm ra chạm vào cái gì là dính cái đó, nên họ bỏ."),
    (10.70, "9 năm sau, họ gặp lại nó, và lần này họ mới nhận ra đây là một loại keo rất tốt."),
];
const CAP9: &[(f32, &str)] = &[
    (0.00, "Bây giờ cảnh sát còn dùng loại keo này để tìm hung thủ."),
    (2.64, "Họ bỏ món đồ vào một cái hộp kín, rồi đun nóng keo cho bốc hơi."),
    (6.34, "Hơi keo bám vào chỗ ngón tay từng chạm, và dấu vân tay từ từ hiện ra, màu trắng."),
];
const CAP10: &[(f32, &str)] = &[
    (0.00, "Cho nên lần tới dùng keo 502, bạn chỉ cần bôi một lớp thật mỏng."),
    (4.08, "Bôi dày thì hơi nước không vào được bên trong, keo lại lâu cứng."),
    (7.36, "Và dùng xong thì đậy nắp ngay, vì mỗi lần mở nắp là hơi nước lọt vào,"),
    (11.42, "keo sẽ cứng luôn trong lọ."),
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

const GLUE: &str = "#F0A030";
const HARD: &str = "#F4E3BD";

/// Glue bottle (body.png, 226 px wide) with its red cap taken off by `lift` (0 = closed); `None` hides the cap.
fn bottle<'a>(
    ctx: &FFramesContext<'a, '_>, t: f32, x: f32, y: f32, w: f32, rot: f32, at: f32, lift: Option<f32>, glue: &'static str, inside: Svgr<'a>,
) -> Svgr<'a> {
    let cap = match (lift, ctx.get_image("cap.png")) {
        (Some(up), Some(img)) => {
            let (cw, ch) = dims("cap.png");
            fframes::svgr!(<image href={img.href()} x={113.0 - cw / 2.0 + up * 0.55} y={-14.0 - up * 0.2} width={cw} height={ch} />)
        }
        _ => empty(),
    };
    let solid = if glue == HARD { 0.85 } else { 0.42 };
    piece_with(ctx, t, "body.png", x, y, w, rot, at, 31, fframes::svgr!(
        <g>
            <rect x="22" y="386" width="180" height="192" rx="22" fill={glue} opacity={solid} />
            {inside}
            {cap}
        </g>
    ))
}

/// Coloured disc with a dark rim: blue ones are water, amber ones glue.
fn dot<'a>(x: f32, y: f32, r: f32, fill: &'static str, o: f32) -> Svgr<'a> {
    fframes::svgr!(<circle cx={x} cy={y} r={r} fill={fill} stroke={INK} stroke-width={(r * 0.16).max(2.0)} opacity={o.clamp(0.0, 1.0)} />)
}

/// Water in the air: `n` blue dots drifting inside a box.
fn mist<'a>(t: f32, n: u32, x: f32, y: f32, w: f32, h: f32, r: f32, at: f32) -> Svgr<'a> {
    let v: Vec<Svgr> = (0..n)
        .map(|i| {
            let (a, b) = (hash(i, 71), hash(i, 72));
            let px = x + w * a + 16.0 * (t * 1.3 + 9.0 * b).sin();
            let py = y + h * b + 16.0 * (t * 1.1 + 9.0 * a).cos();
            dot(px, py, r, BLUE, 0.8 * ease(t, at + 0.5 * a, 0.3))
        })
        .collect();
    fframes::svgr!(<g>{v}</g>)
}

/// Thin film of water dots settling on a surface from `x0` to `x1` at height `y`.
fn film<'a>(t: f32, x0: f32, x1: f32, y: f32, at: f32, o: f32) -> Svgr<'a> {
    let n = ((x1 - x0) / 34.0) as u32;
    let v: Vec<Svgr> = (0..n)
        .map(|i| {
            let p = ease(t, at + 0.5 * hash(i, 5), 0.5);
            let tx = x0 + 17.0 + 34.0 * i as f32;
            dot(tx + (1.0 - p) * 200.0 * (hash(i, 6) - 0.5), y - (1.0 - p) * (200.0 + 300.0 * hash(i, 7)), 14.0, BLUE, p.min(o))
        })
        .collect();
    fframes::svgr!(<g>{v}</g>)
}

/// Drop with its point up, `r` wide at the belly, belly centre at (x, y).
fn tear<'a>(x: f32, y: f32, r: f32, fill: &'static str) -> Svgr<'a> {
    let d = format!("M{x},{} Q{},{} {},{y} A{r},{r} 0 0 1 {},{y} Q{},{} {x},{} Z", y - 2.3 * r, x + r * 0.35, y - r, x + r, x - r, x - r * 0.35, y - r, y - 2.3 * r);
    fframes::svgr!(<path d={d} fill={fill} stroke={CREAM} stroke-width="7" filter="url(#sh)" />)
}

/// Drops falling one after another from (x, y0) to y1.
fn drip<'a>(t: f32, x: f32, y0: f32, y1: f32, r: f32, fill: &'static str, at: f32, end: f32) -> Svgr<'a> {
    if t < at || t > end {
        return empty();
    }
    let u = ((t - at) * 1.7).fract();
    tear(x, y0 + (y1 - y0) * u * u, r, fill)
}

/// Puddle of glue.
fn blob<'a>(x: f32, y: f32, rx: f32, ry: f32, fill: &'static str) -> Svgr<'a> {
    if rx < 1.0 {
        return empty();
    }
    fframes::svgr!(
        <g>
            <ellipse cx={x} cy={y} rx={rx} ry={ry} fill={fill} stroke={INK} stroke-width="4" opacity="0.95" />
            <ellipse cx={x - rx * 0.35} cy={y - ry * 0.35} rx={rx * 0.25} ry={ry * 0.2} fill="#FFFDF6" opacity="0.7" />
        </g>
    )
}

/// Irregular stain soaking into cloth.
fn stain<'a>(x: f32, y: f32, r: f32, fill: &'static str) -> Svgr<'a> {
    if r < 1.0 {
        return empty();
    }
    let v: Vec<Svgr> = (0..9u32)
        .map(|i| {
            let a = i as f32 * 0.7;
            let (d, k) = (r * 0.62, r * (0.36 + 0.24 * hash(i, 91)));
            fframes::svgr!(<circle cx={x + d * a.cos()} cy={y + d * 0.8 * a.sin()} r={k} fill={fill} />)
        })
        .collect();
    fframes::svgr!(<g opacity="0.92"><circle cx={x} cy={y} r={r * 0.7} fill={fill} />{v}<ellipse cx={x - r * 0.3} cy={y - r * 0.35} rx={r * 0.2} ry={r * 0.09} fill="#FFFDF6" opacity="0.6" /></g>)
}

/// Vapour or smoke curling up from (x, y).
fn vapor<'a>(t: f32, x: f32, y: f32, w: f32, rise: f32, at: f32, color: &'static str) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let v: Vec<Svgr> = (0..5)
        .map(|k| {
            let u = ((t - at) * 0.6 + k as f32 * 0.37).fract();
            let (x0, y0) = (x + (k as f32 / 4.0 - 0.5) * w, y - u * rise);
            let d = format!("M{x0},{y0} q-26,-28 0,-56 q26,-28 0,-56");
            fframes::svgr!(<path d={d} fill="none" stroke={color} stroke-width="17" stroke-linecap="round" opacity={(1.0 - u) * ((t - at) * 2.0).min(1.0)} />)
        })
        .collect();
    fframes::svgr!(<g>{v}</g>)
}

/// Red marker ring around something.
fn ring<'a>(t: f32, x: f32, y: f32, rx: f32, ry: f32, at: f32) -> Svgr<'a> {
    fade(ease(t, at, 0.25), fframes::svgr!(<ellipse cx={x} cy={y} rx={rx} ry={ry} fill="none" stroke={ARROW} stroke-width="12" />))
}

/// Small print on the picture, inside the camera layer but above its lowest safe line.
fn credit<'a>(text: &'static str) -> Svgr<'a> {
    fframes::svgr!(<text x="540" y="1800" font-family={TITLE} font-size="26" fill={INK} text-anchor="middle">{text}</text>)
}

// ─── 1. Sticks to everything but its own bottle ──────────────────────────
scene!(Hook, "s01_hook.wav", D1, CAP1, |t, ctx| {
    let but = c(3.72);
    let finger = c(2.72);
    if t < but {
        vec![
            drip(t, 555.0, 690.0, 900.0, 15.0, GLUE, 0.1, finger),
            piece(ctx, t, "pour.png", 822.0, 484.0, 570.0, 0.0, 0.0, 3),
            piece(ctx, t, "plank.png", 470.0, 985.0, 780.0, 0.0, 0.0, 4),
            blob(555.0, 928.0, 150.0 * ease(t, 0.5, 1.2), 22.0, GLUE),
            piece(ctx, t, "duck.png", 330.0, 780.0, 330.0, 0.0, c(1.86), 5),
            piece(ctx, t, "mug.png", 830.0, 1290.0, 440.0, 0.0, finger, 6),
            piece(ctx, t, "point.png", 330.0, 1330.0, 640.0, -2.0, finger, 7),
            if t >= finger + 0.3 { blob(640.0, 1245.0, 34.0, 28.0, GLUE) } else { empty() },
            title(t, "KEO 502 DÍNH MỌI THỨ", 1),
        ]
    } else {
        let wave = if t >= c(6.00) && t < c(6.80) { 5.0 * ((t - c(6.00)) * 9.0).sin() } else { 0.0 };
        vec![
            bottle(ctx, t, 540.0, 900.0, 390.0, wave, but, Some(0.0), GLUE, empty()),
            title(9.0, "SAO KHÔNG DÍNH LỌ?", 1),
            note(t, "mấy tháng", 200.0, 760.0, 54.0, -4.0, c(5.40)),
            note(t, "vẫn lỏng", 885.0, 1010.0, 56.0, 3.0, c(6.00)),
            note_c(t, "?", 900.0, 780.0, 300.0, 8.0, c(6.80), ARROW),
        ]
    }
});

// ─── 2. Not by drying: by meeting water ──────────────────────────────────
scene!(Dry, "s02_dry.wav", D2, CAP2, |t, ctx| {
    let glue = c(3.52);
    let wet = c(5.56);
    if t < glue {
        vec![
            piece(ctx, t, "paste.png", 540.0, 860.0, 600.0, 0.0, 0.0, 8),
            title(t, "PHẢI KHÔ MỚI DÍNH?", 2),
            stamp(t, "khô đi mới dính", 540.0, 1420.0, 780.0, 90.0, -2.0, c(0.80)),
        ]
    } else {
        vec![
            piece(ctx, t, "paste.png", 250.0, 960.0, 360.0, 0.0, -1.0, 8),
            cross(t, 250.0, 960.0, 150.0, c(4.56)),
            bottle(ctx, t, 770.0, 960.0, 330.0, 0.0, glue, Some(0.0), GLUE, empty()),
            title(9.0, "KEO 502 THÌ NGƯỢC LẠI", 2),
            if t >= wet { tear(545.0, 590.0 + 22.0 * (t * 5.0).sin() - 200.0 * (1.0 - ease(t, wet, 0.3)), 62.0, BLUE) } else { empty() },
            note_c(t, "nước", 520.0, 760.0, 88.0, -3.0, wet + 0.1, BLUE),
            stamp(t, "gặp nước mới cứng", 540.0, 1500.0, 880.0, 90.0, -2.0, c(6.06)),
        ]
    }
});

// ─── 3. A film of water on everything ────────────────────────────────────
scene!(Water, "s03_water.wav", D3, CAP3, |t, ctx| {
    let film_at = c(2.78);
    let unseen = c(6.70);
    if t < film_at {
        vec![
            piece(ctx, t, "duck.png", 290.0, 760.0, 420.0, 0.0, 0.0, 9),
            piece(ctx, t, "mug.png", 740.0, 1030.0, 560.0, 0.0, 0.0, 10),
            piece(ctx, t, "plank.png", 420.0, 1330.0, 640.0, 0.0, 0.0, 11),
            mist(t, 46, 60.0, 340.0, 960.0, 1100.0, 17.0, 0.35),
            title(t, "NƯỚC Ở KHẮP NƠI", 3),
            stamp(t, "hơi nước", 790.0, 640.0, 440.0, 90.0, 3.0, c(2.20)),
        ]
    } else {
        let o = 1.0 - 0.75 * ease(t, unseen, 0.5);
        vec![
            piece(ctx, t, "duck.png", 560.0, 730.0, 520.0, 0.0, film_at, 9),
            piece(ctx, t, "plank.png", 540.0, 1100.0, 1000.0, 0.0, film_at, 11),
            film(t, 90.0, 990.0, 985.0, film_at + 0.1, o),
            title(9.0, "NƯỚC Ở KHẮP NƠI", 3),
            if t < unseen { note_c(t, "một lớp rất mỏng", 540.0, 1370.0, 88.0, -2.0, c(3.98), BLUE) } else { empty() },
            if t < unseen { arrow_c(t, 540.0, 1270.0, 540.0, 1020.0, c(3.98) + 0.2, BLUE) } else { empty() },
            stamp(t, "mắt không nhìn thấy", 540.0, 1390.0, 900.0, 84.0, -2.0, unseen),
        ]
    }
});

// ─── 4. Glue specks link into chains ─────────────────────────────────────
scene!(Chain, "s04_chain.wav", D4, CAP4, |t, ctx| {
    let link = c(2.62);
    let secs = c(4.88);
    if t < secs {
        let touch = ease(t, c(0.42), 0.5);
        let beads: Vec<Svgr> = (0..3u32)
            .flat_map(|row| (0..10u32).map(move |i| (row, i)))
            .map(|(row, i)| {
                let at = |i: u32| {
                    let p = ease(t, link + 0.13 * i as f32, 0.25);
                    let (fx, fy) = (85.0 + 98.0 * i as f32 + 50.0 * hash(i, row + 20), 450.0 + 180.0 * touch + 175.0 * row as f32 + 110.0 * hash(i, row + 30));
                    let (cx, cy) = (105.0 + 97.0 * i as f32, 640.0 + 190.0 * row as f32 + 34.0 * (i as f32 * 0.9 + row as f32).sin());
                    let j = 8.0 * (1.0 - p) * (t * 6.0 + i as f32).sin();
                    (fx + (cx - fx) * p + j, fy + (cy - fy) * p - j, p)
                };
                let (x, y, p) = at(i);
                let rod = if i > 0 && p > 0.95 {
                    let (x0, y0, _) = at(i - 1);
                    fframes::svgr!(<line x1={x0} y1={y0} x2={x} y2={y} stroke={INK} stroke-width="16" />)
                } else {
                    empty()
                };
                fframes::svgr!(<g>{rod}{dot(x, y, 34.0, GLUE, 1.0)}</g>)
            })
            .collect();
        vec![
            piece(ctx, t, "plank.png", 540.0, 1330.0, 1000.0, 0.0, 0.0, 12),
            film(t, 90.0, 990.0, 1215.0, -1.0, 1.0),
            fframes::svgr!(<g>{beads}</g>),
            title(t, "HẠT KEO NỐI ĐUÔI NHAU", 4),
            if t < link { note(t, "hạt keo nhỏ xíu", 540.0, 390.0, 72.0, -2.0, c(1.64)) } else { empty() },
            stamp(t, "lớp nước", 540.0, 1365.0, 380.0, 72.0, -2.0, c(0.76)),
            stamp(t, "thành sợi rất dài", 540.0, 450.0, 760.0, 84.0, -2.0, c(3.40)),
        ]
    } else {
        let hold = c(7.72);
        let hard = t >= c(6.76);
        let up = ease(t, c(8.26), 0.4);
        let tr = format!("translate(0 {}) rotate({} 540 1000)", -60.0 * up, 14.0 * up * ((t - c(8.26)) * 4.0).cos());
        let glued = vec![
            piece(ctx, t, "plank.png", 540.0, 1110.0, 900.0, 0.0, -1.0, 13),
            if hard { blob(540.0, 1030.0, 200.0, 34.0, HARD) } else { blob(540.0, 1030.0, 185.0 + 18.0 * (t * 7.0).sin(), 34.0, GLUE) },
            piece(ctx, t, "duck.png", 540.0, 830.0, 470.0, 0.0, hold, 14),
        ];
        vec![
            fframes::svgr!(<g transform={tr}>{glued}</g>),
            title(9.0, "TỪ LỎNG THÀNH CỨNG", 4),
            if t < hold { stamp(t, "vài giây", 540.0, 560.0, 480.0, 110.0, -3.0, c(5.28)) } else { empty() },
            if t < hold { note(t, "lỏng", 250.0, 850.0, 110.0, -3.0, c(6.42)) } else { empty() },
            if t < hold { arrow(t, 400.0, 815.0, 660.0, 815.0, c(6.42) + 0.1) } else { empty() },
            if t < hold { note_c(t, "cứng", 820.0, 850.0, 110.0, 3.0, c(6.76), ARROW) } else { empty() },
            note_c(t, "dính chặt!", 540.0, 1450.0, 110.0, -3.0, c(8.26), ARROW),
        ]
    }
});

// ─── 5. Dry air and a little acid keep it runny ──────────────────────────
scene!(Bottle, "s05_bottle.wav", D5, CAP5, |t, ctx| {
    let acid = c(4.80);
    let open = c(9.50);
    let specks: Vec<Svgr> = (0..12u32)
        .map(|i| {
            let (x, y) = (48.0 + 42.0 * (i % 4) as f32 + 14.0 * hash(i, 41), 416.0 + 54.0 * (i / 4) as f32 + 18.0 * hash(i, 42));
            let (dx, dy) = (5.0 * (t * 3.0 + i as f32).sin(), 5.0 * (t * 2.6 + 2.0 * i as f32).cos());
            if i % 3 == 0 { dot(x + dx, y + dy, 9.0, ARROW, ease(t, acid + 0.05 * i as f32, 0.2)) } else { dot(x + dx, y + dy, 10.0, GLUE, 1.0) }
        })
        .collect();
    vec![
        bottle(ctx, t, 540.0, 910.0, 410.0, 0.0, 0.0, Some(150.0 * ease(t, open, 0.35)), GLUE, fframes::svgr!(<g>{specks}</g>)),
        title(t, "TRONG LỌ THÌ SAO?", 5),
        if t < open { note(t, "không khí", 195.0, 720.0, 54.0, -3.0, c(1.36)) } else { empty() },
        if t < open { note(t, "rất khô", 195.0, 795.0, 62.0, -3.0, c(1.70)) } else { empty() },
        if t < open { arrow(t, 300.0, 830.0, 420.0, 960.0, c(1.70) + 0.2) } else { empty() },
        if t >= c(2.62) && t < open { fframes::svgr!(<g>{tear(890.0, 740.0, 62.0, BLUE)}{cross(t, 890.0, 700.0, 95.0, c(3.08))}</g>) } else { empty() },
        if t < open { note_c(t, "chút axit", 180.0, 1150.0, 52.0, -3.0, acid, ARROW) } else { empty() },
        if t < open { arrow(t, 300.0, 1180.0, 400.0, 1205.0, acid + 0.2) } else { empty() },
        note(t, "lỏng mãi", 888.0, 1180.0, 56.0, 3.0, c(8.16)),
        if t >= open { mist(t, 26, 90.0, 380.0, 900.0, 330.0, 17.0, open) } else { empty() },
    ]
});

// ─── 6. Skin is always damp ──────────────────────────────────────────────
scene!(Finger, "s06_finger.wav", D6, CAP6, |t, ctx| {
    let stuck = c(3.76);
    let soak = c(6.44);
    if t < stuck {
        let damp = c(3.00);
        let sweat: Vec<Svgr> = (0..22u32)
            .map(|i| dot(590.0 + 370.0 * hash(i, 51), 768.0 + 58.0 * hash(i, 52), 11.0, BLUE, ease(t, c(2.20) + 0.05 * i as f32, 0.2)))
            .collect();
        vec![
            piece(ctx, t, "point.png", 480.0, 920.0, 1040.0, 0.0, 0.0, 15),
            fframes::svgr!(<g>{sweat}</g>),
            title(t, "SAO TAY DÍNH NHANH?", 6),
            stamp(t, "da luôn hơi ẩm", 540.0, 1370.0, 760.0, 96.0, -2.0, damp),
        ]
    } else if t < soak {
        let no = c(4.80);
        let pull = if t >= no { 7.0 * (t * 20.0).sin() } else { 0.0 };
        vec![
            piece(ctx, t, "pinch.png", 560.0 + pull, 860.0, 940.0, 0.0, stuck, 16),
            blob(270.0 + pull, 1006.0, 36.0, 28.0, GLUE),
            title(9.0, "LỠ DÍNH HAI NGÓN TAY", 6),
            ring(t, 268.0, 1006.0, 140.0, 125.0, stuck + 0.4),
            stamp(t, "đừng giật ra!", 540.0, 1360.0, 760.0, 118.0, -2.0, no),
        ]
    } else {
        let twist = c(8.60);
        let rot = if t >= twist { 7.0 * ((t - twist) * 5.0).sin() } else { 0.0 };
        let y = 790.0 + 140.0 * ease(t, soak + 0.3, 0.4);
        vec![
            vapor(t, 540.0, 880.0, 640.0, 190.0, c(6.98), "#FFFDF6"),
            piece(ctx, t, "bowl.png", 500.0, 1160.0, 860.0, 0.0, soak, 17),
            piece(ctx, t, "pinch.png", 680.0, y, 640.0, rot, soak, 18),
            fframes::svgr!(<g>{(0..16u32).map(|i| {
                fframes::svgr!(<circle cx={360.0 + 240.0 * hash(i, 61)} cy={y + 88.0 + 50.0 * hash(i, 64)} r={16.0 + 20.0 * hash(i, 62)} fill={if i % 2 == 0 { "#EDEBE4" } else { "#DAD8D0" }} opacity="0.95" />)
            }).collect::<Vec<Svgr>>()}</g>),
            title(9.0, "NGÂM TAY VÀO NƯỚC ẤM", 6),
            note(t, "nước ấm", 250.0, 560.0, 84.0, -3.0, c(6.98)),
            note(t, "+ xà phòng", 250.0, 660.0, 72.0, -3.0, c(7.54)),
            stamp(t, "xoay nhẹ cho rời ra", 540.0, 1462.0, 880.0, 86.0, -2.0, twist),
        ]
    }
});

// ─── 7. Cotton heats up ──────────────────────────────────────────────────
scene!(Cotton, "s07_cotton.wav", D7, CAP7, |t, ctx| {
    let glue = c(3.14);
    let pour = c(4.02);
    let hot = c(5.96);
    let so = c(9.08);
    if t < so {
        let r = 170.0 * ease(t, pour, 0.9);
        let fill = if t >= hot { HEAT } else if t >= c(5.28) { HARD } else { GLUE };
        vec![
            piece(ctx, t, "shirt.png", 500.0, 990.0, 880.0, 0.0, 0.0, 19),
            stain(500.0, 1020.0, r, fill),
            drip(t, 565.0, 700.0, 960.0, 17.0, GLUE, pour, hot),
            if t >= glue && t < hot { piece(ctx, t, "pour.png", 830.0, 487.0, 570.0, 0.0, glue, 20) } else { empty() },
            vapor(t, 500.0, 940.0, 260.0, 330.0, c(7.30), "#6B625A"),
            title(t, "CẨN THẬN VẢI COTTON", 7),
            if t < glue { note_c(t, "vải cotton", 500.0, 1060.0, 110.0, -3.0, c(2.12), ARROW) } else { empty() },
            note_c(t, "nóng lên!", 800.0, 560.0, 82.0, 4.0, hot, ARROW),
            stamp(t, "làm bỏng da", 540.0, 1440.0, 700.0, 108.0, -2.0, c(8.04)),
        ]
    } else {
        vec![
            piece(ctx, t, "shirt.png", 290.0, 820.0, 500.0, -3.0, so, 21),
            piece(ctx, t, "cotton.png", 790.0, 860.0, 480.0, 3.0, so, 22),
            title(9.0, "ĐỪNG LẤY ĐỂ LAU KEO", 7),
            cross(t, 290.0, 830.0, 170.0, c(9.72)),
            cross(t, 790.0, 860.0, 170.0, c(10.28)),
            note(t, "áo", 290.0, 1170.0, 100.0, -3.0, c(9.72)),
            note(t, "bông gòn", 790.0, 1170.0, 88.0, 3.0, c(10.28)),
            stamp(t, "đừng lau keo!", 540.0, 1410.0, 780.0, 112.0, -2.0, c(10.90)),
        ]
    }
});

// ─── 8. Found by a failure ───────────────────────────────────────────────
scene!(Coover, "s08_coover.wav", D8, CAP8, |t, ctx| {
    let year = c(2.28);
    let but = c(6.86);
    let again = c(10.70);
    if t < but {
        vec![
            piece(ctx, t, "men.png", 540.0, 740.0, 980.0, 0.0, 0.0, 23),
            title(t, "TÌM RA NHỜ LÀM HỎNG", 8),
            stamp(t, "1942", 200.0, 460.0, 290.0, 110.0, -5.0, year),
            piece(ctx, t, "scope.png", 540.0, 1210.0, 700.0, -2.0, c(5.16), 24),
            note(t, "ống ngắm cho súng", 540.0, 1450.0, 84.0, -2.0, c(5.16) + 0.2),
            credit("Hình minh họa"),
        ]
    } else if t < again {
        let stick = c(8.16);
        vec![
            piece(ctx, t, "scope.png", 520.0, 880.0, 820.0, 0.0, but, 24),
            piece(ctx, t, "duck.png", 270.0, 610.0, 300.0, -10.0, stick, 25),
            piece(ctx, t, "torch.png", 700.0, 1150.0, 560.0, 12.0, stick + 0.25, 26),
            piece(ctx, t, "mug.png", 800.0, 620.0, 370.0, 8.0, stick + 0.5, 27),
            if t >= stick { blob(290.0, 755.0, 62.0, 34.0, GLUE) } else { empty() },
            if t >= stick + 0.25 { blob(600.0, 1035.0, 62.0, 34.0, GLUE) } else { empty() },
            if t >= stick + 0.5 { blob(770.0, 745.0, 62.0, 34.0, GLUE) } else { empty() },
            title(9.0, "CHẠM GÌ DÍNH ĐÓ", 8),
            stamp(t, "dính hết!", 270.0, 1290.0, 460.0, 104.0, -4.0, c(8.90)),
            cross(t, 540.0, 880.0, 330.0, c(9.90)),
            credit("Hình minh họa"),
        ]
    } else {
        let real = c(13.48);
        vec![
            piece(ctx, t, "men.png", 540.0, 740.0, 980.0, 0.0, again, 23),
            title(9.0, "9 NĂM SAU", 8),
            stamp(t, "1951", 200.0, 460.0, 290.0, 110.0, -5.0, again + 0.2),
            bottle(ctx, t, 760.0, 1130.0, 260.0, 8.0, real, Some(0.0), GLUE, empty()),
            note(t, "à, đây là", 330.0, 1170.0, 88.0, -3.0, c(13.88)),
            stamp(t, "keo rất tốt!", 330.0, 1330.0, 560.0, 92.0, -3.0, c(14.66)),
            credit("Hình minh họa"),
        ]
    }
});

// ─── 9. Fingerprints ─────────────────────────────────────────────────────
scene!(Print, "s09_print.wav", D9, CAP9, |t, ctx| {
    let vap = c(6.34);
    let mark = c(8.34);
    if t < vap {
        let shut = c(3.76);
        let boil = c(4.66);
        vec![
            piece(ctx, t, "box.png", 540.0, 900.0, 1000.0, 0.0, 0.0, 28),
            piece(ctx, t, "torch.png", 350.0, 1040.0, 460.0, 0.0, c(2.94), 29),
            piece(ctx, t, "plate.png", 760.0, 1010.0, 270.0, 0.0, boil, 30),
            vapor(t, 740.0, 920.0, 130.0, 130.0, c(5.38), GLUE),
            vapor(t, 420.0, 880.0, 330.0, 90.0, c(5.38) + 0.3, GLUE),
            fade(ease(t, shut, 0.3), fframes::svgr!(<rect x="78" y="622" width="924" height="560" fill="#CFE4EA" opacity="0.22" stroke={CREAM} stroke-width="14" />)),
            title(t, "CẢNH SÁT CŨNG DÙNG", 9),
            note(t, "hộp kín", 260.0, 500.0, 96.0, -3.0, shut),
            if t < c(2.94) { stamp(t, "tìm hung thủ", 540.0, 1400.0, 640.0, 100.0, -2.0, c(1.72)) } else { empty() },
            stamp(t, "đun nóng keo", 540.0, 1400.0, 700.0, 100.0, -2.0, boil),
        ]
    } else if t < mark {
        vec![
            vapor(t, 540.0, 820.0, 860.0, 260.0, vap, GLUE),
            piece(ctx, t, "torch.png", 540.0, 930.0, 1000.0, 0.0, vap, 29),
            title(9.0, "CẢNH SÁT CŨNG DÙNG", 9),
            ring(t, 500.0, 930.0, 120.0, 110.0, c(6.94)),
            note_c(t, "chỗ ngón tay từng chạm", 540.0, 1260.0, 76.0, -2.0, c(6.94), ARROW),
        ]
    } else {
        let dark = 0.97 * (1.0 - ease(t, mark + 0.2, 1.3));
        vec![
            piece_with(ctx, t, "print.jpg", 540.0, 850.0, 900.0, -1.0, mark, 32, fframes::svgr!(<rect x="26" y="26" width="900" height="900" fill="#1C1A18" opacity={dark} />)),
            title(9.0, "DẤU VÂN TAY HIỆN RA", 9),
            stamp(t, "màu trắng", 540.0, 1450.0, 560.0, 108.0, -2.0, c(9.64)),
            credit("Hình minh họa"),
        ]
    }
});

// ─── 10. Thin layer, cap on ──────────────────────────────────────────────
scene!(Thin, "s10_thin.wav", D10, CAP10, |t, ctx| {
    let thick = c(4.08);
    let done = c(7.36);
    let open = c(9.24);
    if t < done {
        let thin = c(3.16);
        let grow = ease(t, thick, 0.4);
        vec![
            piece(ctx, t, "plank.png", 540.0, 700.0, 860.0, 0.0, 0.0, 33),
            fade(ease(t, thin, 0.3), fframes::svgr!(<rect x="170" y="604" width="740" height="16" rx="8" fill={GLUE} stroke={INK} stroke-width="3" />)),
            if t < thin { piece(ctx, t, "pour.png", 822.0, 400.0, 570.0, 0.0, 0.0, 35) } else { empty() },
            title(t, "DÙNG SAO CHO ĐÚNG?", 10),
            note(t, "một lớp thật mỏng", 540.0, 500.0, 84.0, -2.0, thin),
            piece(ctx, t, "plank.png", 540.0, 1330.0, 860.0, 0.0, thick, 34),
            if t >= thick { fframes::svgr!(<rect x="170" y={1245.0 - 170.0 * grow} width="740" height={170.0 * grow + 1.0} rx="30" fill={GLUE} stroke={INK} stroke-width="4" />) } else { empty() },
            film(t, 170.0, 910.0, 1060.0, c(4.74), 1.0),
            note(t, "dày quá", 230.0, 960.0, 84.0, -3.0, thick + 0.2),
            note_c(t, "nước không vào được", 700.0, 960.0, 56.0, -2.0, c(5.08), BLUE),
            note(t, "bên trong vẫn lỏng", 540.0, 1185.0, 72.0, 0.0, c(6.50)),
        ]
    } else {
        let hard = c(11.68);
        let shut = ease(t, c(8.18), 0.3);
        let lift = if t < open { 170.0 * (1.0 - shut) } else { 170.0 * ease(t, open + 0.2, 0.3) };
        let fall: Vec<Svgr> = (0..14u32)
            .map(|i| {
                let u = ((t - c(10.54)) * 0.9 + hash(i, 81)).max(0.0).fract();
                let x = 110.0 + (130.0 * (hash(i, 82) - 0.5)) * (1.0 - u);
                dot(x, -90.0 + 440.0 * u, 9.0, BLUE, if t >= c(10.54) { 1.0 } else { 0.0 })
            })
            .collect();
        vec![
            bottle(ctx, t, 540.0, 910.0, 410.0, 0.0, done, Some(lift), if t >= hard { HARD } else { GLUE }, fframes::svgr!(<g>{fall}</g>)),
            title(9.0, "NHỚ ĐẬY NẮP NGAY", 10),
            if t < open { stamp(t, "đậy nắp ngay", 240.0, 760.0, 370.0, 52.0, -4.0, c(8.18)) } else { empty() },
            if t >= open { mist(t, 22, 60.0, 360.0, 960.0, 260.0, 17.0, open + 0.2) } else { empty() },
            note_c(t, "hơi nước", 200.0, 760.0, 60.0, -3.0, c(10.22), BLUE),
            note_c(t, "lọt vào", 200.0, 830.0, 60.0, -3.0, c(10.54), BLUE),
            note_c(t, "cứng", 880.0, 1130.0, 92.0, 3.0, hard, ARROW),
            note_c(t, "trong lọ!", 880.0, 1220.0, 54.0, 3.0, hard + 0.2, ARROW),
        ]
    }
});

// ─── The video ───────────────────────────────────────────────────────────
pub struct FframesVidVideo<'a> {
    pub media: &'a FframesVidMedia,
    s1: Hook,
    s2: Dry,
    s3: Water,
    s4: Chain,
    s5: Bottle,
    s6: Finger,
    s7: Cotton,
    s8: Coover,
    s9: Print,
    s10: Thin,
}

impl<'a> FframesVidVideo<'a> {
    pub fn new(media: &'a FframesVidMedia, _title: &str) -> Self {
        Self { media, s1: Hook, s2: Dry, s3: Water, s4: Chain, s5: Bottle, s6: Finger, s7: Cotton, s8: Coover, s9: Print, s10: Thin }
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
