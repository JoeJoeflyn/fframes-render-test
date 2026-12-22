"""Wilson episode, 1920x1080, cut by sentence.

  python3 content/wilson-full/build.py pack    laptop: check the edit, trim only the used ranges into PACK
  python3 content/wilson-full/build.py sheet   laptop: one middle frame per shot, for review
  python3 build.py render                      GitHub: PACK -> MP4 (needs only this file and PACK)

A visual starts with its sentence and stays until the next visual. Every source range is used once.
"""
import json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1] if len(HERE.parents) > 1 else HERE
HD, PNG = ROOT / 'public/assets/wilson-full/hd', ROOT / 'public/assets/wilson-full/png'
VO = ROOT / 'public/audio/wilson-full/v5'
LINES = HERE / 'lines.json'
PACK = Path(os.environ.get('WF_PACK', '/tmp/wilson-pack'))
FONTS = Path(os.environ.get('WF_FONTS', ROOT / 'apps/tech-short/fframes/fframes-doi-thu-remotion/media'))
OUT = Path(os.environ.get('WF_OUT', PACK / 'out.mp4'))
FPS, SR, PIC_H = 30, 48000, 900
TEMPO, GAP, PARA, PART = 0.94, 0.12, 0.38, 0.9   # speech speed, pauses in seconds

RAW = 'Tòa án hạt Travis'
CREDIT = {'crime_porch': RAW, 'call_911': RAW, 'bodycam_cash': RAW, 'bodycam_scene': RAW, 'bar_raw': RAW, 'colin_raw': RAW,
          'jeep_raw': RAW, 'interview_raw': RAW, 'fox_evidence': 'FOX 7 Austin', 'fox_ammo': 'FOX 7 Austin', 'fox_surgery': 'FOX 7 Austin',
          'XGEJGhBfUzQ': 'FOX 7 Austin', 'CQFB830rMa8': 'FOX 7 Austin', 'IivDnDcuqgI': 'FOX 7 Austin', '_3Y-j8hc1ts': 'KXAN',
          'RHleoVteuLc': 'KVUE', 'gplcGOPE0l0': 'NewsNation', '_esRu5-f9iU': 'CBS Austin', 'iL-Klzzd2Eo': 'CBS, 48 Hours',
          'WS2q8DGAtdE': 'NBC News', 'HaCCyx1jxj0': 'FloBikes', 'dgCZTXbDsVY': 'Pure Gravel'}
# Fraction of the source height kept, counted from the top, so station banners fall outside the picture.
KEEP = {'iL-Klzzd2Eo': .66, 'WS2q8DGAtdE': .78, 'RHleoVteuLc': .75, '_3Y-j8hc1ts': .70, 'IivDnDcuqgI': .78, 'HaCCyx1jxj0': .78, 'dgCZTXbDsVY': .70, 'fox_evidence': .81,
        'fox_ammo': .80, 'fox_surgery': .80}
MID = {'crime_porch', 'bodycam_cash', 'bodycam_scene', 'bar_raw', 'colin_raw', 'interview_raw'}  # no banner: crop off the camera's time stamp at the top

BED = {'bodycam_cash', 'bodycam_scene', 'bar_raw', 'colin_raw', 'jeep_raw', 'interview_raw'}  # own sound stays, low, under the narrator

C = lambda src, t, at=0.0: ('clip', src, t, at)     # at = fraction of the sentence where the shot starts
P = lambda card, at=0.0: ('card', card, 0, at)

