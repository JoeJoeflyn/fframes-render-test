"""Render a packed edit in parts: split.py part K N, then split.py join N."""
import array, json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1] if len(HERE.parents) > 1 else HERE
SRC, PNG = ROOT / 'public/assets/case/src', ROOT / 'public/assets/case/png'
VO = ROOT / 'public/audio/case/v3'
PACK = Path(os.environ.get('WF_PACK', Path.home() / '.cache/case-pack'))
FONTS = Path(os.environ.get('WF_FONTS', ROOT / 'apps/tech-short/fframes/fframes-doi-thu-remotion/media'))
OUT = Path(os.environ.get('WF_OUT', PACK / 'out.mp4'))
FPS, SR, PIC_H = 30, 48000, 900
TEMPO, GAP, PARA, PART = 0.94, 0.12, 0.38, 0.9   # speech speed, pauses in seconds

ABC, LC, POLICE, COURT = 'ABC News, 20/20', 'Law & Crime', 'Cảnh sát Tallahassee', 'Tòa án hạt Leon, Florida'
CREDIT = {'abc1': ABC, 'abc2': ABC, 'abc3': ABC, 'abc4': ABC, 'raw_phone': POLICE, 'raw_wendi_news': POLICE, 'raw_wendi_tv': POLICE, 'raw_wendi_think': POLICE,
          'raw_boyfriend': POLICE, 'call911': 'Cuộc gọi 911, Tallahassee', 'arrest': f'Camera cảnh sát, {LC}', 'arrest2': f'Camera cảnh sát, {LC}',
          'dan': 'The Federalist Society', 'garcia': COURT, 'wiretap_fbi': COURT, 'dolce': COURT, 'dolce_pic': COURT, 'jailcall_a': COURT, 'jailcall_b': COURT}
# Crop per source: (kept height, top, left), fractions of the frame; left None = centred. Removes banners and logos.
COMP = (.73, .09, None)
CROP = {**{f'abc{n}': (.8, 0, None) for n in (1, 2, 3, 4)}, 'raw_gym': (.6, .2, None), 'katie': (.8, 0, None), 'rivera2': (.7, 0, .16), 'charlie_cross': (.76, 0, None), 'charlie_verdict': (.74, 0, None),
        'arrest': (.66, .06, None), 'arrest2': (.64, .06, None), 'gym_phone': COMP, 'bf_bus_toll': COMP, 'dan': (.53, .1, .16), 'bump': (.8333, 0, None), 'tv_call': (.62, .12, None),
        'dolce_pic': (.55, 0, None), 'raw_phone': (.44, .44, .47), 'raw_boyfriend': (.28, .46, .54), 'raw_wendi_news': (.62, .33, None), 'raw_wendi_tv': (.62, .33, None),
        'raw_wendi_think': (.62, .33, None)}
FRAMED = {'raw_boyfriend', 'raw_wendi_news'}   # too small to fill the screen: shown in a frame
WALK, GYM, TIGHT, BUS = (.47, .27, .435), (.66, 0, .14), (.5, .02, .24), (.64, .09, 0)
MAIL, FACE = (.71, .1, None), (.65, .09, None)
SLIDE = (0, .1, 1, .57)   # four numbers = left, top, width, height of a piece shown whole in a frame
CLEAN = {'tv_call': 'highpass=f=250,lowpass=f=3600,afftdn=nr=18:nf=-38', 'dolce': 'highpass=f=250,lowpass=f=3600,afftdn=nr=14:nf=-32'}   # faint recordings: less noise, words untouched
# a colour change between shots restarts ffmpeg's filters and drops frames, so every shot gets the same tags
BT709 = 'setparams=range=tv:colorspace=bt709:color_primaries=bt709:color_trc=bt709'
BED = {'arrest', 'arrest2'}   # own sound stays, low, under the narrator

C = lambda src, t, at=0.0, crop=None: ('clip', src, t, at, crop)     # at = fraction of the sentence where the shot starts
P = lambda card, at=0.0: ('card', card, 0, at, None)
A = lambda n, t, at=0.0, crop=None: C(f'abc{n}', round(t + .07, 2), at, crop)   # an ABC shot, named by its start in shots.json

