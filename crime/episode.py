"""Build a full crime episode, 1920x1080, cut by sentence. Never edit this file for a case: the case lives in content/<slug>/.

  python3 .agents/skills/video-true-crime/episode.py <slug> COMMAND

  lines                       script.md -> lines.json (caption = what is shown, say = what the voice reads)
  cuts SRC...                 find the camera cuts in edited news clips -> shots.json + a sheet with every shot's start time
  look NAME SRC:A:B:STEP[:CROP] ...   sheet of frames from A to B seconds, with the crop the edit uses
  plan                        check the whole edit, print its length. Changes nothing.
  pack                        trim the used seconds of every clip (resumes)
  sheet                       one picture per shot -> pack/sheet/sheet*.jpg, and a list of cuts hidden inside a shot
  render                      render on 16 GitHub machines, join here -> pack/out.mp4, delete the uploaded clips
  fix                         after a small change: render only the changed parts here, then join
  check                       test pack/out.mp4 again -> pack/check/*.jpg

pack = ~/.cache/<slug>-pack. GitHub runs only `episode.py - part K 16` on the packed clips.
"""
import array, hashlib, importlib.util, json, os, re, shutil, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3] if len(Path(__file__).resolve().parents) > 3 else Path('/')
SLUG = sys.argv[1] if len(sys.argv) > 1 else ''
HERE, ASSETS, VO = ROOT / 'content' / SLUG, ROOT / 'public/assets' / SLUG, ROOT / 'public/audio' / SLUG / 'final'
SRC, PNG = ASSETS / 'src', ASSETS / 'png'
PACK = Path(os.environ.get('WF_PACK', Path.home() / f'.cache/{SLUG}-pack'))
FONTS = Path(os.environ.get('WF_FONTS', ROOT / 'apps/tech-short/fframes/fframes-doi-thu-remotion/media'))
OUT = PACK / 'out.mp4'
REPO, TAG, N = 'JoeJoeflyn/fframes-render-test', 'crime-pack', 16
FPS, SR, PIC_H = 30, 48000, 900
TEMPO, GAP, PARA, PART = 0.94, 0.12, 0.38, 0.9   # speech speed, pauses in seconds
# a colour change between shots restarts ffmpeg's filters and drops frames, so every shot gets the same tags
BT709 = 'setparams=range=tv:colorspace=bt709:color_primaries=bt709:color_trc=bt709'
SAME = 'same'

C = lambda src, t, at=0.0, crop=None: ('clip', src, t, at, crop)
P = lambda card, at=0.0: ('card', card, 0, at, None)


def run(cmd):
    r = subprocess.run([str(c) for c in cmd], capture_output=True, text=True)
    if r.returncode: sys.exit(f'FAILED: {" ".join(map(str, cmd))[:300]}\n{r.stderr[-1500:]}')
    return r.stdout

_d = {}
def dur(p):
    if p not in _d: _d[p] = float(run(['ffprobe', '-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', p]))
    return _d[p]

def count(f): return int(run(['ffprobe', '-v', 'error', '-count_packets', '-select_streams', 'v', '-show_entries', 'stream=nb_read_packets', '-of', 'csv=p=0', f]).strip().strip(','))

def case():
    """The case's own data: content/<slug>/edit.py, run with C, P, A and SAME already defined."""
    g = dict(C=C, P=P, SAME=SAME, CREDIT={}, CROP={}, FRAMED=set(), CLEAN={}, BED=set(), SHOTS={}, BITES=[],
             A=lambda src, t, at=0.0, crop=None: C(src, round(t + .07, 2), at, crop))   # a shot named by its start in shots.json
    if (HERE / 'edit.py').exists(): exec((HERE / 'edit.py').read_text(), g)
    return type('Case', (), g)


def lines():
    s = importlib.util.spec_from_file_location('narration', HERE / 'narration.py'); m = importlib.util.module_from_spec(s); s.loader.exec_module(m)
    out = m.lines(HERE / 'script.md'); (HERE / 'lines.json').write_text(json.dumps(out, ensure_ascii=False, indent=0))
    print(len(out), 'sentences,', len({l['part'] for l in out}), 'chapters')