SHOTS = {
    '01_01': [P('moriah')], '01_02': [C('jeep_raw', 18.5)], '01_03': [C('colin_raw', 0.5)], '01_04': [P('board1')],
    '01_05': [C('colin_raw', 5.2)], '01_06': [C('colin_raw', 72)], '01_07': [C('jeep_raw', 11)],
    '02_01': [P('date')], '02_02': [C('HaCCyx1jxj0', 25)], '02_03': [C('HaCCyx1jxj0', 34.2)], '02_04': [C('_esRu5-f9iU', 30)],
    '02_05': [C('bodycam_scene', 187.5)], '02_06': [C('bodycam_cash', 60)], '02_07': [C('_esRu5-f9iU', 26)],
    '02_08': [C('fox_evidence', 82.1), C('_esRu5-f9iU', 54.3, .72)], '02_09': [P('racing')], '02_10': [C('bodycam_scene', 263)],
    '02_11': [C('bodycam_scene', 54)], '02_12': [C('bodycam_scene', 290), C('fox_evidence', 146.6, .5)],
    '02_13': [C('bodycam_scene', 272)], '02_14': [C('_esRu5-f9iU', 40)],
    '03_01': [C('bodycam_cash', 8 + 16)], '03_02': [P('door')], '03_03': [C('jeep_raw', 0.2)], '03_04': [P('tl3')], '03_05': [C('jeep_raw', 26)],
    '04_01': [C('bar_raw', 8)], '04_02': [C('bar_raw', 20)], '04_03': [P('compare')], '04_04': [C('bar_raw', 34)],
    '04_05': [P('miles')], '04_06': [P('far')], '04_07': [C('colin_raw', 111)], '04_08': [P('text')], '04_09': [C('colin_raw', 28)], '04_10': [C('colin_raw', 84)],
    '05_01': [P('arm')], '05_02': [P('board2')], '05_03': [P('board3')], '05_04': [C('interview_raw', 800)], '05_05': [C('colin_raw', 120)],
    '05_06': [P('block1'), P('block2', .5)], '05_07': [C('IivDnDcuqgI', 43)], '05_08': [P('warrant1')], '05_09': [C('interview_raw', 676)],
    '06_01': [C('interview_raw', 1702)], '06_02': [C('interview_raw', 1816)], '06_03': [C('interview_raw', 1892)], '06_04': [P('warrant2')],
    '06_05': [C('interview_raw', 1950.4)], '06_06': [C('interview_raw', 2200)], '06_07': [C('interview_raw', 2385)],
    '07_01': [P('caller1')], '07_02': [P('caller2')], '07_03': [C('fox_ammo', 8.6)], '07_04': [P('nibin1')], '07_05': [P('nibin2')],
    '07_06': [C('IivDnDcuqgI', 103)], '07_07': [C('fox_ammo', 0.6)],
    '08_01': [P('sold')], '08_02': [P('airport'), C('_3Y-j8hc1ts', 71.2, .5)], '08_03': [P('route2'), P('route3', .4)], '08_04': [P('passport')], '08_05': [P('preop')],
    '09_01': [C('iL-Klzzd2Eo', 41), C('iL-Klzzd2Eo', 50.9, .52)], '09_02': [C('iL-Klzzd2Eo', 70)], '09_03': [C('iL-Klzzd2Eo', 54.3)],
    '09_04': [P('yoga1')], '09_05': [P('yoga2')], '09_06': [C('iL-Klzzd2Eo', 95)], '09_07': [P('reply')], '09_08': [C('iL-Klzzd2Eo', 102.6)],
    '09_09': [C('iL-Klzzd2Eo', 128.4)], '09_10': [P('nose')], '09_11': [P('faces')], '09_12': [P('eyes')], '09_13': [P('arrest')],
    '10_01': [C('_3Y-j8hc1ts', 81.3)], '10_02': [C('_3Y-j8hc1ts', 85.4)], '10_03': [C('RHleoVteuLc', 6.2)], '10_05': [C('_esRu5-f9iU', 69.2)],
    '11_01': [C('WS2q8DGAtdE', 70.3)], '11_02': [C('_esRu5-f9iU', 88.1)], '11_03': [C('WS2q8DGAtdE', 78)], '11_04': [P('gps0')],
    '11_05': [P('gps2')], '11_06': [P('gps3')], '11_07': [P('adn')], '11_08': [P('strava')],
    '12_01': [C('_esRu5-f9iU', 85)], '12_02': [P('years')], '12_03': [C('dgCZTXbDsVY', 0.5)], '12_04': [P('ask')],
}
# Original sound: (sentence it follows, source, in, out, picture or None for its own, subtitles).
BITES = [
    (None, 'crime_porch', 0.6, 11.5, None, [(0.1, 2.4, '(Tiếng hét)'), (4.0, 5.9, '(Tiếng súng)'), (10.1, 10.9, '(Tiếng súng)')]),
    (None, 'call_911', 62.4, 71.6, P('emergency'), [(0, 3.4, '"Bạn tôi đang ở nhờ nhà tôi.'), (3.4, 9.2, 'Tôi vừa về thì thấy cô ấy nằm trên sàn phòng tắm, máu me khắp nơi."')]),
    (None, 'bodycam_cash', 8, 22, None, [(0.5, 4, '(Cảnh sát tới hiện trường)')]),
    ('01_03', 'colin_raw', 50.6, 55.2, None, [(0.3, 4.0, '"Đêm qua cô ấy mất rồi."')]),
    ('06_05', 'interview_raw', 1946.4, 1949.6, None, [(0, 3.2, '"Cô không bị bắt nữa."')]),
    ('06_05', 'interview_raw', 2017.4, 2025.6, None, [(0, 1.5, '"Tôi muốn về lắm chứ.'), (1.5, 8.2, 'Họ còng tay tôi ngay trước nhà, hàng xóm ai cũng thấy."')]),
    ('06_06', 'interview_raw', 2227.0, 2231.2, None, [(0, 4.2, '"Có người thấy xe của cô ở ngay cạnh nhà Moriah."')]),
    ('06_06', 'interview_raw', 2291.0, 2294.2, None, [(0, 3.2, '"Được về thì tôi về."')]),
    ('12_01', 'gplcGOPE0l0', 58.0, 68.6, None, [(0, 10.6, '"Bồi thẩm đoàn kết luận bị cáo Kaitlin Armstrong phạm tội giết người."')]),
]


