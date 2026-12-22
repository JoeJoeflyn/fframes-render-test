//! Tai nghe chống ồn: Vox-style paper collage, 1080x1920 @ 30 fps.
//! Flow cutouts on kraft paper, stepped (10 fps) motion, captions changing sentence by sentence.
//! Cue times are scene-local seconds = 0.15 s audio offset + Whisper t0
//! (apps/tech-short/timings/tai-nghe-chong-on-vox.json).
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
        "car.png" => (462.0, 266.0),
        "chip.png" => (332.0, 331.0),
        "cup.png" => (255.0, 329.0),
        "door.png" => (196.0, 362.0),
        "ear.png" => (391.0, 630.0),
        "lady.png" => (470.0, 686.0),
        "man.png" => (471.0, 705.0),
        "mic.png" => (324.0, 323.0),
        "phones.png" => (304.0, 325.0),
        "pilot.png" => (390.0, 327.0),
        "plane.png" => (590.0, 176.0),
        "scooter.png" => (448.0, 327.0),
        "seat.png" => (347.0, 330.0),
        "speaker.png" => (329.0, 330.0),
        "talker.png" => (398.0, 325.0),
        "woman.png" => (646.0, 656.0),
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

/// Points of a sound wave drawn from x0 to x1; `f` gives the height at a distance along it.
fn wave_path(x0: f32, x1: f32, y: f32, f: impl Fn(f32) -> f32) -> String {
    let n = 90;
    let mut d = String::new();
    for i in 0..=n {
        let x = x0 + (x1 - x0) * i as f32 / n as f32;
        d.push_str(&format!("{}{x},{} ", if i == 0 { "M" } else { "L" }, y + f((x - x0).abs())));
    }
    d
}

/// Steady sound wave travelling from x0 towards x1. `phase` is in turns: 0.5 is the exact opposite wave.
fn wave<'a>(t: f32, x0: f32, x1: f32, y: f32, amp: f32, len: f32, phase: f32, color: &'static str, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let end = x0 + (x1 - x0) * ease(t, at, 0.5).max(0.02);
    let d = wave_path(x0, end, y, |s| amp * ((s / len - t * 1.4 + phase) * std::f32::consts::TAU).sin());
    fframes::svgr!(<path d={d} fill="none" stroke={color} stroke-width="12" stroke-linecap="round" stroke-linejoin="round" />)
}

/// Uneven sound: speech keeps changing, a horn (`burst`) is silence and then a jolt.
fn rough<'a>(t: f32, x0: f32, x1: f32, y: f32, amp: f32, burst: bool, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let end = x0 + (x1 - x0) * ease(t, at, 0.5).max(0.02);
    let d = wave_path(x0, end, y, |s| {
        let u = s / 100.0 - t * 1.2;
        if burst {
            let k = (u / 3.2).rem_euclid(1.0);
            if k > 0.62 { amp * (u * 22.0).sin() } else { 0.0 }
        } else {
            amp * 0.45 * ((u * 5.1).sin() + (u * 8.7 + 1.0).sin() * (u * 1.7).cos() + 0.5 * (u * 13.3).sin())
        }
    });
    fframes::svgr!(<path d={d} fill="none" stroke={RED} stroke-width="10" stroke-linecap="round" stroke-linejoin="round" />)
}

/// Ear canal in cross-section: two skin-coloured walls leading to the eardrum.
fn canal<'a>(t: f32, at: f32) -> Svgr<'a> {
    let (_, o) = drop_in(t, at);
    fframes::svgr!(
        <g opacity={o}>
            <path d="M60,985 Q400,1010 745,995 L745,960 Q400,975 60,940 Z" fill="#D99A7C" filter="url(#sh)" />
            <path d="M60,1275 Q400,1250 745,1265 L745,1300 Q400,1285 60,1320 Z" fill="#D99A7C" filter="url(#sh)" />
        </g>
    )
}