def plan():
    """Whole-frame timeline: shots [(start, n, visual)], sounds [(start, n, src, t)], speech [(start, file)], subs [(a, b, text)]."""
    c = case(); SHOTS, BITES = c.SHOTS, c.BITES
    L = json.loads((HERE / 'lines.json').read_text()); ids = [l['id'] for l in L]
    assert set(SHOTS) <= set(ids), ('SHOTS names a sentence that does not exist', sorted(set(SHOTS) - set(ids))[:8])
    assert {b[0] for b in BITES} <= {None, *ids}, 'BITES names a sentence that does not exist'
    miss = [i for i in ids if not (VO / f'{i}.wav').exists()]; assert not miss, ('no voice for', miss)
    fr = lambda s: round(s * FPS)
    at, shots, sounds, speech, subs, opens = 0, [], [], [], [], []   # opens: visuals still waiting for their end
    def close():
        nonlocal opens
        for j, (s, v) in enumerate(opens): shots.append((s, (opens[j + 1][0] if j + 1 < len(opens) else at) - s, v))
        opens = []
    def bite(b):
        nonlocal at
        _, src, a, z, pics, text = b
        if pics != SAME: close(); opens.extend((at + fr(v[3] * (z - a)), v) for v in pics or [C(src, a)])
        sounds.append((at, fr(z - a), src, a))
        for x, y, t in text:
            assert a - .01 <= x < y <= z + .01, ('subtitle outside its clip', src, x, y); subs.append((at / FPS + x - a, at / FPS + y - a, t))
        at += fr(z - a)
    for b in BITES:
        if b[0] is None: bite(b)
    for i, l in enumerate(L):
        nxt = L[i + 1] if i + 1 < len(L) else None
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
    end, bad = 0, []
    for s, n, v in shots:
        if s != end or n < 20: bad.append(('gap, or shot under 20 frames', f'{s / FPS:.1f}s', n, v))
        end = s + n
    assert end == at
    bad += [('sound label in a subtitle', t) for *_, t in subs if t.startswith('(')]
    cuts = json.loads((HERE / 'shots.json').read_text()) if (HERE / 'shots.json').exists() else {}; used, cards = {}, set()
    for s, n, (k, src, t, *_) in shots:
        if k == 'card':
            if src in cards: bad.append(('card used twice', src))
            if not (PNG / f'{src}.png').exists(): bad.append(('card not drawn', src))
            cards.add(src); continue
        if not (SRC / f'{src}.mp4').exists(): bad.append(('no such clip', src)); continue
        if src not in c.CREDIT: bad.append(('no CREDIT for', src))
        z = t + n / FPS
        if any(t < y - .01 and z > x + .01 for x, y in used.get(src, [])): bad.append(('same footage twice', src, t))
        used.setdefault(src, []).append((t, z))
        if z > dur(SRC / f'{src}.mp4') + .05: bad.append(('clip too short', src, t, round(z, 1)))
        if src in cuts and not any(x - .05 <= t and z <= y + .03 for x, y in cuts[src]): bad.append(('runs past its shot', src, t, round(z, 2), f'needs {n / FPS:.1f}s'))
    bad = list(dict.fromkeys(bad))
    if bad: sys.exit(f'{len(bad)} problems:\n' + '\n'.join(map(str, bad)))
    credits = []
    for s, n, (k, src, *_) in shots:
        q = src if k == 'clip' else next((x[2] for x in sounds if x[0] <= s < x[0] + x[1]), None)   # a card over a recording credits the recording
        if q: credits.append((s, n, c.CREDIT[q]))
    print(len(shots), 'shots', round(at / FPS / 60, 2), 'min', round(sum(x[1] for x in sounds) / FPS), 's of recordings', len(cards), 'cards, not used:', sorted({p.stem for p in PNG.glob('*.png')} - cards))
    return dict(frames=at, shots=shots, filters=[None if v[0] == 'card' else vf(c, v[1], v[4]) for *_, v in shots], sounds=sounds, speech=speech, subs=subs, credits=credits)