def run(cmd):
    r = subprocess.run([str(c) for c in cmd], capture_output=True, text=True)
    if r.returncode: sys.exit(f'FAILED: {" ".join(map(str, cmd))[:500]}\n{r.stderr[-1500:]}')
    return r.stdout

def dur(p): return float(run(['ffprobe', '-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', p]))


def plan():
    """Whole-frame timeline: shots [(start, n, visual, bite)], speech [(start, file)], subs [(a, b, style, text)]."""
    lines = json.loads(LINES.read_text())
    ids = [l['id'] for l in lines]
    assert set(SHOTS) <= set(ids), set(SHOTS) - set(ids)
    fr = lambda s: round(s * FPS)
    at, shots, speech, subs, opens = 0, [], [], [], []   # opens: visuals still waiting for their end
    def bite(b):
        nonlocal at
        _, src, a, z, pic, text = b
        n = fr(z - a); shots.append((at, n, pic or C(src, a), (src, a)))
        subs.extend((at / FPS + x, at / FPS + y, 'Sub', t) for x, y, t in text); at += n
    for b in BITES:
        if b[0] is None: bite(b)
    for i, l in enumerate(lines):
        nxt = lines[i + 1] if i + 1 < len(lines) else None
        after = [b for b in BITES if b[0] == l['id']]
        gap = 2.2 if not nxt else 0.3 if after else PART if nxt['part'] != l['part'] else PARA if nxt['para'] else GAP
        d = dur(VO / f"{l['id']}.wav") / TEMPO; n = fr(d + gap)
        speech.append((at, f"{l['id']}.wav")); subs.append((at / FPS, at / FPS + d + min(gap, .25), 'Sub', l['caption']))
        opens += [(at + fr(v[3] * n / FPS), v) for v in SHOTS.get(l['id'], [])]
        at += n
        if after or not nxt or nxt['id'] in SHOTS:
            for j, (s, v) in enumerate(opens): shots.append((s, (opens[j + 1][0] if j + 1 < len(opens) else at) - s, v, None))
            opens = []
            for b in after: bite(b)
    end = 0
    for s, n, *_ in shots: assert s == end and n >= 20, ('gap or flash', s, end, n); end = s + n
    assert end == at
    used, cards = {}, set()
    for s, n, (k, src, t, _), _b in shots:
        if k == 'card': assert src not in cards, f'card twice: {src}'; cards.add(src); continue
        for a, z in used.get(src, []): assert t >= z or t + n / FPS <= a, f'same footage twice: {src} {t}'
        used.setdefault(src, []).append((t, t + n / FPS))
        assert t + n / FPS <= dur(HD / f'{src}.mp4') + .05, f'{src} too short at {t}'
    return dict(frames=at, shots=shots, speech=speech, subs=subs)


