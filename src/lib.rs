//! Đứt cáp thì thang máy có rơi không?: Vox-style paper collage, 1080x1920 @ 30 fps.
//! Flow cutouts on kraft paper, stepped (10 fps) motion. Red marks what saves the lift.
//! lib.rs is generated from lib.rs.in by ../fill.py: cues are scene-local seconds = 0.15 s audio offset + Whisper t0
//! (apps/tech-short/timings/thang-may-vox.json). Edit lib.rs.in, not lib.rs.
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
        "alarm.png" => (528.0, 508.0),
        "betty.png" => (200.0, 648.0),
        "bomber.png" => (601.0, 225.0),
        "car.png" => (426.0, 634.0),
        "crowd.png" => (505.0, 329.0),
        "doorway.png" => (430.0, 623.0),
        "fly.png" => (169.0, 270.0),
        "frayed.png" => (184.0, 319.0),
        "governor.png" => (319.0, 330.0),
        "group.png" => (440.0, 332.0),
        "man.png" => (226.0, 625.0),
        "otis.png" => (452.0, 708.0),
        "pile.png" => (562.0, 311.0),
        "ride.jpg" => (1228.0, 712.0),
        "seesaw.png" => (549.0, 187.0),
        "sheave.png" => (328.0, 334.0),
        "swing.png" => (484.0, 287.0),
        "tower.png" => (261.0, 678.0),
        "walker.png" => (313.0, 618.0),
        "wedge.png" => (470.0, 513.0),
        "weight.png" => (160.0, 353.0),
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
const D1: f32 = 9.69 + VO + TAIL;
const D2: f32 = 10.87 + VO + TAIL;
const D3: f32 = 14.07 + VO + TAIL;
const D4: f32 = 12.61 + VO + TAIL;
const D5: f32 = 14.40 + VO + TAIL;
const D6: f32 = 18.84 + VO + TAIL;
const D7: f32 = 18.54 + VO + TAIL;
const D8: f32 = 21.05 + VO + TAIL;
const D9: f32 = 16.06 + VO + TAIL;
const D10: f32 = 13.96 + VO + TAIL;

const CAP1: &[(f32, &str)] = &[
    (0.00, "Đang đi thang máy, tự nhiên thang khựng lại một cái."),
    (2.50, "Chắc ai cũng từng nghĩ: lỡ đứt cáp thì sao?"),
    (5.06, "Trong phim, cáp vừa đứt là thang rơi thẳng xuống đất."),
    (7.62, "Ngoài đời thì gần như không bao giờ có chuyện đó."),
];
const CAP2: &[(f32, &str)] = &[
    (0.00, "Trước hết, thang máy không treo trên một sợi cáp."),
    (2.20, "Thường thì có từ hai tới sáu sợi, nhà cao tầng còn nhiều hơn nữa."),
    (5.38, "Mà chỉ một sợi thôi cũng đủ sức giữ cả cái thang chở đầy người."),
    (8.67, "Đứt một sợi thì mấy sợi kia vẫn giữ được."),
];
const CAP3: &[(f32, &str)] = &[
    (0.00, "Ở đầu bên kia của mấy sợi cáp là một khối rất nặng."),
    (2.78, "Thang đi lên thì khối này đi xuống, giống như cái bập bênh."),
    (5.88, "Khối này nặng hơn cái thang lúc không có người."),
    (8.58, "Cho nên nếu bạn đi một mình, mà máy kéo với phanh đều hỏng, thì thang không rơi xuống."),
    (12.86, "Nó bị kéo ngược lên."),
];
const CAP4: &[(f32, &str)] = &[
    (0.00, "Vậy lỡ đứt hết cáp thì sao?"),
    (1.76, "Lúc đó, có một bộ phận mà ít ai nhìn thấy sẽ cứu bạn."),
    (4.66, "Phía trên cùng có một cái bánh xe nhỏ, nối với thang bằng một sợi dây riêng."),
    (8.42, "Thang chạy thì bánh xe quay theo."),
    (10.44, "Thang chạy càng nhanh, bánh xe quay càng nhanh."),
];
const CAP5: &[(f32, &str)] = &[
    (0.00, "Trên bánh xe có hai cục nặng."),
    (1.70, "Bình thường, chúng nằm yên."),
    (3.40, "Nhưng khi bánh xe quay nhanh quá, chúng bị văng ra ngoài,"),
    (6.24, "giống như lúc bạn ngồi trên đu quay,"),
    (7.80, "quay càng nhanh thì người càng bị kéo ra phía ngoài."),
    (10.56, "Khi văng ra, hai cục này làm bánh xe kẹt cứng, và sợi dây cũng đứng lại theo."),
];
const CAP6: &[(f32, &str)] = &[
    (0.00, "Thang thì đang rơi, mà sợi dây thì đứng yên."),
    (2.56, "Thế là sợi dây giật mạnh một cái cần gắn trên thang."),
    (5.08, "Cái cần này kéo mấy miếng thép kẹp chặt vào hai thanh ray ở hai bên."),
    (8.48, "Giống như bạn chèn một miếng gỗ dưới khe cửa, càng đẩy cửa thì nó càng kẹt cứng."),
    (12.66, "Thang càng muốn rơi, mấy miếng thép càng kẹp chặt."),
    (15.06, "Tất cả những thứ này không cần tới điện, nên lỡ cúp điện thì vẫn cứu được bạn."),
];
const CAP7: &[(f32, &str)] = &[
    (0.00, "Hồi xưa, người ta không dám đi thang máy, vì dây đứt là chết."),
    (3.92, "Năm 1854, ở New York,"),
    (6.52, "ông Otis đứng trên một cái sàn được kéo lên cao, trước mặt rất đông người,"),
    (10.24, "rồi cho người cắt đứt sợi dây."),
    (11.92, "Cái sàn chỉ tụt xuống một chút rồi đứng lại, nhờ một cái lò xo móc vào hai bên."),
    (16.10, "Bây giờ, tên của ông vẫn còn trên rất nhiều thang máy."),
];
const CAP8: &[(f32, &str)] = &[
    (0.00, "Vậy đã có lần nào đứt hết cáp chưa?"),
    (2.08, "Có."),
    (2.88, "Năm 1945, một chiếc máy bay ném bom lạc trong sương mù,"),
    (6.64, "đâm vào tòa nhà cao nhất thế giới lúc đó, cũng ở New York."),
    (9.84, "Cú đâm làm đứt cáp thang máy, đứt luôn cả sợi dây nối với cái bánh xe nhỏ,"),
    (13.80, "nên mấy miếng thép không kẹp lại được."),
    (15.94, "Một chiếc thang rơi xuống 75 tầng."),
    (18.24, "Bên trong là cô Betty, nhân viên bấm thang máy ở đó."),
];
const CAP9: &[(f32, &str)] = &[
    (0.00, "Vậy mà cô vẫn sống."),
    (1.74, "Thang lao xuống quá nhanh, không khí bên dưới thoát ra không kịp,"),
    (4.92, "nên bị ép lại thành một cái đệm hơi."),
    (6.86, "Còn dây cáp đứt thì cuộn thành đống ở dưới đáy, đỡ thêm một phần."),
    (9.98, "Cô bị gãy lưng và gãy cổ, nhưng được cứu kịp."),
    (12.78, "Tới nay, chưa có ai khác rơi thang máy từ độ cao như vậy mà còn sống."),
];
const CAP10: &[(f32, &str)] = &[
    (0.00, "Cho nên lần tới thang có khựng lại, bạn đừng sợ nó rơi."),
    (3.06, "Cái đáng sợ hơn là cánh cửa."),
    (4.58, "Đã có nhiều người chết vì cửa mở ra, họ không nhìn, bước vào mà thang không có ở đó."),
    (8.70, "Vậy nên thang bị kẹt thì bấm chuông rồi đợi, đừng cạy cửa."),
    (11.66, "Và trước khi bước vào, nhớ nhìn xuống một cái."),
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

/// Snapped rope hanging from (x, y1) down to its frayed end at y2.
fn snapped<'a>(ctx: &FFramesContext<'a, '_>, x: f32, y1: f32, y2: f32, w: f32) -> Svgr<'a> {
    let k = w / 52.0; // the rope in frayed.png is 52 px thick
    let end = ctx.get_image("frayed.png").map_or(empty(), |img| {
        fframes::svgr!(<image href={img.href()} x={x - 86.0 * k} y={y2 - 30.0 * k} width={184.0 * k} height={319.0 * k} />)
    });
    fframes::svgr!(<g>{rope(x, y1, x, y2, w)}{end}</g>)
}

/// Lift cabin, 426 x 634 px of art scaled to `w`, with somebody in it ("" = nobody).
fn cab<'a>(ctx: &FFramesContext<'a, '_>, t: f32, x: f32, y: f32, w: f32, at: f32, seed: u32, who: &'static str) -> Svgr<'a> {
    let top = (!who.is_empty()).then(|| ctx.get_image(who)).flatten().map_or(empty(), |img| {
        let (iw, ih) = dims(who);
        let (h, k) = (440.0, 440.0 / ih);
        fframes::svgr!(<image href={img.href()} x={214.0 - iw * k / 2.0} y={586.0 - h} width={iw * k} height={h} />)
    });
    piece_with(ctx, t, "car.png", x, y, w, 0.0, at, seed, top)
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

