"""Was schleppen die Agenten mit? Ordnet geladene Regel-Inhalte (Skills, Topics, Konventionen,
Pläne, STATE) den Kosten zu: Größe x (1.25 Schreiben + 0.1 x Aufrufe danach) x Modellgewicht."""
import json, glob, os, re, collections

root = os.path.expanduser('~/.claude/projects')
files = [f for f in glob.glob(os.path.join(root, '*verwalter*', '*.jsonl')) if os.path.getmtime(f) > 1764100000]
W = {'opus': 5.0, 'sonnet': 3.0, 'haiku': 1.0, 'fable': 5.0}
CPT = 3.3  # Zeichen je Token, kalibriert an CLAUDE.md (26 128 Zeichen = 7,9k Tokens)

def bucket(path):
    p = path.replace('\\', '/').lower()
    m = re.search(r'/skills/([^/]+)/(.*)', p)
    if m:
        return f'skill-datei {m.group(1)}/{m.group(2)}'
    m = re.search(r'knowledge/(topics|denkmodelle)/([^/]+)', p)
    if m:
        return f'topic {m.group(2)}'
    if '/knowledge/' in p:
        return 'vault sonstiges'
    if '/docs/conventions/' in p:
        return 'konvention ' + p.split('/docs/conventions/')[1]
    if p.endswith('agents.md'): return 'AGENTS.md (nachgelesen)'
    if p.endswith('state.md'): return 'STATE.md'
    if '/docs/planning/' in p or '/docs/archive/' in p: return 'plan-dateien'
    if '/memory/' in p: return 'memory-dateien'
    if re.search(r'\.(png|jpe?g|webp|gif)$', p): return 'BILDER'
    if p.endswith('.pdf'): return 'PDF'
    return None

cost = collections.Counter(); loads = collections.Counter(); size = collections.Counter()
other_read = 0.0; total = 0.0
for i, path in enumerate(files):
    if i % 200 == 0:
        print(f'[{i}/{len(files)}] lese', flush=True)
    events = []  # ('call', w) | ('load', key, tokens)
    pending = {}  # tool_use_id -> key
    skill_next = None
    seen = set()
    with open(path, encoding='utf-8', errors='replace') as fh:
        for line in fh:
            try: r = json.loads(line)
            except Exception: continue
            msg = r.get('message') or {}
            if r.get('type') == 'assistant':
                u = msg.get('usage'); m = (msg.get('model') or '').lower()
                fam = next((k for k in W if k in m), None)
                key = (msg.get('id'), r.get('requestId'))
                if u and fam and key not in seen:
                    seen.add(key)
                    t = W[fam] * ((u.get('input_tokens') or 0) + 1.25 * (u.get('cache_creation_input_tokens') or 0)
                                  + 0.1 * (u.get('cache_read_input_tokens') or 0) + 5 * (u.get('output_tokens') or 0))
                    events.append(('call', W[fam], t))
                for c in msg.get('content') or []:
                    if not isinstance(c, dict) or c.get('type') != 'tool_use': continue
                    inp = c.get('input') or {}
                    if c.get('name') == 'Skill':
                        skill_next = 'skill ' + str(inp.get('skill'))
                    elif c.get('name') == 'Read' and inp.get('file_path'):
                        b = bucket(inp['file_path'])
                        pending[c.get('id')] = b or '_andere'
            elif r.get('type') == 'user':
                content = msg.get('content')
                if r.get('isMeta') and skill_next:
                    s = content if isinstance(content, str) else ''.join(x.get('text', '') for x in content if isinstance(x, dict))
                    events.append(('load', skill_next, len(s) / CPT)); skill_next = None
                    continue
                if isinstance(content, list):
                    for c in content:
                        if isinstance(c, dict) and c.get('type') == 'tool_result' and c.get('tool_use_id') in pending:
                            k = pending.pop(c['tool_use_id'])
                            body = c.get('content')
                            if isinstance(body, list):
                                n = sum(len(x.get('text', '')) for x in body if isinstance(x, dict)) / CPT
                                n += sum(1600 for x in body if isinstance(x, dict) and x.get('type') == 'image')
                            else:
                                n = len(str(body or '')) / CPT
                            events.append(('load', k, n))
    # Zuordnung: jede Ladung kostet beim Schreiben und bei jedem späteren Aufruf
    calls_after = 0; wsum = None
    rev = []
    for ev in reversed(events):
        if ev[0] == 'call':
            calls_after += 1; w = ev[1]; total += ev[2]
        else:
            rev.append((ev[1], ev[2], calls_after, w if calls_after else 5.0))
    for k, n, after, w in rev:
        c = n * w * (1.25 + 0.1 * after)
        if k == '_andere':
            other_read += c; continue
        cost[k] += c; loads[k] += 1; size[k] = max(size[k], n)

print(f'Gesamt Mio Einheiten: {total/1e6:.0f}; andere Datei-Lesungen (Code usw.): {other_read/total:.1%}')
agg = collections.Counter()
for k, v in cost.items():
    agg[k.split(' ')[0] if not k.startswith('skill ') else 'skill (Aufruf)'] += v
print('Nach Art:', {k: f'{v/total:.1%}' for k, v in agg.most_common()})
print('\nTop 40 Einzelposten | Anteil am Gesamtverbrauch | Ladungen | Größe k Tokens')
for k, v in cost.most_common(40):
    print(f'{v/total:6.2%} | {loads[k]:5d} | {size[k]/1000:5.1f} | {k}')