SHOTS, BITES = {}, []


def run(cmd):
    r = subprocess.run([str(c) for c in cmd], capture_output=True, text=True)
    if r.returncode: sys.exit(f'FAILED: {" ".join(map(str, cmd))[:300]}\n{r.stderr[-1500:]}')
    return r.stdout

_d = {}
def dur(p):
    if p not in _d: _d[p] = float(run(['ffprobe', '-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', p]))
    return _d[p]


def plan():
    """Whole-frame timeline: shots [(start, n, visual)], sounds [(start, n, src, t)], speech [(start, file)], subs [(a, b, text)]."""
    lines = json.loads((HERE / 'lines.json').read_text()); ids = [l['id'] for l in lines]
    assert set(SHOTS) <= set(ids), set(SHOTS) - set(ids)
    assert {b[0] for b in BITES} <= {None, *ids}
    fr = lambda s: round(s * FPS)
    at, shots, sounds, speech, subs, opens = 0, [], [], [], [], []   # opens: visuals still waiting for their end
    def close():
        nonlocal opens
        for j, (s, v) in enumerate(opens): shots.append((s, (opens[j + 1][0] if j + 1 < len(opens) else at) - s, v))
        opens = []
    def bite(b):
        """b = (sentence it follows, src, in, out, pictures, subtitles); subtitles are timed in the source clip.
        pictures: None = its own, SAME = keep the last one, or a list of visuals."""
        nonlocal at
        _, src, a, z, pics, text = b
        if pics != SAME: close(); opens.extend((at + fr(v[3] * (z - a)), v) for v in pics or [C(src, a)])
        sounds.append((at, fr(z - a), src, a))
        for x, y, t in text:
            assert a - .01 <= x < y <= z + .01, ('subtitle outside its clip', src, x, y); subs.append((at / FPS + x - a, at / FPS + y - a, t))
        at += fr(z - a)
    for b in BITES:
        if b[0] is None: bite(b)
    for i, l in enumerate(lines):
        nxt = lines[i + 1] if i + 1 < len(lines) else None
        after = [b for b in BITES if b[0] == l['id']]
        gap = 2.2 if not nxt else 0.3 if after else PART if nxt['part'] != l['part'] else PARA if nxt['para'] else GAP
        d = dur(VO / f"{l['id']}.wav") / TEMPO; n = fr(d + gap)
        new = SHOTS.get(l['id'], [])
        if new and new[0][3] == 0: close()
        assert new or opens, ('nothing on screen', l['id'])
        speech.append((at, f"{l['id']}.wav")); subs.append((at / FPS, at / FPS + d + min(gap, .25), l['caption']))
        opens += [(at + fr(v[3] * n / FPS), v) for v in new]
        at += n
        for b in after: bite(b)
        if after and nxt: assert SHOTS.get(nxt['id'], [P('')])[0][3] == 0 and nxt['id'] in SHOTS, ('needs its own picture after a recording', nxt['id'])
    close()
    end = 0
    for s, n, v in shots: assert s == end and n >= 20, ('gap or flash', s, end, n, v); end = s + n
    assert end == at
    assert not [t for *_, t in subs if t.startswith('(')], 'no sound labels'
    if SRC.exists():
        cuts = json.loads((HERE / 'shots.json').read_text()); used, cards, bad = {}, set(), []
        for s, n, (k, src, t, *_) in shots:
            if k == 'card':
                if src in cards or not (PNG / f'{src}.png').exists(): bad.append(('card twice or missing', src))
                cards.add(src); continue
            z = t + n / FPS
            if any(t < y - .01 and z > x + .01 for x, y in used.get(src, [])): bad.append(('same footage twice', src, t))
            used.setdefault(src, []).append((t, z))
            if z > dur(SRC / f'{src}.mp4') + .05: bad.append(('too short', src, t, round(z, 1)))
            if src in cuts and not any(x - .05 <= t and z <= x + d + .03 for x, d in ((a, b - a) for a, b in cuts[src])): bad.append(('runs past its shot', src, t, round(z, 2), f'{n / FPS:.1f}s'))
        assert not bad, '\n' + '\n'.join(map(str, bad))
        print(len(cards), 'cards, not used:', sorted({p.stem for p in PNG.glob('*.png')} - cards))
    return dict(frames=at, shots=shots, sounds=sounds, speech=speech, subs=subs)


