"""usage: qa.py DIR PART PARTS   DIR has lines.json and <id>.<ext> takes; writes DIR/qa_PART.json. Prints no text: logs are public."""
import difflib, json, re, sys
from pathlib import Path
import numpy as np, soundfile as sf, soxr
from faster_whisper import WhisperModel
d, part, parts = Path(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3])
files = sorted(d.glob('t*/*.flac')); files = files[len(files)*part//parts:len(files)*(part+1)//parts]
L = {x['id']: x for x in json.load(open(d/'lines.json'))}
n = lambda t: re.sub(r'[^\w\s]', ' ', t.lower()).split()
m = WhisperModel('medium', device='cpu', compute_type='int8'); R = {}
for f in files:
    a, sr = sf.read(f, dtype='float32'); a = soxr.resample(a, sr, 16000)
    s, _ = m.transcribe(np.concatenate([a, np.zeros(8000, 'float32')]), language='vi', beam_size=5, condition_on_previous_text=False)
    h = ' '.join(q.text.strip() for q in s); x = L[f.stem]
    r = max(difflib.SequenceMatcher(None, n(x[k]), n(h)).ratio() for k in ('say', 'caption'))
    R[f'{f.parent.name}/{f.stem}'] = dict(sim=round(r, 3), dur=round(len(a)/16000, 2), heard=h)
json.dump(R, open(d/f'qa_{part}.json', 'w'), ensure_ascii=False); print(len(R), 'takes')
