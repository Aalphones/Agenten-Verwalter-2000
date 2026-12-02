"""Basis für den Vergleich: eine Kennzahlen-Zeile je Verwalter-Session mit Verlauf.

  python -I basis.py <datenbank-kopie> <ausgabe.json>
Gibt je Session eine Fortschrittszeile [n/gesamt] aus.
"""
import glob, json, os, sqlite3, sys, time, collections
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import beleg  # noqa: E402

db, out = sys.argv[1], sys.argv[2]
c = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
rows = c.execute("""
  select s.id, s.created_at, s.model, 'claude', p.name, st.stage
  from sessions s left join projects p on p.id = s.project_id
  left join implementation_stations st on st.session_id = s.id
""").fetchall()
paths = {os.path.basename(f)[:-6]: f for f in glob.glob(os.path.expanduser(r"~\.claude\projects\*\*.jsonl"))}
todo = [r for r in rows if r[0] in paths]
res = []
t0 = time.time()
for i, (sid, created, model, mode, project, stage) in enumerate(todo):
    print(f"[{i + 1}/{len(todo)}] {sid[:8]}", flush=True)
    try:
        calls, blocks, factor, comps, f0, f1 = beleg.parse(paths[sid])
        if not calls:
            continue
        rewrites, orphan = beleg.attribute(calls, blocks)
        total_units = sum(beleg.units(x) for x in calls)
        usd = sum(beleg.units(x) * (factor.get(x["model"]) or beleg.fallback(x["model"])) for x in calls)
        k = usd / total_units if total_units else 0
        themes = collections.Counter()
        for b in blocks:
            themes[b.group] += b.cost * k
        themes["Cache neu geschrieben"] += sum(r["units"] for r in rewrites) * k
        skills = collections.defaultdict(list)
        for b in blocks:
            if b.label == "SKILL.md" and b.sub.startswith("Skill "):
                skills[b.sub[6:]].append([calls[min(b.at, len(calls) - 1)]["ts"], b.chars])
        base = {}
        for b in blocks:
            if b.base:
                key = b.sub if b.sub != "Anweisungen" else "Anweisungen:" + b.label
                base[key] = base.get(key, 0) + b.chars
        models = collections.Counter()
        for x in calls:
            models[x["model"]] += beleg.units(x)
        main_model = models.most_common(1)[0][0]
        res.append(dict(id=sid, at=calls[0]["ts"], stage=stage or "Session", project=project or "",
                        model=main_model.replace("claude-", ""), mode=mode, calls=len(calls), usd=round(usd, 4),
                        start=calls[0]["ctx"], peak=max(x["ctx"] for x in calls),
                        baseTok=round(sum(b.tokens for b in blocks if b.base)),
                        compactions=len(comps), rewrites=len(rewrites),
                        themes={kk: round(v, 4) for kk, v in themes.items() if v > 0},
                        skills=dict(skills), baseChars=base))
    except Exception as e:  # ein kaputter Verlauf bricht den Lauf nicht ab
        print(f"  Fehler {sid[:8]}: {e}", flush=True)
json.dump(res, open(out, "w", encoding="utf-8"), ensure_ascii=False)
print(f"fertig: {len(res)} Sessions in {time.time() - t0:.0f} s", flush=True)