def vf(src):
    k = KEEP.get(src, .8333)   # crop to the 1920x900 picture shape
    y = 'ih*.115' if src in MID else 'ih*.2' if src == 'RHleoVteuLc' else '0'
    return f'crop=trunc(ih*{k}*1920/{PIC_H}/2)*2:trunc(ih*{k}/2)*2:(iw-ow)/2:{y},scale=1920:{PIC_H}:flags=lanczos,setsar=1'


def pack():
    (PACK / 'tags').mkdir(parents=True, exist_ok=True)
    p = plan()
    def one(i):
        s, n, (k, src, t, _), b = p['shots'][i]; d = n / FPS
        tag = PACK / 'tags' / f'{i:03d}'; key = f'{k} {src} {t} {n} {b} {src in BED}'   # resume: skip shots that did not change
        if k != 'card' and tag.exists() and tag.read_text() == key: return
        for f in PACK.glob(f'[sb]{i:03d}.*'): f.unlink()
        if k == 'card': run(['cp', PNG / f'{src}.png', PACK / f's{i:03d}.png'])
        else:
            run(['ffmpeg', '-v', 'error', '-y', '-ss', t, '-i', HD / f'{src}.mp4', '-t', f'{d + .2:.3f}', '-an', '-vf', f'fps={FPS}', '-threads', 2,
                 '-c:v', 'libx264', '-preset', 'ultrafast', '-crf', 16, PACK / f's{i:03d}.mp4'])
        a = b or ((src, t) if src in BED else None)
        if a: run(['ffmpeg', '-v', 'error', '-y', '-ss', a[1], '-i', HD / f'{a[0]}.mp4', '-t', f'{d:.3f}', '-vn', '-ac', 2, '-ar', SR, PACK / f'b{i:03d}.wav'])
        tag.write_text(key)
    with ThreadPoolExecutor(3) as ex: list(ex.map(one, range(len(p['shots']))))
    for _, w in p['speech']: run(['cp', VO / w, PACK / w])
    (PACK / 'plan.json').write_text(json.dumps(p, ensure_ascii=False))
    print(len(p['shots']), 'shots', round(p['frames'] / FPS, 1), 's', run(['du', '-sh', PACK]).split()[0])


def sheet():
    p = plan(); d = PACK / 'sheet'; d.mkdir(exist_ok=True)
    def one(i):
        s, n, (k, src, *_), _b = p['shots'][i]
        cap = f"drawtext=text='{i} {src[:12]} {s / FPS:.0f}s {n / FPS:.1f}s':fontsize=22:fontcolor=yellow:box=1:boxcolor=black:x=4:y=4"
        inp = ['-i', PACK / f's{i:03d}.png'] if k == 'card' else ['-ss', n / FPS / 2, '-i', PACK / f's{i:03d}.mp4']
        run(['ffmpeg', '-v', 'error', '-y', *inp, '-frames:v', 1, '-vf', ('' if k == 'card' else vf(src) + ',') + 'scale=480:-2,' + cap, d / f'{i:03d}.png'])
    with ThreadPoolExecutor(4) as ex: list(ex.map(one, range(len(p['shots']))))


HEAD = """[Script Info]
ScriptType: v4.00+
PlayResX: 1920
PlayResY: 1080
WrapStyle: 0

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Sub,Be Vietnam Pro Medium,56,&H00FFFFFF,&H00FFFFFF,&H00000000,&H00000000,0,0,0,0,100,100,0,0,1,2,0,5,150,150,0,1
Style: Credit,Be Vietnam Pro,24,&H50FFFFFF,&H00FFFFFF,&H60000000,&H00000000,0,0,0,0,100,100,0,0,1,1.5,0,1,24,24,190,1

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
"""