def vf(src, crop=None):
    if crop and len(crop) == 4:
        x, y, w, h = crop; return f'crop=iw*{w}:ih*{h}:iw*{x}:ih*{y},scale=1500:760:force_original_aspect_ratio=decrease:force_divisible_by=2:flags=lanczos,pad=iw+20:ih+20:10:10:0xf4f1ea,pad=1920:{PIC_H}:(ow-iw)/2:(oh-ih)/2:0x17191d,setsar=1'
    k, top, x = crop or CROP.get(src, (.8333, 0, None))
    c = f'crop=trunc(ih*{k}*1920/{PIC_H}/2)*2:trunc(ih*{k}/2)*2:{"(iw-ow)/2" if x is None else f"iw*{x}"}:ih*{top},'
    if src in FRAMED: return c + f'scale=1280:600:flags=lanczos,pad=1300:620:10:10:0xf4f1ea,pad=1920:{PIC_H}:(ow-iw)/2:(oh-ih)/2:0x17191d,setsar=1'
    return c + f'scale=1920:{PIC_H}:flags=lanczos,setsar=1'


def pack():
    (PACK / 'tags').mkdir(parents=True, exist_ok=True); p = plan(); keep = {'plan.json'}
    def trim(name, key, make):   # resume: skip what did not change
        keep.add(name); tag = PACK / 'tags' / name
        if (PACK / name).exists() and tag.exists() and tag.read_text() == key: return
        make(PACK / name); tag.write_text(key)
    def wav(src, t, n): return lambda o: run(['ffmpeg', '-v', 'error', '-y', '-ss', t, '-i', SRC / f'{src}.mp4', '-t', f'{n / FPS:.3f}', '-vn', '-af', CLEAN.get(src, 'anull'), '-ac', 1, '-ar', SR, o])
    def one(i):
        s, n, (k, src, t, _, crop) = p['shots'][i]
        if k == 'card': keep.add(f's{i:03d}.png'); run(['cp', PNG / f'{src}.png', PACK / f's{i:03d}.png']); return
        trim(f's{i:03d}.mp4', f'{src} {t} {n}', lambda o: run(['ffmpeg', '-v', 'error', '-y', '-ss', t, '-i', SRC / f'{src}.mp4', '-t', f'{n / FPS + .2:.3f}', '-an', '-vf', f'fps={FPS}',
             '-threads', 2, '-c:v', 'libx264', '-preset', 'ultrafast', '-crf', 17, '-pix_fmt', 'yuv420p', o]))
        if src in BED and not any(a <= s < a + m for a, m, *_ in p['sounds']): trim(f'b{i:03d}.wav', f'{src} {t} {n}', wav(src, t, n))
    with ThreadPoolExecutor(3) as ex: list(ex.map(one, range(len(p['shots']))))
    for j, (s, n, src, t) in enumerate(p['sounds']): trim(f'q{j:03d}.wav', f'{src} {t} {n}', wav(src, t, n))
    for _, w in p['speech']: keep.add(w); run(['cp', VO / w, PACK / w])
    (PACK / 'plan.json').write_text(json.dumps(p, ensure_ascii=False))
    for f in PACK.iterdir():
        if f.is_file() and f.name not in keep: f.unlink()
    print(len(p['shots']), 'shots', round(p['frames'] / FPS / 60, 2), 'min', run(['du', '-sh', PACK]).split()[0])


