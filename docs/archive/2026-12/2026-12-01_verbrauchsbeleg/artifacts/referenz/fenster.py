import json, os, glob, re, collections
from datetime import datetime, timedelta, timezone
from zoneinfo import ZoneInfo

here = os.path.dirname(os.path.abspath(__file__))
berlin = ZoneInfo('Europe/Berlin')
root = os.path.expanduser('~/.claude/projects')
files = glob.glob(os.path.join(root, '**', '*.jsonl'), recursive=True)
MODEL_W = {'opus': 5.0, 'sonnet': 3.0, 'haiku': 1.0, 'fable': 5.0}

def family(m):
    m = (m or '').lower()
    for k in MODEL_W:
        if k in m:
            return k
    return None

seen = set()
msgs = []  # (ts, family, units)
mtimes = []
for i, path in enumerate(files):
    if i % 200 == 0:
        print(f'[{i}/{len(files)}] lese Verbrauch', flush=True)
    mtimes.append(os.path.getmtime(path))
    with open(path, encoding='utf-8', errors='replace') as fh:
        for line in fh:
            if '"usage"' not in line:
                continue
            try:
                rec = json.loads(line)
            except Exception:
                continue
            if rec.get('type') != 'assistant':
                continue
            msg = rec.get('message') or {}
            u = msg.get('usage')
            fam = family(msg.get('model'))
            if not u or not fam:
                continue
            key = (msg.get('id'), rec.get('requestId'))
            if key in seen:
                continue
            seen.add(key)
            cc = u.get('cache_creation') or {}
            c1h = cc.get('ephemeral_1h_input_tokens', 0) or 0
            c5m = (u.get('cache_creation_input_tokens', 0) or 0) - c1h
            tok = (u.get('input_tokens', 0) or 0) + 1.25 * c5m + 2.0 * c1h \
                + 0.1 * (u.get('cache_read_input_tokens', 0) or 0) + 5.0 * (u.get('output_tokens', 0) or 0)
            ts = datetime.fromisoformat(rec['timestamp'].replace('Z', '+00:00'))
            msgs.append((ts, fam, tok))
msgs.sort()
print('Nachrichten:', len(msgs), 'aeltestes Protokoll:', datetime.fromtimestamp(min(mtimes)).date(), 'erste Nachricht:', msgs[0][0].date())

hits = json.load(open(os.path.join(here, 'hits.json')))
windows = {}
for ts, text, _ in hits:
    hit = datetime.fromisoformat(ts.replace('Z', '+00:00'))
    m = re.search(r'resets (\d{1,2})(?::(\d{2}))?(am|pm)', text)
    if not m:
        continue
    h = int(m.group(1)) % 12 + (12 if m.group(3) == 'pm' else 0)
    local = hit.astimezone(berlin)
    reset = local.replace(hour=h, minute=int(m.group(2) or 0), second=0, microsecond=0)
    if reset < local:
        reset += timedelta(days=1)
    windows.setdefault(reset, hit)
    windows[reset] = min(windows[reset], hit)

print('\nFenster (Reset Berlin) | erster Treffer | Einheiten bis Treffer (Mio, gewichtet) | Opus-Anteil | Stunden bis Limit')
for reset in sorted(windows):
    hit = windows[reset]
    start = reset - timedelta(hours=5)
    sel = [(t, f, u) for t, f, u in msgs if start.astimezone(timezone.utc) <= t <= hit]
    total = sum(u * MODEL_W[f] for _, f, u in sel)
    opus = sum(u * MODEL_W[f] for _, f, u in sel if f in ('opus', 'fable'))
    first = sel[0][0] if sel else hit
    hours = (hit - first).total_seconds() / 3600
    print(f'{reset:%Y-%m-%d %H:%M} | {hit.astimezone(berlin):%H:%M} | {total/1e6:7.1f} | {opus/max(total,1):4.0%} | {hours:4.1f}')

daily = collections.defaultdict(float)
for t, f, u in msgs:
    daily[t.astimezone(berlin).strftime('%Y-%m-%d')] += u * MODEL_W[f]
print('\nTagesverbrauch (Mio Einheiten):')
for d in sorted(daily):
    print(d, f'{daily[d]/1e6:7.1f}')
