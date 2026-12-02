"""Referenz: automatische Marken und Wirkung aus den Kennzahlen aller Sessions (Ausgabe von basis.py).

  python -I marken.py <basis.json>
Druckt die automatischen Marken im Format von marken.txt.
"""
import collections
import json
import statistics as st
import sys

CHARS_PER_TOKEN = 3.6


def day_medians(points):
    days = collections.defaultdict(list)
    for ts, value in points:
        days[ts[:10]].append(value)
    return sorted((day, st.median(values), len(values)) for day, values in days.items())


def markers(points, threshold=0.10, hold=2, min_fraction=0.3):
    """Niveauwechsel: Tagesmedian weicht mehr als `threshold` vom bisherigen Niveau ab und die
    `hold` folgenden Tage mit Daten bleiben innerhalb von `threshold` um den neuen Wert."""
    if not points:
        return []
    overall = st.median(v for _, v in points)
    kept = [(t, v) for t, v in points if v >= min_fraction * overall]
    days = day_medians(kept)
    out = []
    level = days[0][1] if days else 0
    for i in range(1, len(days)):
        value = days[i][1]
        if level and abs(value - level) / level > threshold:
            following = days[i + 1:i + 1 + hold]
            if len(following) == hold and all(abs(x[1] - value) / value <= threshold for x in following):
                out.append((days[i][0], round(level / CHARS_PER_TOKEN), round(value / CHARS_PER_TOKEN)))
                level = value
    return out


def all_markers(rows, top_skills=12):
    loads = collections.defaultdict(list)
    for r in rows:
        for skill, entries in r["skills"].items():
            loads[skill] += [(ts, chars) for ts, chars in entries]
    found = []
    for skill, entries in sorted(loads.items(), key=lambda x: -len(x[1]))[:top_skills]:
        for day, before, after in markers(entries):
            found.append((day, f"Skill {skill}", before, after))
    for kind in ("station", "session"):
        subset = [r for r in rows if (r["stage"] != "Session") == (kind == "station")]
        for key, label in (("Skill-Liste", "Skill-Liste"), ("Anweisungen:CLAUDE.md", "CLAUDE.md"), ("Systemwerkzeuge", "Systemwerkzeuge")):
            series = [(r["at"], r["baseChars"].get(key, 0)) for r in subset if r["baseChars"].get(key)]
            for day, before, after in markers(series, threshold=0.08):
                found.append((day, f"{label} ({'Stationen' if kind == 'station' else 'Sessions'})", before, after))
    return sorted(found)


def effect(rows, mark_day, metric, days=7, minimum=3):
    """Median nachher gegen vorher in je `days` Tagen; None bei weniger als `minimum` Sessions je Seite."""
    import datetime as dt
    d = dt.date.fromisoformat(mark_day)
    lo, hi = (d - dt.timedelta(days=days)).isoformat(), (d + dt.timedelta(days=days)).isoformat()
    before = [metric(r) for r in rows if lo <= r["at"][:10] < mark_day]
    after = [metric(r) for r in rows if mark_day <= r["at"][:10] < hi]
    if len(before) < minimum or len(after) < minimum:
        return None
    return st.median(after) / st.median(before) - 1


if __name__ == "__main__":
    data = [r for r in json.load(open(sys.argv[1], encoding="utf-8")) if r["at"]]
    for day, label, before, after in all_markers(data):
        print(f"{day} | {label} | {before} -> {after}")