def vf(c, src, crop=None):
    """crop = (kept height, top, left) as fractions, left None = centred; or (left, top, width, height) = a piece shown whole in a frame."""
    if crop and len(crop) == 4:
        x, y, w, h = crop; return f'crop=iw*{w}:ih*{h}:iw*{x}:ih*{y},scale=1500:760:force_original_aspect_ratio=decrease:force_divisible_by=2:flags=lanczos,pad=iw+20:ih+20:10:10:0xf4f1ea,pad=1920:{PIC_H}:(ow-iw)/2:(oh-ih)/2:0x17191d,setsar=1'
    k, top, x = crop or c.CROP.get(src, (.8333, 0, None))
    f = f'crop=trunc(ih*{k}*1920/{PIC_H}/2)*2:trunc(ih*{k}/2)*2:{"(iw-ow)/2" if x is None else f"iw*{x}"}:ih*{top},'
    if src in c.FRAMED: return f + f'scale=1280:600:flags=lanczos,pad=1300:620:10:10:0xf4f1ea,pad=1920:{PIC_H}:(ow-iw)/2:(oh-ih)/2:0x17191d,setsar=1'
    return f + f'scale=1920:{PIC_H}:flags=lanczos,setsar=1'

LABEL = "drawtext=text='{}':fontsize={}:fontcolor=yellow:box=1:boxcolor=black:x=3:y=3"
def tile(d, out, cols, n): run(['ffmpeg', '-v', 'error', '-y', '-i', d / '%03d.png', '-frames:v', 1, '-vf', f'tile={cols}x{-(-n // cols)}', '-q:v', 3, out]); print(out)

def cuts(*names):
    """Every shot of an edited clip: [start, end]. Shots under 1.6 s are left out."""
    f = HERE / 'shots.json'; J = json.loads(f.read_text()) if f.exists() else {}
    for n in names:
        e = subprocess.run(['ffmpeg', '-hide_banner', '-threads', '3', '-i', str(SRC / f'{n}.mp4'), '-an', '-vf', "scale=320:-2,select='gt(scene,0.28)',showinfo", '-f', 'null', '-'], capture_output=True, text=True).stderr
        t = [0.0, *map(float, re.findall(r'pts_time:([\d.]+)', e)), dur(SRC / f'{n}.mp4')]
        J[n] = L = [(round(a, 2), round(b, 2)) for a, b in zip(t, t[1:]) if b - a >= 1.6]; f.write_text(json.dumps(J))
        d = PACK / 'tmp'; shutil.rmtree(d, ignore_errors=True); d.mkdir(parents=True)
        for i, (a, b) in enumerate(L): run(['ffmpeg', '-v', 'error', '-y', *seek(n, (a + b) / 2), '-frames:v', 1, '-vf', 'scale=240:135,' + LABEL.format(f'{a:.1f}+{b - a:.1f}', 19), d / f'{i:03d}.png'])
        tile(d, PACK / f'cuts_{n}.jpg', 8, len(L))

def seek(src, t):   # start 10 s early and decode up to t: some clips lose whole seconds when ffmpeg jumps straight to a time
    e = max(0, float(t) - 10); return ['-ss', e, '-i', SRC / f'{src}.mp4', '-ss', float(t) - e]


def look(name, *specs):
    c = case(); J = []; d = PACK / 'tmp'; shutil.rmtree(d, ignore_errors=True); d.mkdir(parents=True)
    for s in specs:
        src, a, b, step, *crop = s.split(':'); t = float(a)
        while t < float(b): J.append((src, t, getattr(c, crop[0]) if crop else None)); t += float(step)
    def one(i): src, t, crop = J[i]; run(['ffmpeg', '-v', 'error', '-y', *seek(src, t), '-frames:v', 1, '-vf', vf(c, src, crop) + ',scale=320:150,' + LABEL.format(f'{src} {t:g}', 16), d / f'{i:03d}.png'])
    with ThreadPoolExecutor(4) as ex: list(ex.map(one, range(len(J))))
    tile(d, PACK / f'look_{name}.jpg', 6, len(J))