/// The small wheel on top with its two weights; `out` 0 = tucked in, 1 = flung out.
fn governor<'a>(ctx: &FFramesContext<'a, '_>, t: f32, x: f32, y: f32, w: f32, angle: f32, out: f32, at: f32) -> Svgr<'a> {
    if t < at {
        return empty();
    }
    let (_, o) = drop_in(t, at);
    let part = |name: &'static str, tr: String, w: f32| {
        let (iw, ih) = dims(name);
        let h = w * ih / iw;
        ctx.get_image(name).map_or(empty(), |img| fframes::svgr!(<g transform={tr}><image href={img.href()} x={-w / 2.0} y={-h / 2.0} width={w} height={h} filter="url(#sh)" /></g>))
    };
    let r = w * (0.20 + 0.21 * out);
    let fly = |a: f32| {
        let q = a.to_radians();
        part("fly.png", format!("translate({} {}) rotate({})", x + r * q.cos(), y + r * q.sin(), a + 90.0), w * 0.2)
    };
    fframes::svgr!(
        <g opacity={o}>
            {part("governor.png", format!("translate({x} {y}) rotate({angle})"), w)}
            {if out >= 0.0 { fly(angle + 45.0) } else { empty() }}
            {if out >= 0.0 { fly(angle + 225.0) } else { empty() }}
        </g>
    )
}