def sheet():
    p = plan(); d = PACK / 'sheet'; d.mkdir(exist_ok=True); N = len(p['shots'])
    def one(i):
        s, n, (k, src, t, _, crop) = p['shots'][i]; m = PACK / f's{i:03d}.mp4'
        cap = f"drawtext=text='{i} {src[:14]} {t:g} {s // FPS // 60}\\:{s // FPS % 60:02d}':fontsize=22:fontcolor=yellow:box=1:boxcolor=black:x=4:y=4"
        inp = ['-i', PACK / f's{i:03d}.png'] if k == 'card' else ['-ss', n / FPS / 2, '-i', m]
        run(['ffmpeg', '-v', 'error', '-y', *inp, '-frames:v', 1, '-vf', ('' if k == 'card' else vf(src, crop) + ',') + 'scale=480:-2,' + cap, d / f'{i:03d}.png'])
        if k == 'card' or src.startswith('abc'): return
        r = subprocess.run(['ffmpeg', '-i', str(m), '-t', str(n / FPS), '-vf', "select='gt(scene,0.25)',showinfo", '-f', 'null', '-'], capture_output=True, text=True).stderr
        hits = [x.split()[0] for x in r.split('pts_time:')[1:]]
        if hits: print('cut inside shot', i, src, t, 'at', hits)
    with ThreadPoolExecutor(4) as ex: list(ex.map(one, range(N)))
    for k in range(0, N, 40): run(['ffmpeg', '-v', 'error', '-y', '-start_number', k, '-i', d / '%03d.png', '-frames:v', 1, '-vf', 'tile=5x8', '-q:v', 3, d / f'sheet{k // 40}.jpg'])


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

def ranges(p, n):
    """Split the shots into n runs of about equal length: [(first shot, last shot + 1)]."""
    out, first = [], 0
    for k in range(1, n + 1):
        last = next((i for i, (s, *_ ) in enumerate(p['shots']) if s >= p['frames'] * k / n), len(p['shots']))
        out.append((first, last)); first = last
    assert out[-1][1] == len(p['shots']) and all(a < b for a, b in out); return out

def part(k, N):
    p = json.loads((PACK / 'plan.json').read_text()); w = PACK / 'work'; w.mkdir(exist_ok=True); lo, hi = ranges(p, N)[k]
    t0 = p['shots'][lo][0]; frames = sum(p['shots'][i][1] for i in range(lo, hi))
    ts = lambda t: f'{int(t // 3600)}:{int(t % 3600 // 60):02d}:{t % 60:05.2f}'
    ev = [f"Dialogue: 0,{ts(a)},{ts(b)},Sub,,0,0,0,,{{\\pos(960,988)}}{t}" for a, b, t in p['subs']]
    for s, n, (kind, src, *_) in p['shots']:
        q = next((x[2] for x in p['sounds'] if x[0] <= s < x[0] + x[1]), None)   # a card over a recording credits the recording
        c = CREDIT.get(src, LC) if kind == 'clip' else CREDIT.get(q, LC) if q else None
        if c: ev.append(f'Dialogue: 0,{ts(s / FPS)},{ts((s + n) / FPS)},Credit,,0,0,0,,Nguồn: {c}')
    (w / 'subs.ass').write_text(HEAD + '\n'.join(ev) + '\n')
    def shot(i):
        s, n, (kind, src, _, _, crop) = p['shots'][i]; o = w / f'{i:03d}.mp4'
        inp = ['-loop', 1, '-framerate', FPS, '-i', PACK / f's{i:03d}.png'] if kind == 'card' else ['-i', PACK / f's{i:03d}.mp4']
        f = f'scale=1920:{PIC_H},setsar=1' if kind == 'card' else vf(src, crop)
        run(['ffmpeg', '-v', 'error', '-y', *inp, '-vf', f'{f},fps={FPS},tpad=stop=-1:stop_mode=clone,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p,{BT709}', '-frames:v', n, '-an', '-c:v', 'libx264',
             '-preset', 'ultrafast', '-crf', 12, '-threads', 2, '-video_track_timescale', 15360, o])
        assert count(o) == n, (i, src, count(o), n)
    with ThreadPoolExecutor(3) as ex: list(ex.map(shot, range(lo, hi)))
    (w / 'v.txt').write_text(''.join(f"file '{i:03d}.mp4'\n" for i in range(lo, hi)))
    o = PACK / f'part{k}.mp4'
    run(['ffmpeg', '-v', 'error', '-y', '-f', 'concat', '-safe', 0, '-i', w / 'v.txt', '-an',
         '-vf', f"pad=1920:1080:0:0:black,setpts=PTS+{t0 / FPS}/TB,subtitles={w / 'subs.ass'}:fontsdir={FONTS},setpts=PTS-{t0 / FPS}/TB",
         '-c:v', 'libx264', '-preset', 'faster', '-crf', 19, '-pix_fmt', 'yuv420p', '-video_track_timescale', 15360, o])
    assert count(o) == frames, (count(o), frames); print('part', k, frames, 'frames')