def pack():
    (PACK / 'tags').mkdir(parents=True, exist_ok=True); p = plan(); c = case(); keep = {'plan.json', 'out.mp4', *(f'part{k}.{x}' for k in range(N) for x in ('mp4', 'txt'))}
    def trim(name, key, make):   # resume: skip what did not change
        keep.add(name); tag = PACK / 'tags' / name
        if (PACK / name).exists() and tag.exists() and tag.read_text() == key: return
        make(PACK / name); tag.write_text(key)
    def wav(src, t, n): return lambda o: run(['ffmpeg', '-v', 'error', '-y', '-ss', t, '-i', SRC / f'{src}.mp4', '-t', f'{n / FPS:.3f}', '-vn', '-af', c.CLEAN.get(src, 'anull'), '-ac', 1, '-ar', SR, '-c:a', 'pcm_s16le', o])
    def one(i):
        s, n, (k, src, t, _, crop) = p['shots'][i]
        if k == 'card':   # a moving card (evidence/build.py) wins over the still one
            f = next(f for f in (PNG / f'{src}.mp4', PNG / f'{src}.png') if f.exists()); o = f's{i:03d}{f.suffix}'
            keep.add(o); shutil.copy(f, PACK / o); (PACK / 'tags' / o).unlink(missing_ok=True); return
        trim(f's{i:03d}.mp4', f'{src} {t} {n}', lambda o: run(['ffmpeg', '-v', 'error', '-y', *seek(src, t), '-t', f'{n / FPS + .2:.3f}', '-an', '-vf', f'fps={FPS}',
             '-threads', 2, '-c:v', 'libx264', '-preset', 'ultrafast', '-crf', 17, '-pix_fmt', 'yuv420p', o]))
        if src in c.BED and not any(a <= s < a + m for a, m, *_ in p['sounds']): trim(f'b{i:03d}.wav', f'{src} {t} {n}', wav(src, t, n))
    with ThreadPoolExecutor(3) as ex: list(ex.map(one, range(len(p['shots']))))
    short = [(i, v[1], v[2]) for i, (_, n, v) in enumerate(p['shots']) if v[0] != 'card' and count(PACK / f's{i:03d}.mp4') < n]
    if short: sys.exit(f'shot files with too few frames: {short}')
    for j, (s, n, src, t) in enumerate(p['sounds']): trim(f'q{j:03d}.wav', f'{src} {t} {n} {c.CLEAN.get(src, "")}'.strip(), wav(src, t, n))
    for _, w in p['speech']: keep.add(w); shutil.copy(VO / w, PACK / w)
    (PACK / 'plan.json').write_text(json.dumps(p, ensure_ascii=False))
    for f in PACK.iterdir():
        if f.is_file() and f.name not in keep and f.suffix != '.jpg': f.unlink()
    return p


def sheet():
    p = pack(); d = PACK / 'sheet'; shutil.rmtree(d, ignore_errors=True); d.mkdir(); n_all = len(p['shots']); edited = json.loads((HERE / 'shots.json').read_text()) if (HERE / 'shots.json').exists() else {}
    def one(i):
        s, n, (k, src, t, *_) = p['shots'][i]; m = PACK / f's{i:03d}.mp4'
        cap = LABEL.format(f'{i} {src[:14]} {t:g} {s // FPS // 60}\\:{s // FPS % 60:02d}', 22)
        run(['ffmpeg', '-v', 'error', '-y', *(['-i', PNG / f'{src}.png'] if k == 'card' else ['-ss', n / FPS / 2, '-i', m]), '-frames:v', 1, '-vf', (f"{p['filters'][i]}," if k == 'clip' else '') + 'scale=480:-2,' + cap, d / f'{i:03d}.png'])
        if k == 'card' or src in edited: return
        r = subprocess.run(['ffmpeg', '-i', str(m), '-vf', "select='gt(scene,0.25)',showinfo", '-f', 'null', '-'], capture_output=True, text=True).stderr
        hits = [round(float(x), 2) for x in re.findall(r'pts_time:([\d.]+)', r) if float(x) < n / FPS]
        if hits: print('cut inside shot', i, src, t, 'after', hits, 's')
    with ThreadPoolExecutor(4) as ex: list(ex.map(one, range(n_all)))
    for k in range(0, n_all, 40): run(['ffmpeg', '-v', 'error', '-y', '-start_number', k, '-i', d / '%03d.png', '-frames:v', 1, '-vf', 'tile=5x8', '-q:v', 3, d / f'sheet{k // 40}.jpg']); print(d / f'sheet{k // 40}.jpg')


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

FADE = 1.5   # seconds: the last picture and sound fade out, so the film does not stop on a hard cut

