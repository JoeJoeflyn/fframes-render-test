"""Build the full Wilson episode (1920x1080) straight to MP4 with ffmpeg.

Each chapter = Vietnamese narration over real footage (original sound ducked underneath).
Each bite = original sound at full level with a Vietnamese subtitle. No music.
Run from repo root: python3 content/wilson-full/build.py
"""
import json, os, re, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
A30 = ROOT / 'public/assets/wilson-30'
SRC = ROOT / 'public/assets/wilson-full/src'
VO = ROOT / 'public/audio/wilson-full/vo'
WORK = Path(os.environ.get('WF_WORK', '/tmp/claude-1000/s/915548707718/scratchpad/wf-build'))
FONTS = Path(os.environ.get('WF_FONTS', '/tmp/claude-1000/s/915548707718/scratchpad/ff-gh/media'))
OUT = ROOT / 'out/true-crime/wilson-full.mp4'
W, H, FPS = 1920, 1080, 30

NEWS = {'XGEJGhBfUzQ': 'FOX 7 Austin', 'CQFB830rMa8': 'FOX 7 Austin', 'IivDnDcuqgI': 'FOX 7 Austin',
        'EsFGCfYCRcY': 'FOX 7 Austin', '-3Y-j8hc1ts': 'KXAN', 'RHleoVteuLc': 'KVUE',
        'gplcGOPE0l0': 'NewsNation', 'RGnp4YCGrms': 'KVUE', '3R0J-MwIFEU': 'Austin American-Statesman',
        'GgyUCVUkhmg': 'KXAN'}

def clip(src, t, d=None):
    return ('clip', src, t, d)

def still(name, d=None):
    return ('still', name, 0, d)

# (chapter number, title, visuals). Visual durations fill the narration; None = share the rest equally.
CHAPTERS = [
    (1, 'Tám giờ ba mươi sáu phút', [still('mo.jpg', 4), clip('CQFB830rMa8', 47.7, 4), clip('CQFB830rMa8', 44.0, 3.5),
                                      clip('XGEJGhBfUzQ', 104.0), clip('CQFB830rMa8', 40.4, 4)]),
    (2, 'Moriah Wilson là ai', [still('AF68AE02-9AFE-4098-B0F9-1195352C48A6.jpeg'), still('BB605224-E456-4521-A1CF-E0DCE2A597FA.jpeg'),
                                clip('CQFB830rMa8', 40.4, 4), still('racing.jpg'), still('Credit_@Its_Jimmy-768.jpg')]),
    (3, 'Buổi chiều cuối cùng', [still('mo.jpg'), clip(A30 / 'bar.mp4', 0, 6), clip('CQFB830rMa8', 80.7, 4), still('kaitlin.jpg')]),
    (4, 'Mối quan hệ tay ba', [still('kaitlin.jpg'), clip('CQFB830rMa8', 21.0, 4), still('AF68AE02-9AFE-4098-B0F9-1195352C48A6.jpeg'),
                              still('p6.jpg'), still('armstrong.jpg')]),
    (5, 'Đêm phát hiện', [clip('CQFB830rMa8', 44.0, 5), clip('XGEJGhBfUzQ', 104.0), still('p1.jpg')]),
    (6, 'Chiếc xe trên camera', [clip('CQFB830rMa8', 47.7, 5), clip(A30 / 'apd.mp4', 0, 6), clip(A30 / 'jeep.mp4', 0, 6), clip('XGEJGhBfUzQ', 151.3)]),
    (7, 'Khẩu súng', [still('p6.jpg'), still('armstrong.jpg')]),
    (8, 'Cuộc thẩm vấn im lặng', [clip('XGEJGhBfUzQ', 41.7), clip('XGEJGhBfUzQ', 88.0), clip('XGEJGhBfUzQ', 120.0)]),
    (9, 'Bốn mươi ba ngày bỏ trốn', [clip('IivDnDcuqgI', 58.5, 5), clip('CQFB830rMa8', 33.0, 3.5), clip('IivDnDcuqgI', 89.2, 4),
                                    clip('IivDnDcuqgI', 107.7), clip('IivDnDcuqgI', 37.0)]),
    (10, 'Lần trốn thứ hai', [clip('IivDnDcuqgI', 113.8, 4), clip('RHleoVteuLc', 5.9), clip('-3Y-j8hc1ts', 71.4, 4)]),
    (11, 'Phiên tòa', [clip('gplcGOPE0l0', 14.7, 5), clip('gplcGOPE0l0', 39.3), clip('XGEJGhBfUzQ', 151.3, 4), clip('CQFB830rMa8', 40.4, 4)]),
    (12, 'Phán quyết', [clip('gplcGOPE0l0', 93.4), clip('gplcGOPE0l0', 54.0), still('verdict.png'), clip('3R0J-MwIFEU', 790.0)]),
    (13, 'Kết', [still('mo.jpg'), clip('CQFB830rMa8', 47.7, 4)]),
]