def count(f): return int(run(['ffprobe', '-v', 'error', '-count_packets', '-select_streams', 'v', '-show_entries', 'stream=nb_read_packets', '-of', 'csv=p=0', f]).strip().strip(','))

def join(N):
    p = json.loads((PACK / 'plan.json').read_text()); w = PACK / 'work'; w.mkdir(exist_ok=True)
    total = p['frames'] * SR // FPS; mix = array.array('f', bytes(4 * total))   # one full-length track, so nothing can drift
    def add(path, start, flt):
        a = array.array('f', subprocess.run(['ffmpeg', '-v', 'error', '-i', str(path), '-af', flt, '-f', 'f32le', '-ac', '1', '-ar', str(SR), '-'], capture_output=True, check=True).stdout)
        o = start * SR // FPS
        for j in range(min(len(a), total - o)): mix[o + j] += a[j]
    for s, f in p['speech']: add(PACK / f, s, f'atempo={TEMPO},loudnorm=I=-17:TP=-2:LRA=7')
    for j, (s, n, *_) in enumerate(p['sounds']): add(PACK / f'q{j:03d}.wav', s, f'loudnorm=I=-18:TP=-2:LRA=7,afade=t=in:d=0.05,afade=t=out:st={max(0, n / FPS - .12):.2f}:d=0.12')
    for i, (s, n, _) in enumerate(p['shots']):
        if (PACK / f'b{i:03d}.wav').exists(): add(PACK / f'b{i:03d}.wav', s, f'loudnorm=I=-31:TP=-9:LRA=7,afade=t=in:d=0.05,afade=t=out:st={max(0, n / FPS - .25):.2f}:d=0.25')
    (w / 'mix.f32').write_bytes(mix.tobytes())
    (w / 'p.txt').write_text(''.join(f"file '{PACK / f'part{k}.mp4'}'\n" for k in range(N)))
    run(['ffmpeg', '-v', 'error', '-y', '-f', 'concat', '-safe', 0, '-i', w / 'p.txt', '-f', 'f32le', '-ar', SR, '-ac', 1, '-i', w / 'mix.f32', '-map', '0:v', '-map', '1:a',
         '-c:v', 'copy', '-af', 'alimiter=limit=0.89:level=0,pan=stereo|c0=c0|c1=c0', '-c:a', 'aac', '-b:a', '192k', '-movflags', '+faststart', OUT])
    assert count(OUT) == p['frames'], (count(OUT), p['frames']); assert abs(dur(OUT) - p['frames'] / FPS) < .15, dur(OUT)
    print(OUT, round(dur(OUT), 1), 's', len(p['shots']), 'shots')


if __name__ == '__main__':
    a = sys.argv[1:]
    if a[0] == 'plan': p = plan(); print(len(p['shots']), 'shots', round(p['frames'] / FPS / 60, 2), 'min', round(sum(x[1] for x in p['sounds']) / FPS), 's of recordings')
    else: {'pack': pack, 'sheet': sheet, 'part': part, 'join': join}[a[0]](*map(int, a[1:]))