def ranges(p, n):
    """Split the shots into n runs of about equal length: [(first shot, last shot + 1)]."""
    out, first = [], 0
    for k in range(1, n + 1):
        last = next((i for i, (s, *_ ) in enumerate(p['shots']) if s >= p['frames'] * k / n), len(p['shots']))
        out.append((first, last)); first = last
    assert out[-1][1] == len(p['shots']) and all(a < b for a, b in out); return out

def card_file(i): return next(f for f in (PACK / f's{i:03d}.mp4', PACK / f's{i:03d}.png') if f.exists())

def signature(p, k, n):
    """Everything that decides how part k looks. Same signature = the part need not be rendered again."""
    lo, hi = ranges(p, n)[k]; a, z = p['shots'][lo][0], sum(p['shots'][hi - 1][:2])
    png = [hashlib.md5(card_file(i).read_bytes()).hexdigest() for i in range(lo, hi) if p['shots'][i][2][0] == 'card']
    txt = [[x for x in p['subs'] if x[0] * FPS < z and x[1] * FPS > a], [x for x in p['credits'] if a <= x[0] < z]]
    if k == n - 1: txt.append(f'fade {FADE}')
    return hashlib.md5(json.dumps([p['shots'][lo:hi], p['filters'][lo:hi], png, txt]).encode()).hexdigest()

def part(k, n=N):
    k, n = int(k), int(n); p = json.loads((PACK / 'plan.json').read_text()); w = PACK / 'work'; w.mkdir(exist_ok=True); lo, hi = ranges(p, n)[k]
    t0 = p['shots'][lo][0] / FPS; frames = sum(p['shots'][i][1] for i in range(lo, hi))
    ts = lambda t: f'{int(t // 3600)}:{int(t % 3600 // 60):02d}:{t % 60:05.2f}'
    ev = [f"Dialogue: 0,{ts(a)},{ts(b)},Sub,,0,0,0,,{{\\pos(960,988)}}{t}" for a, b, t in p['subs']]
    ev += [f'Dialogue: 0,{ts(s / FPS)},{ts((s + m) / FPS)},Credit,,0,0,0,,Nguồn: {c}' for s, m, c in p['credits']]
    (w / 'subs.ass').write_text(HEAD + '\n'.join(ev) + '\n')
    def shot(i):
        s, m, (kind, *_) = p['shots'][i]; o = w / f'{i:03d}.mp4'
        src = card_file(i) if kind == 'card' else PACK / f's{i:03d}.mp4'; inp = ['-loop', 1, '-framerate', FPS, '-i', src] if src.suffix == '.png' else ['-i', src]
        f = p['filters'][i] or f'scale=1920:{PIC_H},setsar=1'
        run(['ffmpeg', '-v', 'error', '-y', *inp, '-vf', f'{f},fps={FPS},tpad=stop=-1:stop_mode=clone,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p,{BT709}', '-frames:v', m, '-an',
             '-c:v', 'libx264', '-preset', 'ultrafast', '-crf', 12, '-threads', 2, '-video_track_timescale', 15360, o])
        assert count(o) == m, ('shot', i, count(o), 'frames, wanted', m)
    with ThreadPoolExecutor(3) as ex: list(ex.map(shot, range(lo, hi)))
    (w / 'v.txt').write_text(''.join(f"file '{i:03d}.mp4'\n" for i in range(lo, hi)))
    o = PACK / f'part{k}.mp4'; end = f',fade=t=out:st={frames / FPS - FADE:.3f}:d={FADE}' if k == n - 1 else ''
    run(['ffmpeg', '-v', 'error', '-y', '-f', 'concat', '-safe', 0, '-i', w / 'v.txt', '-an', '-vf', f"pad=1920:1080:0:0:black,setpts=PTS+{t0}/TB,subtitles={w / 'subs.ass'}:fontsdir={FONTS},setpts=PTS-{t0}/TB{end}",
         '-c:v', 'libx264', '-preset', 'faster', '-crf', 19, '-pix_fmt', 'yuv420p', '-video_track_timescale', 15360, o])
    assert count(o) == frames, ('part', k, count(o), 'frames, wanted', frames)
    (PACK / f'part{k}.txt').write_text(signature(p, k, n)); shutil.rmtree(w); print('part', k, frames, 'frames')