# Original-sound bites after a chapter: (after chapter, src, in, out, Vietnamese subtitle).
BITES = [
    (5, '3R0J-MwIFEU', 98.1, 123.7, [
        (0, 5.2, 'Caitlin Cash, tại phiên tòa: "Trong một đoạn video của cảnh sát, tôi nói đại loại:'),
        (5.2, 9.0, '"tôi không thể bỏ cô ấy, tôi là người duy nhất cô ấy có ở đây."'),
        (9.0, 16.6, '"Tôi không hiểu vì sao họ không đưa cô ấy xuống xe cấp cứu."'),
        (16.6, 25.6, '"Tôi hỏi một anh cảnh sát. Anh ấy nói cô ấy đã không qua khỏi."')]),
    (8, 'XGEJGhBfUzQ', 129.7, 137.4, [
        (0, 5.1, 'Thám tử: "Xe của cô được thấy ngay cạnh nhà cô ấy."'),
        (5.1, 7.7, 'Armstrong: "Tôi muốn về, nếu tôi được tự do ra về."')]),
    (9, 'EsFGCfYCRcY', 173.3, 179.9, [(0, 6.6, 'Cục Cảnh sát Tư pháp Mỹ: "Mũi cô ta có quấn băng. Cô ta nói là bị ván lướt sóng va vào."')]),
    (11, 'gplcGOPE0l0', 58.0, 68.6, [
        (0, 5.0, 'Thẩm phán đọc phán quyết: "Chúng tôi, bồi thẩm đoàn, tuyên bị cáo Kaitlin Armstrong'),
        (5.0, 10.6, '"có tội giết người, như cáo trạng đã nêu."')]),
    (12, '3R0J-MwIFEU', 825.3, 845.2, [
        (0, 9.1, 'Mẹ của Wilson: "Cô đã hủy hoại đời cô, đời gia đình cô, đời chúng tôi, và làm tan nát trái tim của rất nhiều người."'),
        (9.1, 16.4, '"Khi cô bắn vào tim Moriah, cô đã bắn vào tim tôi."'),
        (16.4, 19.9, '"Vào tim Eric và Matt."')]),
]


def run(cmd):
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode:
        sys.exit(f'FAILED: {" ".join(map(str, cmd))[:400]}\n{r.stderr[-2000:]}')


def dur(path):
    return float(subprocess.check_output(['ffprobe', '-v', 'error', '-show_entries', 'format=duration',
                                          '-of', 'csv=p=0', str(path)], text=True))


def src_path(s):
    return s if isinstance(s, Path) else SRC / f'{s}.mp4'