/// Eardrum seen from the side: a thin skin bulging by `push` px.
fn eardrum<'a>(t: f32, x: f32, y: f32, h: f32, push: f32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let (_, o) = drop_in(t, at);
    let d = format!("M{x},{} Q{},{y} {x},{}", y - h / 2.0, x + 2.0 * push, y + h / 2.0);
    fframes::svgr!(
        <g opacity={o}>
            <path d={d.clone()} fill="none" stroke={CREAM} stroke-width="34" stroke-linecap="round" filter="url(#sh)" />
            <path d={d} fill="none" stroke="#B9604A" stroke-width="20" stroke-linecap="round" />
        </g>
    )
}

fn floor_line<'a>(y: f32) -> Svgr<'a> {
    fframes::svgr!(<line x1="40" y1={y} x2="1040" y2={y} stroke={INK} stroke-width="8" stroke-linecap="round" opacity="0.6" />)
}

/// Door standing on (hinge x, floor y): edge-on when shut, swinging towards the viewer as `open` goes to 1.
fn door<'a>(ctx: &FFramesContext<'a, '_>, x: f32, floor: f32, h: f32, open: f32) -> Svgr<'a> {
    let img = ctx.get_image("door.png").expect("media/door.png").href();
    let w = 58.0 + 250.0 * open;
    let tr = format!("translate({x} {floor}) skewY({})", 9.0 * open);
    fframes::svgr!(
        <g transform={tr}>
            <image href={img} x="0" y={-h} width={w} height={h} preserveAspectRatio="none" filter="url(#sh)" />
        </g>
    )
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
const D1: f32 = 5.92 + VO + TAIL;
const D2: f32 = 12.16 + VO + TAIL;
const D3: f32 = 7.12 + VO + TAIL;
const D4: f32 = 10.27 + VO + TAIL;
const D5: f32 = 8.48 + VO + TAIL;
const D6: f32 = 10.72 + VO + TAIL;
const D7: f32 = 6.48 + VO + TAIL;
const D8: f32 = 14.23 + VO + TAIL;
const D9: f32 = 10.70 + VO + TAIL;

const CAP1: &[(f32, &str)] = &[
    (0.00, "Tai nghe chống ồn thật ra đang phát thêm âm thanh vào tai bạn, thế mà bạn lại thấy im hơn."),
    (5.13, "Nghe vô lý đúng không?"),
];
const CAP2: &[(f32, &str)] = &[
    (0.00, "Muốn hiểu thì phải biết tiếng động là gì đã."),
    (2.39, "Khi xe máy nổ, nó làm không khí xung quanh rung lên."),
    (5.03, "Không khí rung tới tai, cứ đẩy vào rồi lại kéo ra cái màng nhĩ, là lớp da mỏng nằm bên trong tai."),
    (10.19, "Màng nhĩ rung theo, thế là bạn nghe thấy tiếng."),
];
const CAP3: &[(f32, &str)] = &[
    (0.00, "Giờ bạn thử nghĩ tới một cánh cửa."),
    (2.03, "Một người đẩy thì cửa mở ra."),
    (3.49, "Nhưng nếu có người đứng bên kia đẩy lại, mạnh y như vậy, thì cánh cửa đứng yên."),
];
const CAP4: &[(f32, &str)] = &[
    (0.00, "Tai nghe chống ồn cũng làm như thế."),
    (2.21, "Trên tai nghe có mấy cái micro nhỏ xíu để nghe tiếng ồn xung quanh."),
    (5.83, "Con chip bên trong tính thật nhanh, rồi cho loa phát ra một âm thanh ngược hẳn với tiếng ồn đó."),
];
const CAP5: &[(f32, &str)] = &[
    (0.00, "Tiếng ồn đẩy màng nhĩ vào thì âm thanh kia kéo ra, tiếng ồn kéo ra thì nó lại đẩy vào."),
    (4.87, "Một bên đẩy, một bên kéo, nên màng nhĩ gần như đứng yên, và bạn thấy im."),
];
const CAP6: &[(f32, &str)] = &[
    (0.00, "Thế sao đeo rồi mà vẫn nghe người bên cạnh nói chuyện?"),
    (2.75, "Vì tiếng động cơ máy bay cứ ù ù đều đều, nên tai nghe dễ chặn."),
    (6.45, "Còn tiếng nói thì thay đổi liên tục, tiếng còi xe thì bất ngờ, con chip không theo kịp."),
];
const CAP7: &[(f32, &str)] = &[
    (0.00, "Mấy tiếng đó chủ yếu phải nhờ miếng đệm bịt kín quanh tai cản bớt."),
    (3.63, "Cho nên đeo không khít thì tai nghe đắt tiền mấy cũng chống ồn kém đi."),
];
const CAP8: &[(f32, &str)] = &[
    (0.00, "Năm 1978, ông Bose, chủ hãng loa Bose, đeo tai nghe trên máy bay mà tiếng động cơ ồn quá,"),
    (6.29, "nghe nhạc rất chán."),
    (7.55, "Thế là ông nảy ra ý làm tai nghe chống ồn."),
    (9.75, "Hơn 10 năm sau, hãng của ông mới bán ra chiếc đầu tiên, và đó là loại dành cho phi công."),
];
const CAP9: &[(f32, &str)] = &[
    (0.00, "Tóm lại, tai nghe chống ồn không chỉ bịt tai bạn lại,"),
    (3.15, "mà còn phát ra một âm thanh ngược với tiếng ồn, làm tiếng ồn nhỏ hẳn đi."),
    (7.15, "Lần tới đeo vào mà thấy im, thì bạn nhớ là nó vẫn đang phát tiếng vào tai bạn đấy."),
];

// ─── 1. Hook ─────────────────────────────────────────────────────────────
scene!(Hook, "s01_hook.wav", D1, CAP1, |t, ctx| {
    // Noise reaches both ears; the headphones add blue sound and everything goes quiet.
    let calm = 1.0 - ease(t, c(3.98), 0.6);
    vec![
        title(t, "TAI NGHE CHỐNG ỒN", 1),
        wave(t, 10.0, 330.0, 900.0, 62.0 * calm + 2.0, 130.0, 0.0, RED, 0.0),
        wave(t, 1070.0, 750.0, 900.0, 62.0 * calm + 2.0, 130.0, 0.0, RED, 0.0),
        wave(t, 10.0, 330.0, 900.0, 62.0 * calm + 2.0, 130.0, 0.5, BLUE, c(1.40)),
        wave(t, 1070.0, 750.0, 900.0, 62.0 * calm + 2.0, 130.0, 0.5, BLUE, c(1.40)),
        piece(ctx, t, "woman.png", 540.0, 960.0, 640.0, 0.0, 0.0, 2),
        note_c(t, "tiếng ồn", 170.0, 780.0, 58.0, -4.0, 0.3, RED),
        note_c(t, "thêm âm thanh", 540.0, 520.0, 72.0, -2.0, c(1.40), BLUE),
        note(t, "mà lại im hơn?", 540.0, 1410.0, 80.0, -2.0, c(3.98)),
    ]
});

// ─── 2. What sound is ────────────────────────────────────────────────────
scene!(Sound, "s02_sound.wav", D2, CAP2, |t, ctx| {
    let shake = if t >= c(10.04) || t >= c(5.98) { (t * 9.0).sin() } else { 0.0 };
    let zoom = t >= c(4.88);
    vec![
        title(t, "TIẾNG ĐỘNG LÀ GÌ?", 3),
        piece(ctx, t, "scooter.png", 270.0, 620.0, 440.0, 0.0, 0.0, 4),
        piece(ctx, t, "ear.png", 890.0, 610.0, 230.0, 0.0, 0.0, 5),
        wave(t, 500.0, 770.0, 610.0, 55.0, 100.0, 0.0, RED, c(3.28)),
        note(t, "không khí rung", 565.0, 440.0, 52.0, -2.0, c(3.28)),
        if zoom { canal(t, c(4.88)) } else { empty() },
        wave(t, 110.0, 640.0, 1130.0, 60.0, 150.0, 0.0, RED, c(4.88)),
        eardrum(t, 720.0, 1130.0, 250.0, 34.0 * shake, c(4.88)),
        note(t, "đẩy vào", 330.0, 920.0, 56.0, -3.0, c(6.06)),
        note(t, "kéo ra", 580.0, 920.0, 56.0, 3.0, c(6.76)),
        note(t, "màng nhĩ", 850.0, 1410.0, 68.0, 3.0, c(7.40)),
        arrow(t, 850.0, 1345.0, 755.0, 1235.0, c(7.40)),
        note(t, "nghe thấy tiếng!", 400.0, 1420.0, 62.0, -3.0, c(11.26)),
    ]
});

// ─── 3. Two people, one door ─────────────────────────────────────────────
scene!(Door, "s03_door.wav", D3, CAP3, |t, ctx| {
    // Pushed from one side the door swings open; pushed from both sides it stays shut.
    let back = c(4.28);
    let open = ease(t, c(2.40), 0.5) * (1.0 - ease(t, back, 0.4));
    let lean = 46.0 * open;
    let lady_x = 1300.0 - 505.0 * ease(t, c(3.80), 0.4);
    vec![
        title(t, "HAI NGƯỜI ĐẨY CỬA", 6),
        floor_line(1360.0),
        door(ctx, 515.0, 1355.0, 720.0, open),
        if t >= c(1.88) { piece(ctx, t, "man.png", 285.0 + lean, 1040.0, 440.0, 0.0, c(1.88), 7) } else { empty() },
        if t >= c(3.80) { piece(ctx, t, "lady.png", lady_x, 1045.0, 440.0, 0.0, 0.0, 8) } else { empty() },
        if t < c(3.80) { note(t, "đẩy: cửa mở", 760.0, 560.0, 68.0, 3.0, c(2.40)) } else { empty() },
        arrow_c(t, 250.0, 620.0, 480.0, 620.0, c(4.28), RED),
        arrow_c(t, 840.0, 620.0, 610.0, 620.0, c(4.28), BLUE),
        note(t, "mạnh bằng nhau", 540.0, 530.0, 68.0, -2.0, c(5.22)),
        note(t, "cửa đứng yên!", 540.0, 1460.0, 76.0, -2.0, c(6.24)),
    ]
});

// ─── 4. Mic → chip → speaker ─────────────────────────────────────────────
scene!(Chip, "s04_chip.wav", D4, CAP4, |t, ctx| {
    vec![
        title(t, "BÊN TRONG TAI NGHE", 9),
        piece(ctx, t, "phones.png", 540.0, 530.0, 370.0, 0.0, 0.0, 10),
        piece(ctx, t, "mic.png", 185.0, 880.0, 220.0, -3.0, c(3.02), 11),
        note(t, "micro: nghe", 190.0, 1050.0, 54.0, -2.0, c(3.02)),
        arrow(t, 305.0, 880.0, 400.0, 880.0, c(5.68)),
        piece(ctx, t, "chip.png", 540.0, 880.0, 240.0, 2.0, c(5.68), 12),
        note(t, "chip: tính", 540.0, 1050.0, 54.0, 2.0, c(5.68)),
        arrow(t, 675.0, 880.0, 770.0, 880.0, c(7.64)),
        piece(ctx, t, "speaker.png", 895.0, 880.0, 230.0, -2.0, c(7.64), 13),
        note(t, "loa: phát", 895.0, 1050.0, 54.0, -2.0, c(7.64)),
        wave(t, 60.0, 1020.0, 1210.0, 55.0, 190.0, 0.0, RED, c(4.28)),
        wave(t, 60.0, 1020.0, 1210.0, 55.0, 190.0, 0.5, BLUE, c(7.98)),
        note_c(t, "tiếng ồn", 200.0, 1360.0, 52.0, -2.0, c(4.28), RED),
        note_c(t, "âm thanh ngược hẳn", 760.0, 1360.0, 52.0, 1.5, c(8.90), BLUE),
    ]
});

// ─── 5. The two waves cancel at the eardrum ──────────────────────────────
scene!(Cancel, "s05_cancel.wav", D5, CAP5, |t, _ctx| {
    let done = ease(t, c(4.72), 0.7);
    let still = 1.0 - ease(t, c(7.02), 0.4);
    let second = t >= c(2.42);
    vec![
        title(t, "VÌ SAO LẠI IM?", 14),
        note_c(t, "tiếng ồn", 190.0, 430.0, 60.0, -3.0, 0.1, RED),
        wave(t, 60.0, 1020.0, 530.0, 60.0, 240.0, 0.0, RED, 0.0),
        note_c(t, "âm thanh của tai nghe", 420.0, 690.0, 60.0, -2.0, c(1.18), BLUE),
        wave(t, 60.0, 1020.0, 790.0, 60.0, 240.0, 0.5, BLUE, c(1.18)),
        note(t, "cộng lại: gần như phẳng", 400.0, 985.0, 60.0, -1.5, c(4.72)),
        wave(t, 60.0, 780.0, 1160.0, 60.0 * (1.0 - done) + 2.0, 240.0, 0.0, INK, c(4.72)),
        eardrum(t, 860.0, 1160.0, 270.0, 8.0 * still * (t * 9.0).sin(), 0.0),
        if !second { arrow_c(t, 560.0, 1130.0, 800.0, 1130.0, c(0.38), RED) } else { empty() },
        if !second { arrow_c(t, 800.0, 1210.0, 560.0, 1210.0, c(1.66), BLUE) } else { empty() },
        if second && t < c(4.72) { arrow_c(t, 800.0, 1130.0, 560.0, 1130.0, c(2.42), RED) } else { empty() },
        if second && t < c(4.72) { arrow_c(t, 560.0, 1210.0, 800.0, 1210.0, c(3.38), BLUE) } else { empty() },
        note(t, "màng nhĩ", 880.0, 1370.0, 58.0, 2.0, 0.3),
        note(t, "im!", 420.0, 1440.0, 120.0, -5.0, c(7.96)),
    ]
});

// ─── 6. Steady noise is easy, voices and horns are not ───────────────────
scene!(Voices, "s06_voices.wav", D6, CAP6, |t, ctx| {
    let hushed = 60.0 * (1.0 - ease(t, c(5.42), 0.6)) + 2.0;
    vec![
        title(t, "VẪN NGHE TIẾNG NÓI?", 15),
        piece(ctx, t, "talker.png", 235.0, 890.0, 390.0, 0.0, c(1.20), 16),
        piece(ctx, t, "plane.png", 250.0, 540.0, 430.0, 0.0, c(2.68), 17),
        wave(t, 500.0, 1030.0, 540.0, hushed, 150.0, 0.0, RED, c(2.68)),
        note_c(t, "đều đều: dễ chặn", 760.0, 440.0, 58.0, -2.0, c(5.42), BLUE),
        rough(t, 500.0, 1030.0, 900.0, 75.0, false, c(6.42)),
        note_c(t, "thay đổi liên tục", 760.0, 775.0, 58.0, 2.0, c(7.04), RED),
        piece(ctx, t, "car.png", 250.0, 1290.0, 420.0, 0.0, c(8.10), 18),
        rough(t, 500.0, 1030.0, 1290.0, 95.0, true, c(8.10)),
        note_c(t, "bất ngờ", 760.0, 1150.0, 58.0, -2.0, c(8.86), RED),
        note(t, "không theo kịp!", 740.0, 1470.0, 66.0, -2.0, c(9.94)),
    ]
});

// ─── 7. The cushion has to seal ──────────────────────────────────────────
scene!(Seal, "s07_seal.wav", D7, CAP7, |t, ctx| {
    let gap = 170.0 * ease(t, c(4.02), 0.4);
    let leak = t >= c(4.02);
    vec![
        title(t, "ĐEO PHẢI KHÍT", 19),
        piece(ctx, t, "ear.png", 300.0, 880.0, 340.0, 0.0, 0.0, 20),
        piece(ctx, t, "cup.png", 620.0 + gap, 850.0, 480.0, 0.0, 0.0, 21),
        if !leak { note(t, "miếng đệm", 300.0, 480.0, 72.0, -3.0, c(1.44)) } else { empty() },
        if !leak { arrow(t, 360.0, 510.0, 500.0, 640.0, c(1.44)) } else { empty() },
        if !leak { note_c(t, "kín: cản bớt tiếng ồn", 540.0, 1330.0, 70.0, -2.0, c(2.64), BLUE) } else { empty() },
        if leak { arrow_c(t, 540.0, 440.0, 520.0, 800.0, c(4.02) + 0.3, RED) } else { empty() },
        if leak { arrow_c(t, 540.0, 1290.0, 520.0, 950.0, c(4.02) + 0.3, RED) } else { empty() },
        note_c(t, "hở: tiếng ồn lọt vào", 540.0, 1390.0, 76.0, -2.0, c(4.02) + 0.3, RED),
    ]
});

// ─── 8. Bose on the plane, 1978 ──────────────────────────────────────────
scene!(Bose, "s08_bose.wav", D8, CAP8, |t, ctx| {
    // The passenger is anonymous on purpose: face hidden, no likeness of Amar Bose.
    let pilot = c(9.60);
    if t < pilot {
        vec![
            title(t, "ÔNG BOSE, NĂM 1978", 22),
            piece(ctx, t, "seat.png", 520.0, 930.0, 640.0, 0.0, 0.0, 23),
            piece(ctx, t, "plane.png", 810.0, 470.0, 440.0, -4.0, c(4.20), 24),
            wave(t, 20.0, 1060.0, 1330.0, 62.0, 170.0, 0.0, RED, c(4.86)),
            note_c(t, "ồn quá!", 860.0, 780.0, 80.0, 5.0, c(5.36), RED),
            note_c(t, "phải chống ồn!", 310.0, 470.0, 64.0, -4.0, c(7.76), BLUE),
        ]
    } else {
        vec![
            title(9.0, "ÔNG BOSE, NĂM 1978", 22),
            piece(ctx, t, "pilot.png", 540.0, 960.0, 760.0, 0.0, pilot, 25),
            note(t, "hơn 10 năm sau", 540.0, 500.0, 84.0, -2.0, pilot),
            note_c(t, "dành cho phi công", 540.0, 1410.0, 78.0, -2.0, c(13.34), BLUE),
        ]
    }
});

// ─── 9. Summary ──────────────────────────────────────────────────────────
scene!(Outro, "s09_outro.wav", D9, CAP9, |t, ctx| {
    let flat = 1.0 - ease(t, c(5.84), 0.6);
    let last = c(7.00);
    if t < last {
        vec![
            title(t, "TÓM LẠI", 26),
            piece(ctx, t, "phones.png", 540.0, 660.0, 520.0, 0.0, 0.0, 27),
            note(t, "bịt tai", 200.0, 480.0, 70.0, -4.0, c(1.78)),
            note_c(t, "phát âm thanh ngược", 540.0, 1060.0, 72.0, -2.0, c(3.28), BLUE),
            wave(t, 60.0, 1020.0, 1230.0, 70.0 * flat + 2.0, 200.0, 0.0, RED, c(4.08)),
            wave(t, 60.0, 1020.0, 1230.0, 70.0 * flat + 2.0, 200.0, 0.5, BLUE, c(3.28)),
            note(t, "nhỏ hẳn đi", 540.0, 1430.0, 80.0, 2.0, c(5.84)),
        ]
    } else {
        vec![
            title(9.0, "TÓM LẠI", 26),
            wave(t, 330.0, 10.0, 900.0, 20.0, 90.0, 0.0, BLUE, c(9.30)),
            wave(t, 750.0, 1070.0, 900.0, 20.0, 90.0, 0.0, BLUE, c(9.30)),
            piece(ctx, t, "woman.png", 540.0, 960.0, 640.0, 0.0, last, 28),
            note(t, "im…", 860.0, 560.0, 90.0, 5.0, c(7.76)),
            note_c(t, "mà vẫn đang phát tiếng!", 540.0, 1410.0, 74.0, -2.0, c(9.30), BLUE),
        ]
    }
});

// ─── The video ───────────────────────────────────────────────────────────
pub struct FframesVidVideo<'a> {
    pub media: &'a FframesVidMedia,
    s1: Hook,
    s2: Sound,
    s3: Door,
    s4: Chip,
    s5: Cancel,
    s6: Voices,
    s7: Seal,
    s8: Bose,
    s9: Outro,
}

impl<'a> FframesVidVideo<'a> {
    pub fn new(media: &'a FframesVidMedia, _title: &str) -> Self {
        Self { media, s1: Hook, s2: Sound, s3: Door, s4: Chip, s5: Cancel, s6: Voices, s7: Seal, s8: Bose, s9: Outro }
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