def stale(p): return [k for k in range(N) if not (PACK / f'part{k}.mp4').exists() or not (PACK / f'part{k}.txt').exists() or (PACK / f'part{k}.txt').read_text() != signature(p, k, N)]

def join():
    p = json.loads((PACK / 'plan.json').read_text()); w = PACK / 'work'; w.mkdir(exist_ok=True)
    assert not stale(p), ('these parts are missing or old, run fix or render', stale(p))
    total = p['frames'] * SR // FPS; mix = array.array('f', bytes(4 * total))   # one full-length track, so nothing can drift
    def add(path, start, flt):
        a = array.array('f', subprocess.run(['ffmpeg', '-v', 'error', '-i', str(path), '-af', flt, '-f', 'f32le', '-ac', '1', '-ar', str(SR), '-'], capture_output=True, check=True).stdout)
        o = start * SR // FPS
        for j in range(min(len(a), total - o)): mix[o + j] += a[j]
    for s, f in p['speech']: add(PACK / f, s, f'atempo={TEMPO},loudnorm=I=-17:TP=-2:LRA=7')
    for j, (s, n, *_) in enumerate(p['sounds']): add(PACK / f'q{j:03d}.wav', s, f'loudnorm=I=-18:TP=-2:LRA=7,afade=t=in:d=0.05,afade=t=out:st={max(0, n / FPS - .12):.2f}:d=0.12')
    for i, (s, n, _) in enumerate(p['shots']):
        if (PACK / f'b{i:03d}.wav').exists(): add(PACK / f'b{i:03d}.wav', s, f'loudnorm=I=-31:TP=-9:LRA=7,afade=t=in:d=0.05,afade=t=out:st={max(0, n / FPS - .25):.2f}:d=0.25')
    (w / 'mix.f32').write_bytes(mix.tobytes()); (w / 'p.txt').write_text(''.join(f"file '{PACK / f'part{k}.mp4'}'\n" for k in range(N)))
    run(['ffmpeg', '-v', 'error', '-y', '-f', 'concat', '-safe', 0, '-i', w / 'p.txt', '-f', 'f32le', '-ar', SR, '-ac', 1, '-i', w / 'mix.f32', '-map', '0:v', '-map', '1:a',
         '-c:v', 'copy', '-af', f'alimiter=limit=0.89:level=0,afade=t=out:st={p["frames"] / FPS - FADE:.3f}:d={FADE},pan=stereo|c0=c0|c1=c0', '-c:a', 'aac', '-b:a', '192k', '-movflags', '+faststart', OUT])
    shutil.rmtree(w); check()

def check():
    p = json.loads((PACK / 'plan.json').read_text()); _d.clear(); d = PACK / 'check'; shutil.rmtree(d, ignore_errors=True); d.mkdir()
    assert count(OUT) == p['frames'], (count(OUT), 'frames, wanted', p['frames']); assert abs(dur(OUT) - p['frames'] / FPS) < .15, dur(OUT)
    e = subprocess.run(['ffmpeg', '-nostats', '-i', str(OUT), '-vf', 'fps=5,scale=320:-2,blackdetect=d=0.4:pix_th=0.05', '-af', 'silencedetect=n=-45dB:d=2,ebur128=peak=true', '-f', 'null', '-'], capture_output=True, text=True).stderr
    level = float(re.findall(r'I: +(-?[\d.]+) LUFS', e)[-1]); peak = float(re.findall(r'Peak: +(-?[\d.]+) dBFS', e)[-1])
    quiet = [float(x) for x in re.findall(r'silence_start: ([\d.]+)', e) if float(x) < p['frames'] / FPS - 4]; black = [x for x in re.findall(r'black_start:([\d.]+)', e) if float(x) < p['frames'] / FPS - FADE]
    run(['ffmpeg', '-v', 'error', '-y', '-i', OUT, '-vf', 'fps=1/8,scale=384:-2,' + LABEL.format('%{pts\\:hms}', 18) + ',tile=6x9', '-q:v', 3, d / '%d.jpg'])
    ok = -17 < level < -13 and peak < -.5 and not quiet and not black
    print('GOOD' if ok else 'PROBLEM', OUT, f'{dur(OUT) / 60:.2f} min, {p["frames"]} frames, loudness {level}, peak {peak}, silent at {quiet}, black at {black}'); print(*sorted(d.glob('*.jpg')), sep='\n')
    if not ok: sys.exit(1)