def ts(t):
    h, m = int(t // 3600), int(t % 3600 // 60)
    return f'{h}:{m:02d}:{t % 60:05.2f}'


def ass(path, events):
    head = f"""[Script Info]
ScriptType: v4.00+
PlayResX: {W}
PlayResY: {H}

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Sub,Be Vietnam Pro,58,&H00FFFFFF,&H00FFFFFF,&H00000000,&H99000000,1,0,0,0,100,100,0,0,3,14,0,2,160,160,60,1
Style: Chap,Be Vietnam Pro,52,&H00FFFFFF,&H00FFFFFF,&H00000000,&H00000000,1,0,0,0,100,100,1,0,1,3,0,7,70,70,60,1
Style: Num,Be Vietnam Pro,44,&H002B40D4,&H00FFFFFF,&H00000000,&H00000000,1,0,0,0,100,100,2,0,1,3,0,7,70,70,24,1
Style: Credit,Be Vietnam Pro,30,&H00DDDDDD,&H00FFFFFF,&H00000000,&H00000000,0,0,0,0,100,100,0,0,1,2,0,9,50,50,40,1

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
"""
    lines = [f'Dialogue: 0,{ts(a)},{ts(b)},{st},,0,0,0,,{tx}' for a, b, st, tx in events]
    Path(path).write_text(head + '\n'.join(lines) + '\n')


def sentences(text):
    parts = re.split(r'(?<=[.?!:])\s+', text.strip())
    out = []
    for p in parts:  # keep each line short enough for two rows
        while len(p) > 110:
            cut = p.rfind(', ', 0, 100)
            if cut < 40:
                break
            out.append(p[:cut + 1]); p = p[cut + 2:]
        out.append(p)
    return [p for p in out if p]


def chapter_texts():
    s = (ROOT / 'content/wilson-full/script.md').read_text().split('## TTS spellings')[0]
    parts = re.split(r'^## (\d+)\. .*$', s, flags=re.M)
    return {int(parts[i]): ' '.join(l.strip() for l in parts[i + 1].splitlines()
                                    if l.strip() and not l.startswith('[')) for i in range(1, len(parts), 2)}


def to_display(t):  # spoken numbers back to digits is out of scope; captions show the narration text
    return t


def vfilter(kind, src, t, d):
    if kind == 'still':
        n = int(d * FPS)
        return (['-loop', '1', '-t', f'{d}', '-i', str(A30 / src)],
                f'scale={W*2}:{H*2}:force_original_aspect_ratio=increase,crop={W*2}:{H*2},'
                f"zoompan=z='1+0.06*on/{n}':x='iw/2-(iw/zoom/2)':y='ih/2-(ih/zoom/2)':d={n}:s={W}x{H}:fps={FPS},setsar=1")
    p = src_path(src)
    crop = 'crop=iw*0.84:ih*0.84:iw*0.08:0,' if not isinstance(src, Path) else ''
    return (['-ss', f'{t}', '-t', f'{d}', '-i', str(p)],
            f'{crop}scale={W}:{H}:force_original_aspect_ratio=increase,crop={W}:{H},fps={FPS},setsar=1')


def has_audio(p):
    return bool(subprocess.check_output(['ffprobe', '-v', 'error', '-select_streams', 'a', '-show_entries',
                                         'stream=index', '-of', 'csv=p=0', str(p)], text=True).strip())


def segment(name, visuals, total, narration=None, subs=(), duck=0.14, credit_by_vis=True):
    """Render visuals (filling `total` seconds) + audio to WORK/name.mp4."""
    total = round(total * FPS) / FPS  # whole frames, so audio and video lengths match exactly
    fixed = sum(v[3] for v in visuals if v[3])
    free = [v for v in visuals if not v[3]]
    share = (total - fixed) / len(free) if free else 0
    vis = [(k, s, t, d or share) for k, s, t, d in visuals]
    if free and share < 1.5:
        sys.exit(f'{name}: too many shots for {total:.1f}s')
    inputs, chains, alabels, events = [], [], [], list(subs)
    at = 0.0
    for i, (k, s, t, d) in enumerate(vis):
        args, f = vfilter(k, s, t, d)
        inputs += args
        chains.append(f'[{i}:v]{f},trim=duration={d:.3f},setpts=PTS-STARTPTS[v{i}]')
        if k == 'clip' and has_audio(src_path(s)):
            chains.append(f'[{i}:a]atrim=duration={d:.3f},asetpts=PTS-STARTPTS,aformat=sample_rates=48000:channel_layouts=stereo,'
                          f'volume={duck},adelay={int(at*1000)}|{int(at*1000)}[a{i}]')
            alabels.append(f'[a{i}]')
        if k == 'clip' and credit_by_vis and not isinstance(s, Path):
            events.append((at, at + d, 'Credit', f'Nguồn: {NEWS[s]}'))
        at += d
    n = len(vis)
    chains.append(''.join(f'[v{i}]' for i in range(n)) + f'concat=n={n}:v=1:a=0[vc]')
    if narration:
        inputs += ['-i', str(narration)]
        chains.append(f'[{n}:a]aformat=sample_rates=48000:channel_layouts=stereo,adelay=300|300,volume=1.0[nar]')
        alabels.append('[nar]')
    chains.append(f'anullsrc=r=48000:cl=stereo,atrim=duration={total:.3f}[sil]')
    alabels.append('[sil]')
    chains.append(''.join(alabels) + f'amix=inputs={len(alabels)}:normalize=0:duration=longest,aresample=48000:async=1:first_pts=0,apad,atrim=end_sample={int(round(total*48000))},asetpts=N/SR/TB[ac]')
    sub = WORK / f'{name}.ass'
    ass(sub, events)
    chains.append(f"[vc]subtitles={sub}:fontsdir={FONTS}[vo]")
    out = WORK / f'{name}.mp4'
    run(['ffmpeg', '-y', '-v', 'error', *inputs, '-filter_complex', ';'.join(chains), '-map', '[vo]', '-map', '[ac]',
         '-t', f'{total:.3f}', '-r', str(FPS), '-video_track_timescale', '15360', '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '20', '-pix_fmt', 'yuv420p',
         '-c:a', 'aac', '-b:a', '192k', '-ar', '48000', str(out)])
    return out


def main():
    WORK.mkdir(parents=True, exist_ok=True)
    texts = chapter_texts()
    parts = []
    for num, title, visuals in CHAPTERS:
        wav = VO / f'vo_{num:02d}.wav'
        nd = dur(wav)
        total = nd + 0.3 + 0.9
        lines = sentences(texts[num])
        chars = sum(len(l) for l in lines)
        t, ev = 0.3, []
        for l in lines:
            d = nd * len(l) / chars
            ev.append((t, t + d, 'Sub', l)); t += d
        ev.append((0, 3.2, 'Num', f'{num:02d}'))
        ev.append((0, 3.2, 'Chap', f'\\N{title.upper()}'))
        parts.append(segment(f'ch{num:02d}', visuals, total, narration=wav, subs=ev))
        for after, src, a, b, vi in BITES:
            if after == num:
                ev = [(x, y, 'Sub', t) for x, y, t in vi]
                parts.append(segment(f'bite{num:02d}', [clip(src, a, b - a)], b - a, subs=ev, duck=1.0))
        print('done', num, flush=True)
    lst = WORK / 'list.txt'
    lst.write_text(''.join(f"file '{p}'\n" for p in parts))
    OUT.parent.mkdir(parents=True, exist_ok=True)
    run(['ffmpeg', '-y', '-v', 'error', '-f', 'concat', '-safe', '0', '-i', str(lst),
         '-af', 'aresample=48000:async=1:first_pts=0', '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '20', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-b:a', '192k',
         '-movflags', '+faststart', str(OUT)])
    print(OUT, round(dur(OUT), 1))


if __name__ == '__main__':
    main()