def render():
    p = json.loads((PACK / 'plan.json').read_text()); w = PACK / 'work'; w.mkdir(exist_ok=True)
    ts = lambda t: f'{int(t // 3600)}:{int(t % 3600 // 60):02d}:{t % 60:05.2f}'
    ev = [f"Dialogue: 0,{ts(a)},{ts(b)},{st},,0,0,0,,{{\\pos(960,988)}}{t}" for a, b, st, t in p['subs']]
    def shot(i):
        s, n, (k, src, *_), b = p['shots'][i]; o = w / f'{i:03d}.mp4'
        inp = ['-loop', 1, '-framerate', FPS, '-i', PACK / f's{i:03d}.png'] if k == 'card' else ['-i', PACK / f's{i:03d}.mp4']
        f = f'scale=1920:{PIC_H},setsar=1' if k == 'card' else vf(src)
        run(['ffmpeg', '-v', 'error', '-y', *inp, '-vf', f'{f},fps={FPS},tpad=stop=-1:stop_mode=clone,format=yuv420p', '-frames:v', n, '-an', '-c:v', 'libx264',
             '-preset', 'ultrafast', '-crf', 12, '-threads', 2, '-video_track_timescale', 15360, o])
        got = int(run(['ffprobe', '-v', 'error', '-count_packets', '-select_streams', 'v', '-show_entries', 'stream=nb_read_packets', '-of', 'csv=p=0', o]).strip().strip(','))
        assert got == n, (i, src, got, n)
    with ThreadPoolExecutor(3) as ex: list(ex.map(shot, range(len(p['shots']))))
    for s, n, (k, src, *_), b in p['shots']:
        c = CREDIT.get(b[0] if b else src) if (k == 'clip' or b) else None
        if c: ev.append(f'Dialogue: 0,{ts(s / FPS)},{ts((s + n) / FPS)},Credit,,0,0,0,,Nguồn: {c}')
    (w / 'subs.ass').write_text(HEAD + '\n'.join(ev) + '\n')
    (w / 'v.txt').write_text(''.join(f"file '{i:03d}.mp4'\n" for i in range(len(p['shots']))))
    # Sound: one full-length mono track, written piece by piece so nothing can drift.
    import array
    total = p['frames'] * SR // FPS; mix = array.array('f', bytes(4 * total))
    def add(path, start, flt):
        raw = subprocess.run(['ffmpeg', '-v', 'error', '-i', str(path), '-af', flt, '-f', 'f32le', '-ac', '1', '-ar', str(SR), '-'], capture_output=True, check=True).stdout
        a = array.array('f', raw); o = start * SR // FPS
        for j in range(min(len(a), total - o)): mix[o + j] += a[j]
    for s, f in p['speech']: add(PACK / f, s, f'atempo={TEMPO},loudnorm=I=-17:TP=-2:LRA=7')
    for i, (s, n, v, b) in enumerate(p['shots']):
        fade = f'afade=t=in:d=0.05,afade=t=out:st={n / FPS - .25:.2f}:d=0.25'
        if not b:
            if v[1] in BED: add(PACK / f'b{i:03d}.wav', s, f'loudnorm=I=-31:TP=-12:LRA=7,{fade}')
            continue
        if b[0] in ('crime_porch',):   # keep real dynamics: raise the peak only
            r = subprocess.run(['ffmpeg', '-i', str(PACK / f'b{i:03d}.wav'), '-af', 'volumedetect', '-f', 'null', '-'], capture_output=True, text=True).stderr
            peak = float(r.split('max_volume:')[1].split()[0]); add(PACK / f'b{i:03d}.wav', s, f'volume={min(20, -3 - peak):.1f}dB,{fade}')
        else: add(PACK / f'b{i:03d}.wav', s, f'loudnorm=I={-26 if b[0] == "bodycam_cash" else -18}:TP=-2:LRA=7,{fade}')
    (w / 'mix.f32').write_bytes(mix.tobytes())
    run(['ffmpeg', '-v', 'error', '-y', '-f', 'concat', '-safe', 0, '-i', w / 'v.txt', '-f', 'f32le', '-ar', SR, '-ac', 1, '-i', w / 'mix.f32',
         '-vf', f"pad=1920:1080:0:0:black,subtitles={w / 'subs.ass'}:fontsdir={FONTS}", '-af', 'alimiter=limit=0.89:level=0,pan=stereo|c0=c0|c1=c0',
         '-c:v', 'libx264', '-preset', 'faster', '-crf', 18, '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-b:a', '192k', '-movflags', '+faststart', OUT])
    d = dur(OUT); assert abs(d - p['frames'] / FPS) < .1, d
    print(OUT, round(d, 1), 's', len(p['shots']), 'shots')


if __name__ == '__main__': {'pack': pack, 'sheet': sheet, 'render': render}[sys.argv[1]]()