def fix():
    p = pack(); s = stale(p); print('changed parts:', s)
    if len(s) > 4: sys.exit('More than 4 parts changed (a new sentence length moves everything after it): run render instead.')
    for k in s: part(k)
    join()


def render():
    p = pack(); gh = lambda *a: run(['gh', *a, '-R', REPO]); tar, repo, me = PACK / 'pack.tar', Path.home() / '.cache/fframes-render-test', Path(__file__).resolve()
    if TAG in gh('release', 'list', '--json', 'name', '-q', '.[].name').split(): sys.exit(f'A {TAG} release exists: another render is running, or one failed. If none is running: gh release delete {TAG} -y -R {REPO}')
    if not repo.exists(): run(['gh', 'repo', 'clone', REPO, repo])
    git = lambda *a: run(['git', '-C', repo, *a]); git('pull', '-q', '--ff-only')
    shutil.copy(me, repo / 'crime/episode.py'); shutil.copy(me.with_name('episode.yml'), repo / '.github/workflows/episode.yml')
    if git('status', '--porcelain', 'crime/episode.py', '.github/workflows/episode.yml'): git('add', 'crime/episode.py', '.github/workflows/episode.yml'); git('commit', '-qm', 'episode renderer [skip ci]'); git('push', '-q')
    names = ['plan.json', *(f.name for f in PACK.iterdir() if re.fullmatch(r's\d+\.(png|mp4)|[bq]\d+\.wav', f.name)), *(w for _, w in p['speech'])]
    run(['tar', 'cf', tar, '-C', PACK, *names]); print(f'uploading {tar.stat().st_size / 1e6:.0f} MB', flush=True)
    last = lambda: json.loads(gh('run', 'list', '-w', 'episode.yml', '-L', '1', '--json', 'databaseId,status,conclusion') or '[]')
    gh('release', 'create', TAG, '--draft', '-t', TAG, '-n', ''); gh('release', 'upload', TAG, str(tar), '--clobber'); tar.unlink()
    old = [x['databaseId'] for x in last()]; gh('workflow', 'run', 'episode.yml', '--ref', 'main')
    while not (r := last()) or r[0]['databaseId'] in old: time.sleep(5)
    i = str(r[0]['databaseId']); print(f'rendering: https://github.com/{REPO}/actions/runs/{i}', flush=True)
    for again in (True, True, False):   # a machine sometimes starts without ffmpeg: run only the failed parts again
        while (r := json.loads(gh('run', 'view', i, '--json', 'status,conclusion')))['status'] != 'completed': time.sleep(15)
        if r['conclusion'] == 'success': break
        if again: print('a part failed, running it again', flush=True); gh('run', 'rerun', i, '--failed'); time.sleep(20)
    else: sys.exit(f'RENDER FAILED. Reason: gh run view {i} --log-failed -R {REPO}\nThen: gh release delete {TAG} -y -R {REPO}')
    for a in json.loads(gh('release', 'view', TAG, '--json', 'assets', '-q', '.assets')):
        if a['name'] == tar.name: continue
        f = PACK / a['name']; f.unlink(missing_ok=True)
        for _ in range(6):   # the line drops now and then; a cut-off part shows only in its size
            subprocess.run(['gh', 'release', 'download', TAG, '-p', a['name'], '-D', str(PACK), '--clobber', '-R', REPO])
            if f.exists() and f.stat().st_size == a['size']: break
        else: sys.exit(f'download of {f.name} keeps failing. The parts stay in the {TAG} release.')
    gh('release', 'delete', TAG, '-y'); print('uploaded clips deleted', flush=True); join()


if __name__ == '__main__':
    if len(sys.argv) < 3: sys.exit(__doc__)
    cmds = {f.__name__: f for f in (lines, cuts, look, plan, pack, sheet, render, fix, check, part, join)}
    if sys.argv[2] not in cmds: sys.exit(__doc__)
    try: cmds[sys.argv[2]](*sys.argv[3:])
    except AssertionError as e: sys.exit(f'PROBLEM: {e}')
