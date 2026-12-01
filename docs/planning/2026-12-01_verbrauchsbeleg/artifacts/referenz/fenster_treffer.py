import json, os, sys, glob, collections, re

root = os.path.expanduser('~/.claude/projects')
files = glob.glob(os.path.join(root, '**', '*.jsonl'), recursive=True)
hits = []
samples = collections.Counter()
for i, path in enumerate(files):
    if i % 200 == 0:
        print(f'[{i}/{len(files)}] lese Protokolle', flush=True)
    try:
        with open(path, encoding='utf-8', errors='replace') as fh:
            for line in fh:
                if 'limit' not in line:
                    continue
                try:
                    rec = json.loads(line)
                except Exception:
                    continue
                if rec.get('type') != 'assistant':
                    continue
                if not (rec.get('isApiErrorMessage') or rec.get('error')):
                    continue
                msg = rec.get('message') or {}
                text = ''
                for c in msg.get('content') or []:
                    if isinstance(c, dict) and c.get('type') == 'text':
                        text += c.get('text', '')
                if 'limit' not in text.lower():
                    continue
                hits.append((rec.get('timestamp'), text[:120], path))
                samples[re.sub(r'\d', '#', text[:80])] += 1
    except OSError:
        pass
print('Treffer:', len(hits))
for k, v in samples.most_common(10):
    print(v, '|', k)
by_month = collections.Counter((t or '')[:7] for t, _, _ in hits)
print(sorted(by_month.items()))
json.dump(hits, open(os.path.join(os.path.dirname(__file__), 'hits.json'), 'w'))