/// Speed lines above something that is falling.
fn streaks<'a>(t: f32, x: f32, y: f32, w: f32, o: f32) -> Svgr<'a> {
    let v: Vec<Svgr> = (0..7)
        .map(|i| {
            let px = x - w / 2.0 + w * (i as f32 + 0.5) / 7.0;
            let len = 80.0 + 120.0 * hash(i, 5 + (t * 10.0) as u32);
            fframes::svgr!(<line x1={px} y1={y - len} x2={px} y2={y} stroke={INK} stroke-width="8" stroke-linecap="round" opacity="0.55" />)
        })
        .collect();
    fade(o, fframes::svgr!(<g>{v}</g>))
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

// ─── 1. The jolt everyone knows ──────────────────────────────────────────
scene!(Hook, "s01_hook.wav", D1, CAP1, |t, ctx| {
    let jolt = c(1.39);
    let ask = c(3.84);
    let film = c(5.70);
    let real = c(7.62);
    let shake = if t >= jolt && t < jolt + 0.5 { 16.0 * ((t - jolt) * 26.0).sin() * (1.0 - (t - jolt) / 0.5) } else { 0.0 };
    if t < real {
        let up = 150.0 * (1.0 - ease(t, 0.0, jolt));
        let f = (t - film).max(0.0);
        let y = 960.0 + up + shake + 1500.0 * f * f;
        let snap = (t - film).clamp(0.0, 0.2) * 5.0;
        vec![
            if t < film { rope(540.0, 0.0, 540.0, y - 330.0, 26.0) } else { snapped(ctx, 540.0, 0.0, 560.0 - 140.0 * snap, 26.0) },
            cab(ctx, t, 540.0, y, 450.0, 0.0, 2, "man.png"),
            if t >= film { streaks(t, 540.0, y - 350.0, 380.0, 1.0) } else { empty() },
            title(t, "ĐỨT CÁP THÌ CÓ RƠI?", 1),
            if t < ask { note_c(t, "khựng!", 905.0, 760.0, 88.0, 8.0, jolt, ARROW) } else { empty() },
            note_c(t, "đứt cáp thì sao?", 805.0, 470.0, 54.0, 3.0, ask, ARROW),
            if t < film { arrow(t, 690.0, 500.0, 575.0, 530.0, ask + 0.2) } else { empty() },
            note(t, "trong phim", 235.0, 520.0, 62.0, -4.0, c(5.06)),
        ]
    } else {
        vec![
            rope(540.0, 0.0, 540.0, 630.0, 26.0),
            cab(ctx, 9.0 + t, 540.0, 960.0, 450.0, 0.0, 2, "man.png"),
            title(9.0, "ĐỨT CÁP THÌ CÓ RƠI?", 1),
            note(t, "ngoài đời", 235.0, 520.0, 68.0, -4.0, real),
            stamp(t, "gần như không bao giờ", 540.0, 1400.0, 920.0, 74.0, -2.0, c(8.10)),
        ]
    }
});

// ─── 2. Not one cable ────────────────────────────────────────────────────
scene!(Cables, "s02_cables.wav", D2, CAP2, |t, ctx| {
    let many = c(2.80);
    let one = c(5.84);
    let full = c(7.90);
    let cut = c(8.67);
    let x = |i: usize| 415.0 + 50.0 * i as f32;
    let ropes: Vec<Svgr> = (0..6)
        .map(|i| {
            let at = if i == 2 { 0.0 } else { many + 0.13 * i as f32 };
            if t < at {
                return empty();
            }
            let dim = if i != 2 && t >= one && t < cut { 0.16 } else { 1.0 };
            let y0 = 440.0 + (160.0f32.powi(2) - (x(i) - 540.0).powi(2)).sqrt(); // lower rim of the wheel
            let s = if i == 4 && t >= cut { snapped(ctx, x(i), y0, y0 + 45.0, 20.0) } else { rope(x(i), y0, x(i), 800.0, 20.0) };
            fade(dim, s)
        })
        .collect();
    let sag = if t >= cut && t < cut + 0.35 { 10.0 * ((t - cut) * 30.0).sin() } else { 0.0 };
    vec![
        fframes::svgr!(<g>{ropes}</g>),
        piece(ctx, t, "sheave.png", 540.0, 450.0, 330.0, 0.0, 0.0, 11),
        cab(ctx, t, 540.0, 1110.0 + sag, 440.0, 0.0, 12, ""),
        piece(ctx, t, "group.png", 540.0, 1276.0 + sag, 300.0, 0.0, full, 13),
        title(t, "KHÔNG CHỈ MỘT SỢI CÁP", 10),
        if t < many { note(t, "một sợi?", 800.0, 660.0, 76.0, 3.0, c(0.80)) } else { empty() },
        if t < many { cross(t, 800.0, 640.0, 95.0, c(1.34)) } else { empty() },
        if t < one { note_c(t, "2 tới 6 sợi", 210.0, 650.0, 58.0, -4.0, many, ARROW) } else { empty() },
        if t < one { note(t, "nhà cao tầng", 870.0, 640.0, 52.0, 2.0, c(4.10)) } else { empty() },
        if t < one { note(t, "còn nhiều hơn", 870.0, 710.0, 52.0, 2.0, c(4.74)) } else { empty() },
        if t < cut { note_c(t, "1 sợi", 210.0, 610.0, 96.0, -4.0, one, ARROW) } else { empty() },
        if t < cut { note(t, "cũng giữ nổi", 210.0, 700.0, 52.0, -4.0, c(6.80)) } else { empty() },
        if t < cut { arrow(t, 320.0, 600.0, 490.0, 600.0, one + 0.2) } else { empty() },
        note(t, "đứt 1 sợi", 855.0, 600.0, 72.0, 3.0, cut),
        note_c(t, "vẫn giữ được!", 210.0, 660.0, 48.0, -4.0, c(10.22), ARROW),
    ]
});

// ─── 3. The heavy block at the other end ─────────────────────────────────
scene!(Weight, "s03_weight.wav", D3, CAP3, |t, ctx| {
    let block = c(1.58);
    let up = c(2.78);
    let saw = c(5.03);
    let heavy = c(6.18);
    let alone = c(9.10);
    let broken = c(10.70);
    let pull = c(12.86);
    let m = ease(t, up, 1.2) - ease(t, heavy - 0.4, 1.0) + 1.05 * ease(t, pull, 0.9);
    let (cy, wy) = (1010.0 - 120.0 * m, 860.0 + 120.0 * m);
    let tilt = 9.0 * (ease(t, saw, 0.5) - 2.0 * ease(t, saw + 0.7, 0.5)) * if t < heavy { 1.0 } else { 0.0 };
    vec![
        rope(388.0, 440.0, 330.0, cy - 270.0, 22.0),
        if t >= block { rope(692.0, 440.0, 770.0, wy - 200.0, 22.0) } else { empty() },
        piece(ctx, t, "sheave.png", 540.0, 440.0, 330.0, 120.0 * m, 0.0, 21),
        cab(ctx, t, 330.0, cy, 370.0, 0.0, 22, if t >= alone { "man.png" } else { "" }),
        piece(ctx, t, "weight.png", 770.0, wy, 215.0, 0.0, block, 23),
        title(t, "KHỐI NẶNG Ở ĐẦU KIA", 20),
        if t < up { note_c(t, "rất nặng", 770.0, 1190.0, 80.0, 2.0, c(1.90), ARROW) } else { empty() },
        if t < heavy { arrow(t, 95.0, 1050.0, 95.0, 850.0, up) } else { empty() },
        if t < heavy { arrow(t, 965.0, 800.0, 965.0, 1000.0, c(3.34)) } else { empty() },
        if t < heavy { piece(ctx, t, "seesaw.png", 640.0, 1385.0, 520.0, tilt, saw - 0.3, 24) } else { empty() },
        if t < alone { note(t, "không có người", 330.0, 1390.0, 58.0, -2.0, c(7.00)) } else { empty() },
        if t < pull { note_c(t, "nặng hơn thang", 780.0, 1190.0, 56.0, 2.0, heavy, ARROW) } else { empty() },
        if t < pull { stamp(t, "máy kéo, phanh: hỏng", 540.0, 1410.0, 800.0, 68.0, -2.0, broken) } else { empty() },
        arrow(t, 95.0, 1090.0, 95.0, 780.0, pull),
        stamp(t, "bị kéo ngược lên!", 540.0, 1410.0, 820.0, 86.0, -2.0, c(13.44)),
    ]
});

// ─── 4. The small wheel nobody sees ──────────────────────────────────────
scene!(Wheel, "s04_wheel.wav", D4, CAP4, |t, ctx| {
    let all = c(0.50);
    let save = c(1.76);
    let wheel = c(4.66);
    let own = c(7.18);
    let run = c(8.42);
    let fast = c(10.44);
    // distance the lift has run: slow first, then fast
    let gone = 60.0 * (t - run).max(0.0) + 170.0 * (t - fast).max(0.0);
    let y = 760.0 + gone.min(430.0);
    let shut = t >= all && t < wheel;
    let hangs = |x: f32| if shut { snapped(ctx, x, 0.0, 330.0, 18.0) } else { rope(x, 0.0, x, y - 260.0, 18.0) };
    vec![
        hangs(270.0),
        hangs(320.0),
        hangs(370.0),
        if t >= own { rope(655.0, 470.0, 655.0, 1420.0, 14.0) } else { empty() },
        if t >= own { rope(945.0, 470.0, 945.0, 1420.0, 14.0) } else { empty() },
        if t >= own { fframes::svgr!(<path d="M655,1415 A145,70 0 0 0 945,1415" fill="none" stroke="#55504A" stroke-width="14" />) } else { empty() },
        if t >= own { fframes::svgr!(<rect x="480" y={y - 164.0} width="188" height="28" rx="12" fill={RED} stroke={CREAM} stroke-width="7" />) } else { empty() },
        cab(ctx, t, 320.0, y, 370.0, 0.0, 32, "man.png"),
        governor(ctx, t, 800.0, 470.0, 310.0, gone * 0.42 * 1.6, -1.0, wheel),
        title(t, "BÁNH XE CỨU BẠN", 30),
        if t < save { note_c(t, "đứt hết cáp?", 785.0, 640.0, 78.0, -3.0, all, ARROW) } else { empty() },
        if t < wheel { note(t, "?", 800.0, 720.0, 330.0, 6.0, save) } else { empty() },
        if t < wheel { note(t, "ít ai nhìn thấy", 790.0, 830.0, 66.0, -2.0, c(3.10)) } else { empty() },
        note(t, "bánh xe", 800.0, 710.0, 60.0, -2.0, c(5.62)),
        note(t, "nhỏ", 800.0, 780.0, 60.0, -2.0, c(5.62)),
        if t < fast { note_c(t, "sợi dây", 800.0, 930.0, 60.0, 2.0, own, ARROW) } else { empty() },
        if t < fast { note_c(t, "riêng", 800.0, 1000.0, 60.0, 2.0, own, ARROW) } else { empty() },
        if t < fast { arrow(t, 750.0, 1030.0, 672.0, 1100.0, own + 0.2) } else { empty() },
        if t >= run && t < fast { note(t, "quay theo", 800.0, 1210.0, 50.0, -2.0, c(9.46)) } else { empty() },
        note_c(t, "nhanh hơn,", 800.0, 930.0, 48.0, 2.0, fast, ARROW),
        note_c(t, "quay cũng", 800.0, 1000.0, 48.0, 2.0, c(11.52), ARROW),
        note_c(t, "nhanh hơn", 800.0, 1070.0, 48.0, 2.0, c(11.52), ARROW),
        streaks(t, 320.0, y - 300.0, 330.0, if t >= fast { 0.8 } else { 0.0 }),
    ]
});

// ─── 5. Two weights fly out and jam the wheel ────────────────────────────
scene!(Spin, "s05_spin.wav", D5, CAP5, |t, ctx| {
    let calm = c(2.38);
    let quick = c(4.06);
    let fling = c(5.26);
    let ride = c(6.24);
    let jam = c(12.18);
    let still = c(13.72);
    let out = ease(t, fling, 0.35);
    // turns slowly, speeds up at `quick`, stops dead at `jam`
    let u = t.min(jam);
    let angle = 24.0 * u + 230.0 * (u - quick).max(0.0);
    let slide = 40.0 * (t.min(jam) * 3.0).fract();
    let (gx, gy, gw) = (470.0, 715.0, 560.0);
    let q = (angle + 45.0).to_radians(); // where a weight meets the ring
    let hit = (gw * 0.57 * q.cos(), gw * 0.57 * q.sin());
    vec![
        fframes::svgr!(<g>
            {rope(gx + gw * 0.485, gy, gx + gw * 0.485, 1500.0, 20.0)}
            <line x1={gx + gw * 0.485} y1={gy + 40.0 + slide} x2={gx + gw * 0.485} y2="1500" stroke={RED} stroke-width="8" stroke-dasharray="14 66" />
        </g>),
        if t >= fling { fframes::svgr!(<circle cx={gx} cy={gy} r={gw * 0.60} fill="none" stroke={CREAM} stroke-width="34" opacity={ease(t, fling, 0.3)} />) } else { empty() },
        if t >= fling { fframes::svgr!(<circle cx={gx} cy={gy} r={gw * 0.60} fill="none" stroke="#6E675C" stroke-width="20" opacity={ease(t, fling, 0.3)} />) } else { empty() },
        governor(ctx, t, gx, gy, gw, angle, out, 0.0),
        title(t, "HAI CỤC NẶNG VĂNG RA", 40),
        if t < quick { note(t, "hai cục nặng", 270.0, 1190.0, 66.0, -3.0, c(0.74)) } else { empty() },
        if t < quick { arrow(t, 300.0, 1110.0, 420.0, 850.0, c(0.74) + 0.2) } else { empty() },
        if t < quick { note(t, "bình thường: nằm yên", 370.0, 1320.0, 56.0, -1.0, calm) } else { empty() },
        if t < ride { note_c(t, "quay nhanh quá", 350.0, 1210.0, 72.0, -3.0, quick, HEAT) } else { empty() },
        if t < ride { note_c(t, "văng ra!", 330.0, 1330.0, 108.0, -3.0, fling, ARROW) } else { empty() },
        if t < c(10.56) { piece(ctx, t, "ride.jpg", 380.0, 1290.0, 620.0, -2.0, ride, 41) } else { empty() },
        if t < c(10.56) { arrow(t, 480.0, 1240.0, 660.0, 1190.0, c(9.08)) } else { empty() },
        burst(t, gx + hit.0, gy + hit.1, 62.0, jam),
        burst(t, gx - hit.0, gy - hit.1, 62.0, jam),
        stamp(t, "KẸT CỨNG", 370.0, 1230.0, 620.0, 104.0, -3.0, jam),
        note_c(t, "dây đứng lại", 350.0, 1400.0, 72.0, -1.0, still, ARROW),
        arrow(t, 610.0, 1375.0, 722.0, 1340.0, still + 0.2),
    ]
});

// ─── 6. Steel wedges bite the rails ──────────────────────────────────────
scene!(Wedge, "s06_wedge.wav", D6, CAP6, |t, ctx| {
    let stop = c(1.78);
    let yank = c(3.12);
    let steel = c(5.74);
    let grip = c(6.20);
    let door = c(8.48);
    let again = c(12.66);
    let power = c(15.06);
    let y = 640.0 + 115.0 * ease(t, 0.0, grip) + 10.0 * ease(t, again, 1.0);
    let lift = ease(t, yank, 0.25);
    let bite = ease(t, steel, grip + 0.2 - steel);
    let foot = y + 335.0;
    // wedge beside each rail: climbs and closes the gap
    let shoe = |side: f32| {
        let (inner, gap) = (540.0 + side * 345.0, 34.0 * (1.0 - bite));
        let b = inner - side * gap;
        let (top, bot) = (foot - 120.0 - 30.0 * bite, foot - 10.0 - 30.0 * bite);
        let pts = format!("{b},{top} {b},{bot} {},{bot} {},{top}", b - side * 78.0, b - side * 40.0);
        fframes::svgr!(<polygon points={pts} fill={ARROW} stroke={CREAM} stroke-width="8" filter="url(#sh)" />)
    };
    let arm = foot + 26.0 - 46.0 * lift;
    let bolt = "M905,1190 L835,1330 L890,1330 L850,1450 L975,1290 L915,1290 L955,1190 Z";
    vec![
        rail(175.0, 300.0, 1500.0),
        rail(905.0, 300.0, 1500.0),
        rope(1000.0, 260.0, 1000.0, 1500.0, 16.0),
        streaks(t, 540.0, y - 350.0, 380.0, 1.0 - ease(t, grip, 0.2)),
        cab(ctx, t, 540.0, y, 440.0, 0.0, 52, "man.png"),
        fframes::svgr!(<g>
            <line x1="760" y1={foot + 6.0} x2="1000" y2={arm} stroke={CREAM} stroke-width="34" stroke-linecap="round" filter="url(#sh)" />
            <line x1="760" y1={foot + 6.0} x2="1000" y2={arm} stroke="#2F2A24" stroke-width="20" stroke-linecap="round" />
            <circle cx="1000" cy={arm} r="17" fill={RED} stroke={CREAM} stroke-width="7" />
        </g>),
        fframes::svgr!(<rect x="222" y={foot - 6.0} width="636" height="24" rx="6" fill="#2F2A24" stroke={CREAM} stroke-width="6" />),
        shoe(-1.0),
        shoe(1.0),
        title(t, "KẸP CHẶT VÀO HAI BÊN", 50),
        if t < steel { note_c(t, "thang đang rơi", 540.0, 1290.0, 78.0, -2.0, c(0.42), HEAT) } else { empty() },
        if t < steel { note(t, "dây đứng yên", 480.0, 1400.0, 74.0, 1.0, stop) } else { empty() },
        if t < steel { arrow(t, 760.0, 1380.0, 975.0, 1310.0, stop + 0.2) } else { empty() },
        if t >= yank && t < steel { note_c(t, "giật!", 770.0, 1180.0, 84.0, -6.0, yank, ARROW) } else { empty() },
        if t < door { note_c(t, "miếng thép", 540.0, 1290.0, 78.0, -2.0, steel, ARROW) } else { empty() },
        if t < door { arrow(t, 380.0, 1240.0, 250.0, foot + 28.0, steel + 0.2) } else { empty() },
        if t < door { arrow(t, 700.0, 1240.0, 830.0, foot + 28.0, steel + 0.2) } else { empty() },
        if t < door { stamp(t, "kẹp chặt vào ray", 540.0, 1420.0, 660.0, 70.0, -2.0, grip) } else { empty() },
        if t >= door && t < power { piece(ctx, t, "wedge.png", 540.0, 1295.0, 290.0, -2.0, door, 53) } else { empty() },
        if t >= door && t < again { note(t, "miếng gỗ chèn cửa", 540.0, 1510.0, 50.0, -1.0, c(9.24)) } else { empty() },
        if t >= again && t < power { note_c(t, "càng rơi càng chặt", 540.0, 1512.0, 62.0, -1.0, again, ARROW) } else { empty() },
        if t >= power { fframes::svgr!(<g transform="translate(-600 0)"><path d={bolt} fill="#F2A03D" stroke={CREAM} stroke-width="12" filter="url(#sh)" /></g>) } else { empty() },
        cross(t, 305.0, 1320.0, 105.0, c(15.90)),
        note_c(t, "không cần điện", 645.0, 1310.0, 58.0, -2.0, c(15.90), ARROW),
        note(t, "cúp điện vẫn cứu", 645.0, 1400.0, 50.0, 1.0, c(17.38)),
    ]
});

// ─── 7. Otis has the rope cut ────────────────────────────────────────────
scene!(Otis, "s07_otis.wav", D7, CAP7, |t, ctx| {
    let year = c(3.92);
    let high = c(7.84);
    let crowd = c(9.04);
    let cut = c(10.70);
    let drop = c(12.24);
    let hook = c(14.40);
    let now = c(16.10);
    if t < year {
        vec![
            snapped(ctx, 540.0, 0.0, 640.0, 60.0),
            title(t, "HỒI XƯA, KHÔNG AI DÁM ĐI", 60),
            piece(ctx, t, "crowd.png", 540.0, 1355.0, 580.0, 0.0, c(0.56), 64),
            note_c(t, "dây đứt là chết", 540.0, 1090.0, 110.0, -3.0, c(2.50), ARROW),
        ]
    } else if t < now {
        let y = 900.0 - 150.0 * ease(t, high, 1.0) + 55.0 * ease(t, drop, 0.16);
        let top = y - 285.0; // the hook on the frame
        let snap = ease(t, cut, 0.2);
        vec![
            if t < cut { rope(536.0, 0.0, 536.0, top, 20.0) } else { snapped(ctx, 536.0, 0.0, 330.0 - 60.0 * snap, 20.0) },
            piece(ctx, t, "otis.png", 540.0, y, 520.0, 0.0, year, 61),
            piece(ctx, t, "crowd.png", 540.0, 1355.0, 580.0, 0.0, crowd, 62),
            title(9.0, "CẮT DÂY TRƯỚC ĐÁM ĐÔNG", 60),
            note(9.0, "(ảnh minh họa)", 890.0, 350.0, 36.0, 0.0, 0.0),
            note_c(t, "1854", 155.0, 500.0, 86.0, -6.0, year, ARROW),
            note(t, "New York", 155.0, 580.0, 46.0, -6.0, c(5.68)),
            note(t, "ông Otis", 930.0, 720.0, 56.0, 4.0, c(6.52)),
            if t < cut { arrow(t, 850.0, 740.0, 640.0, 800.0, c(6.52) + 0.2) } else { empty() },
            if t < drop { cross(t, 536.0, 410.0, 60.0, cut) } else { empty() },
            note_c(t, "cắt!", 430.0, 400.0, 84.0, -6.0, cut, ARROW),
            note_c(t, "đứng lại!", 150.0, 960.0, 46.0, -5.0, c(13.18), ARROW),
            note(t, "lò xo móc", 930.0, 960.0, 46.0, 3.0, hook),
            note(t, "vào hai bên", 930.0, 1020.0, 42.0, 3.0, hook + 0.2),
            arrow(t, 830.0, 880.0, 755.0, 830.0, hook + 0.3),
            arrow(t, 250.0, 860.0, 325.0, 810.0, hook + 0.3),
        ]
    } else {
        vec![
            title(9.0, "TÊN ÔNG VẪN CÒN ĐÓ", 60),
            cab(ctx, t, 540.0, 870.0, 580.0, now, 63, "man.png"),
            stamp(t, "OTIS", 540.0, 440.0, 330.0, 130.0, -3.0, c(16.54)),
            note(t, "trên rất nhiều thang máy", 540.0, 1420.0, 80.0, -1.0, c(17.62)),
        ]
    }
});

// ─── 8. 1945: the one time it happened ───────────────────────────────────
scene!(Crash, "s08_crash.wav", D8, CAP8, |t, ctx| {
    let yes = c(2.08);
    let year = c(2.88);
    let fog = c(5.84);
    let hit = c(6.64);
    let cables = c(9.84);
    let small = c(11.32);
    let loose = c(14.48);
    let fall = c(16.52);
    let betty = c(18.24);
    let label = || note(9.0, "(ảnh minh họa)", 890.0, 350.0, 36.0, 0.0, 0.0);
    if t < year {
        vec![
            snapped(ctx, 420.0, 0.0, 560.0, 34.0),
            snapped(ctx, 540.0, 0.0, 640.0, 34.0),
            snapped(ctx, 660.0, 0.0, 590.0, 34.0),
            title(t, "ĐÃ BAO GIỜ XẢY RA CHƯA?", 70),
            stamp(t, "CÓ", 540.0, 1180.0, 420.0, 230.0, -4.0, yes),
        ]
    } else if t < cables {
        let fly = ease(t, year + 0.3, hit + 0.15 - year - 0.3);
        let clouds: Vec<Svgr> = (0..9)
            .map(|i| {
                let x = 1080.0 * hash(i, 3) + 26.0 * (t * 0.7 + i as f32).sin();
                fframes::svgr!(<ellipse cx={x} cy={480.0 + 560.0 * hash(i, 9)} rx={190.0 + 120.0 * hash(i, 4)} ry="62" fill="#F2EEE6" opacity="0.62" />)
            })
            .collect();
        vec![
            piece(ctx, t, "tower.png", 760.0, 905.0, 430.0, 0.0, year, 71),
            piece(ctx, 9.0 + t, "bomber.png", -260.0 + 780.0 * fly, 700.0, 520.0, 3.0 * (t * 2.0).sin(), 0.0, 72),
            fade(ease(t, fog - 0.4, 0.6), fframes::svgr!(<g>{clouds}</g>)),
            burst(t, 735.0, 700.0, 150.0, hit + 0.15),
            title(9.0, "NĂM 1945, NEW YORK", 70),
            note(9.0, "(ảnh minh họa)", 190.0, 350.0, 36.0, 0.0, 0.0),
            note(t, "lạc trong sương mù", 330.0, 940.0, 62.0, -2.0, c(5.40)),
            note(t, "tòa nhà cao nhất", 330.0, 1180.0, 64.0, -2.0, c(6.90)),
            note(t, "thế giới lúc đó", 330.0, 1260.0, 64.0, -2.0, c(7.60)),
        ]
    } else if t < fall {
        vec![
            snapped(ctx, 270.0, 0.0, 420.0, 20.0),
            snapped(ctx, 320.0, 0.0, 480.0, 20.0),
            snapped(ctx, 370.0, 0.0, 440.0, 20.0),
            cab(ctx, t, 320.0, 960.0, 380.0, cables, 73, "betty.png"),
            if t < small { rope(655.0, 500.0, 655.0, 1420.0, 14.0) } else { snapped(ctx, 655.0, 500.0, 740.0, 14.0) },
            rope(945.0, 500.0, 945.0, 1420.0, 14.0),
            governor(ctx, t, 800.0, 500.0, 310.0, 20.0, -1.0, cables),
            title(9.0, "NĂM 1945, NEW YORK", 70),
            note(9.0, "(ảnh minh họa)", 320.0, 1300.0, 36.0, 0.0, 0.0),
            note_c(t, "đứt cáp", 510.0, 610.0, 62.0, -5.0, c(10.26), ARROW),
            note_c(t, "đứt cả", 800.0, 890.0, 60.0, 2.0, small, ARROW),
            note_c(t, "dây này", 800.0, 965.0, 60.0, 2.0, small, ARROW),
            stamp(t, "phanh không kẹp được", 540.0, 1430.0, 840.0, 70.0, -2.0, loose),
        ]
    } else {
        let d = (t - fall).max(0.0);
        let floors: Vec<Svgr> = (0..9)
            .map(|i| {
                let speed = if t < betty { 1500.0 } else { 1500.0 * (1.0 - ease(t, betty, 0.5)) };
                let y = 1500.0 - (d.min(betty - fall) * 1500.0 + (t - betty).max(0.0) * speed * 0.3 + 170.0 * i as f32).rem_euclid(1530.0);
                fframes::svgr!(<g>
                    <line x1="60" y1={y} x2="230" y2={y} stroke={INK} stroke-width="10" opacity="0.5" />
                    <line x1="850" y1={y} x2="1020" y2={y} stroke={INK} stroke-width="10" opacity="0.5" />
                </g>)
            })
            .collect();
        vec![
            fframes::svgr!(<g>{floors}</g>),
            streaks(t, 540.0, 560.0, 400.0, if t < betty { 1.0 } else { 0.0 }),
            cab(ctx, 9.0 + t, 540.0, 920.0, 500.0, 0.0, 74, "betty.png"),
            title(9.0, "RƠI 75 TẦNG", 70),
            label(),
            if t < betty { stamp(t, "75 tầng", 540.0, 1430.0, 540.0, 120.0, -3.0, c(16.86)) } else { empty() },
            note_c(t, "cô Betty", 540.0, 1410.0, 110.0, -2.0, c(19.00), ARROW),
            note(t, "nhân viên bấm thang máy", 540.0, 1500.0, 52.0, -1.0, c(19.66)),
        ]
    }
});

// ─── 9. She lived ────────────────────────────────────────────────────────
scene!(Betty, "s09_betty.wav", D9, CAP9, |t, ctx| {
    let rush = c(1.74);
    let air = c(3.00);
    let squeeze = c(5.02);
    let coil = c(6.86);
    let hurt = c(9.98);
    let saved = c(11.58);
    let none = c(12.78);
    let label = || note(9.0, "(ảnh minh họa)", 890.0, 350.0, 36.0, 0.0, 0.0);
    if t < rush {
        vec![
            title(t, "VẬY MÀ CÔ VẪN SỐNG", 80),
            label(),
            piece(ctx, t, "betty.png", 540.0, 870.0, 330.0, 0.0, 0.0, 81),
            stamp(t, "vẫn sống!", 540.0, 1420.0, 560.0, 126.0, -3.0, c(0.76)),
        ]
    } else if t < hurt {
        let y = 605.0 + 165.0 * ease(t, rush, squeeze + 0.3 - rush);
        let under = y + 300.0;
        let rows: Vec<Svgr> = (0..5)
            .map(|i| {
                let ry = under + (1440.0 - under) * (i as f32 + 0.6) / 5.0;
                let d = format!("M330,{ry} q52,-30 105,0 t105,0 t105,0 t105,0");
                fframes::svgr!(<path d={d} fill="none" stroke={BLUE} stroke-width="14" stroke-linecap="round" opacity="0.8" />)
            })
            .collect();
        vec![
            rail(285.0, 300.0, 1500.0),
            rail(795.0, 300.0, 1500.0),
            fframes::svgr!(<rect x="260" y="1480" width="560" height="34" fill={INK} opacity="0.8" />),
            streaks(t, 540.0, y - 310.0, 330.0, 1.0 - ease(t, squeeze, 0.4)),
            fade(ease(t, air, 0.3), fframes::svgr!(<g>{rows}</g>)),
            piece(ctx, t, "pile.png", 540.0, 1385.0, 450.0, 0.0, coil, 82),
            cab(ctx, 9.0 + t, 540.0, y, 390.0, 0.0, 83, "betty.png"),
            title(9.0, "ĐỆM HƠI DƯỚI ĐÁY", 80),
            if t < coil { note_c(t, "không khí", 945.0, 1130.0, 46.0, 4.0, air, BLUE) } else { empty() },
            note_c(t, "đệm hơi", 140.0, 1180.0, 52.0, -6.0, c(5.92), BLUE),
            note(t, "dây cáp", 945.0, 1300.0, 50.0, 4.0, coil + 0.2),
            note(t, "đỡ thêm", 945.0, 1365.0, 50.0, 4.0, c(9.06)),
        ]
    } else {
        vec![
            title(9.0, "GÃY LƯNG, GÃY CỔ", 80),
            label(),
            piece(ctx, t, "betty.png", 290.0, 850.0, 300.0, 0.0, hurt, 84),
            note_c(t, "gãy lưng", 750.0, 560.0, 96.0, -2.0, c(10.20), ARROW),
            note_c(t, "gãy cổ", 750.0, 680.0, 96.0, 2.0, c(10.76), ARROW),
            note(t, "được cứu kịp", 750.0, 860.0, 86.0, -2.0, saved),
            if t >= none { rule(500.0, 930.0, 1000.0, 930.0) } else { empty() },
            note(t, "từ độ cao đó,", 750.0, 1050.0, 74.0, -1.0, none),
            note_c(t, "chưa có ai khác", 750.0, 1160.0, 66.0, -1.0, c(13.42), ARROW),
            stamp(t, "còn sống", 750.0, 1310.0, 460.0, 110.0, -3.0, c(15.36)),
        ]
    }
});

// ─── 10. Fear the door, not the cable ────────────────────────────────────
scene!(Door, "s10_door.wav", D10, CAP10, |t, ctx| {
    let door = c(3.06);
    let blind = c(6.26);
    let step = c(7.06);
    let stuck = c(8.70);
    let pry = c(10.80);
    let look = c(11.66);
    let shake = c(1.08);
    let jolt = if t >= shake && t < shake + 0.5 { 16.0 * ((t - shake) * 26.0).sin() * (1.0 - (t - shake) / 0.5) } else { 0.0 };
    if t < door {
        vec![
            rope(540.0, 0.0, 540.0, 560.0, 26.0),
            cab(ctx, t, 540.0, 890.0 + jolt, 480.0, 0.0, 91, "man.png"),
            title(t, "ĐỪNG SỢ THANG RƠI", 90),
            note_c(t, "khựng!", 920.0, 700.0, 80.0, 8.0, shake, ARROW),
            stamp(t, "đừng sợ nó rơi", 540.0, 1410.0, 700.0, 100.0, -2.0, c(1.86)),
        ]
    } else if t < stuck {
        let x = 890.0 - 260.0 * ease(t, blind - 0.3, step + 0.5 - blind);
        vec![
            piece(ctx, t, "doorway.png", 340.0, 860.0, 560.0, 0.0, door, 92),
            piece(ctx, t, "walker.png", x, 960.0, 330.0, 0.0, c(4.58), 93),
            title(9.0, "ĐÁNG SỢ HƠN: CÁNH CỬA", 90),
            note(t, "không nhìn", 840.0, 560.0, 66.0, 3.0, blind),
            stamp(t, "không có thang!", 540.0, 1430.0, 800.0, 94.0, -3.0, c(7.56)),
            arrow(t, 400.0, 1330.0, 345.0, 1100.0, c(7.56)),
        ]
    } else if t < look {
        vec![
            title(9.0, "THANG KẸT THÌ LÀM GÌ?", 90),
            piece(ctx, t, "alarm.png", 540.0, 750.0, 720.0, 0.0, stuck, 94),
            stamp(t, "bấm chuông, rồi đợi", 540.0, 1210.0, 880.0, 82.0, -2.0, c(10.00)),
            note_c(t, "đừng cạy cửa!", 540.0, 1400.0, 108.0, -2.0, pry, ARROW),
        ]
    } else {
        vec![
            title(9.0, "NHÌN XUỐNG MỘT CÁI", 90),
            piece(ctx, t, "doorway.png", 390.0, 860.0, 600.0, 0.0, look, 95),
            piece(ctx, 9.0 + t, "walker.png", 860.0, 970.0, 330.0, 0.0, 0.0, 93),
            arrow(t, 720.0, 850.0, 420.0, 1210.0, c(12.98)),
            stamp(t, "nhìn xuống!", 540.0, 1430.0, 740.0, 116.0, -3.0, c(12.98)),
        ]
    }
});

// ─── The video ───────────────────────────────────────────────────────────
pub struct FframesVidVideo<'a> {
    pub media: &'a FframesVidMedia,
    s1: Hook,
    s2: Cables,
    s3: Weight,
    s4: Wheel,
    s5: Spin,
    s6: Wedge,
    s7: Otis,
    s8: Crash,
    s9: Betty,
    s10: Door,
}

impl<'a> FframesVidVideo<'a> {
    pub fn new(media: &'a FframesVidMedia, _title: &str) -> Self {
        Self { media, s1: Hook, s2: Cables, s3: Weight, s4: Wheel, s5: Spin, s6: Wedge, s7: Otis, s8: Crash, s9: Betty, s10: Door }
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
