"""Referenz-Rechnung Verbrauchsbeleg: liest ein Transkript der Claude-Kommandozeile und ordnet
jeden Anteil der Kosten einem Block zu (Grundlast, Werkzeug-Ergebnis, eigene Ausgabe, ...).

  python -I beleg.py session <transkript.jsonl> <ausgabe.json>
  python -I beleg.py station <transkript.jsonl>          -> eine Zeile JSON (Kopfzahlen)

Gewichte je Token (Preisrelation der API): Eingabe 1, Cache schreiben 1 h 2, 5 min 1.25,
Cache lesen 0.1, Ausgabe 5. Dollar je Gewichts-Token je Modell aus dem letzten `cost-state`.
"""
import json, os, re, sys, glob, collections, datetime

W_IN, W_1H, W_5M, W_READ, W_OUT = 1.0, 2.0, 1.25, 0.1, 5.0
CHARS_PER_TOKEN = 3.6
REWRITE_MIN = 2000  # Tokens: kleinere Abweichungen sind Schätzrauschen, kein Neu-Schreiben


def weighted(u):
    cc = u.get("cache_creation") or {}
    w1h = cc.get("ephemeral_1h_input_tokens", 0)
    w5m = cc.get("ephemeral_5m_input_tokens", 0)
    other = max(u.get("cache_creation_input_tokens", 0) - w1h - w5m, 0)
    return dict(inp=u.get("input_tokens", 0), w1h=w1h + other, w5m=w5m,
                read=u.get("cache_read_input_tokens", 0), out=u.get("output_tokens", 0),
                think=(u.get("output_tokens_details") or {}).get("thinking_tokens", 0))


def units(c):
    return c["inp"] * W_IN + c["w1h"] * W_1H + c["w5m"] * W_5M + c["read"] * W_READ + c["out"] * W_OUT


def fname(p):
    return re.split(r"[\\/]", str(p).rstrip("\\/"))[-1] or str(p)


def is_rule_path(p):
    q = str(p).lower().replace("\\", "/")
    return ("/.claude/" in q or "/u104_agents/" in q or q.endswith(("/agents.md", "/claude.md"))
            or "/docs/conventions/" in q)


def skill_of_path(p):
    m = re.search(r"[\\/]skills[\\/]([^\\/]+)[\\/]", str(p))
    return m.group(1) if m else None


IMG_EXT = (".png", ".jpg", ".jpeg", ".gif", ".webp")


T_RULES = "Anweisungen & Skills"
T_SHOTS = "Screenshots & Bilder"
T_READ = "Code lesen & suchen"
T_WRITE = "Dateien schreiben"
T_CMD = "Befehle"
T_TALK = "Gespräch"
T_THINK = "Denken"
T_SYS = "Hinweise des Systems"
MANAGER_READ = ("get_", "list_", "search", "read_", "my_", "check_", "aggregate_")
REPORT_SUB = {"report_note": "Notizen", "report_figure": "Schaubilder", "report_screen": "Bildschirme"}


def ref_of(inp):
    for k in ("ref", "item", "work_item", "id", "page", "title", "project", "query", "name", "skill"):
        if inp.get(k):
            return str(inp[k])[:40]
    return ""


def classify_tool(name, inp, has_img=False):
    """Thema eines Werkzeug-Aufrufs; Aufruf (Argumente) und Ergebnis bekommen dasselbe.
    -> (thema, untergruppe, label, detail)"""
    if name == "Read":
        p = inp.get("file_path", "")
        sk = skill_of_path(p)
        if sk:
            return T_RULES, "Skill " + sk, fname(p), p
        if has_img or str(p).lower().endswith(IMG_EXT):
            return T_SHOTS, "Bild gelesen", fname(p), p
        if is_rule_path(p):
            return T_RULES, "Anweisungen nachgelesen", fname(p), p
        return T_READ, "PDF gelesen" if str(p).lower().endswith(".pdf") else "Datei gelesen", fname(p), p
    if name.startswith("mcp__"):
        parts = name.split("__")
        server, tool = parts[1], (parts[2] if len(parts) > 2 else name)
        if has_img:
            return T_SHOTS, "Screenshot · " + server, tool, ""
        if server == "manager":
            if tool in ("use_skill", "get_help"):
                return "Manager", "Anleitungen (use_skill)", ref_of(inp) or tool, tool
            if tool.startswith(MANAGER_READ):
                return "Manager", "Tickets & Wiki lesen", tool, ref_of(inp)
            return "Manager", "Pflegen (Kommentar, Zeit, Status)", tool, ref_of(inp)
        if server == "verwalter":
            if tool in REPORT_SUB:
                return "Review-Bericht", REPORT_SUB[tool], tool, ""
            if tool.startswith("implementation_"):
                return "Umsetzung & Stationen", tool, tool, ""
            if tool.startswith("vault_"):
                return T_RULES, "Bibliothek (vault)", ref_of(inp) or tool, tool
            return "Verwalter", tool, tool, ""
        return "MCP · " + server, tool, tool, ref_of(inp)
    if has_img:
        return T_SHOTS, "Screenshot · " + name, name, ""
    if name in ("Bash", "PowerShell"):
        cmd = str(inp.get("command", "")).replace("\n", " ")
        low = cmd.lower()
        sub = ("Git" if re.search(r"(^|[;&|\s])git\s", low)
               else "Prüfkette & Tests" if re.search(r"check\.ps1|pnpm (check|test|lint)|cargo (test|clippy|check|build)|pytest|gradle|npm (run )?test|vitest", low)
               else "Proben & Skripte" if re.search(r"probe|\.py\b|python", low)
               else "Sonstige Befehle")
        return T_CMD, sub, inp.get("description") or cmd[:60], cmd[:200]
    if name in ("Grep", "Glob"):
        return T_READ, "Suche", str(inp.get("pattern", ""))[:60], str(inp.get("path", ""))
    if name == "Agent":
        return "Unteragenten", "Auftrag und Ergebnis", inp.get("description", "Unteragent"), inp.get("subagent_type", "")
    if name == "Skill":
        return T_RULES, "Skill " + str(inp.get("skill", "?")), "Aufruf", ""
    if name in ("WebFetch", "WebSearch"):
        return "Web", name, str(inp.get("url") or inp.get("query", ""))[:60], ""
    if name in ("Edit", "Write", "NotebookEdit", "MultiEdit"):
        return T_WRITE, name, fname(inp.get("file_path", "")), inp.get("file_path", "")
    if name == "AskUserQuestion":
        return T_TALK, "Rückfragen", "AskUserQuestion", ""
    if name in ("ToolSearch",):
        return T_SYS, "Werkzeuge nachladen", name, ""
    return "Sonstige Werkzeuge", name, name, json.dumps(inp, ensure_ascii=False)[:120]


ATTACH_SUB = {
    "skill_listing": "Skill-Liste", "mcp_instructions_delta": "MCP-Anweisungen",
    "output_style": "Ausgabestil", "output_style_instructions": "Ausgabestil",
    "deferred_tools_record": "Werkzeug-Listen", "deferred_tools_delta": "Werkzeug-Listen",
    "agent_listing_delta": "Werkzeug-Listen",
}


class Block:
    __slots__ = ("group", "sub", "label", "detail", "chars", "tokens", "img", "think",
                 "at", "epoch", "base", "cost", "write", "read", "out")

    def __init__(self, group, sub, label, detail="", chars=0, img=False, base=False, think=0):
        self.group, self.sub, self.label, self.detail = group, sub, label, detail
        self.chars, self.img, self.base, self.think = chars, img, base, think
        self.tokens = 0.0
        self.at = self.epoch = 0
        self.cost = self.write = self.read = self.out = 0.0


def parse(path):
    calls, blocks, pending = [], [], []
    tool_uses = {}
    by_id = {}          # message.id -> index in calls
    epoch = 0
    shape_done = False
    factor = {}         # Modell -> Dollar je Gewichts-Token
    compactions = []
    last_ts = None
    first_ts = None
    pending_skill = None

    def add(b):
        pending.append(b)

    for line in open(path, encoding="utf-8", errors="ignore"):
        try:
            e = json.loads(line)
        except ValueError:
            continue
        t = e.get("type")
        ts = e.get("timestamp")
        if ts and first_ts is None:
            first_ts = ts
        if t == "api-request-shape" and not shape_done:
            shape_done = True
            s = e.get("shape") or {}
            for k, blk in enumerate(s.get("system") or []):
                txt = blk.get("text", "")
                add(Block("Grundlast", "Systemprompt", f"Teil {k + 1}", txt[:80], len(txt), base=True))
            for tool in s.get("tools") or []:
                n = tool.get("name", "?")
                size = len(json.dumps(tool, ensure_ascii=False))
                if n.startswith("mcp__"):
                    parts = n.split("__")
                    add(Block("Grundlast", "MCP-Werkzeuge", f"{parts[1]} · {parts[2] if len(parts) > 2 else n}", n, size, base=True))
                else:
                    add(Block("Grundlast", "Systemwerkzeuge", n, "", size, base=True))
            continue
        if t == "cost-state":
            for model, mu in (e.get("modelUsage") or {}).items():
                wt = (mu.get("inputTokens", 0) * W_IN + mu.get("cacheCreationEphemeral1hInputTokens", 0) * W_1H
                      + mu.get("cacheCreationEphemeral5mInputTokens", 0) * W_5M
                      + mu.get("cacheReadInputTokens", 0) * W_READ + mu.get("outputTokens", 0) * W_OUT)
                if wt > 0 and mu.get("costUSD"):
                    factor[model] = mu["costUSD"] / wt
            continue
        if t == "system" and e.get("subtype") == "compact_boundary":
            meta = e.get("compactMetadata") or e.get("compact_metadata") or {}
            compactions.append(dict(atCall=len(calls), pre=meta.get("preTokens") or meta.get("pre_tokens"),
                                    trigger=meta.get("trigger")))
            epoch += 1
            pending = [b for b in pending if b.base]
            continue
        m = e.get("message") or {}
        if t == "attachment":
            a = e.get("attachment") or {}
            at = a.get("type", "?")
            before_first = not calls
            grp = "Grundlast" if before_first else T_SYS
            if at in ("instructions", "nested_memory"):
                for f in a.get("files") or [a]:
                    p = f.get("path", "?")
                    add(Block("Grundlast" if before_first else T_RULES,
                              "Anweisungen" if before_first else "Anweisungen nachgeladen",
                              fname(p), p, len(f.get("content", "")), base=before_first))
            elif at == "mcp_instructions_delta":
                for name, blk in zip(a.get("addedNames") or [], a.get("addedBlocks") or []):
                    add(Block(grp, "MCP-Anweisungen", name, "", len(blk), base=before_first))
            else:
                add(Block(grp, ATTACH_SUB.get(at, at) if before_first else at, at, "",
                          len(json.dumps(a, ensure_ascii=False)), base=before_first))
            continue
        if t == "assistant" and m.get("model") == "<synthetic>":
            continue  # Fehler- oder Abbruchmeldung der Kommandozeile, kein Aufruf an die API
        if t == "assistant":
            mid = m.get("id")
            u = weighted(m.get("usage") or {})
            if mid in by_id:
                c = calls[by_id[mid]]
                if u["out"] > c["out"]:
                    c.update({k: u[k] for k in ("out", "think")})
            else:
                ctx = u["inp"] + u["w1h"] + u["w5m"] + u["read"]
                gap = None
                if last_ts and ts:
                    gap = (datetime.datetime.fromisoformat(ts.replace("Z", "+00:00"))
                           - datetime.datetime.fromisoformat(last_ts.replace("Z", "+00:00"))).total_seconds() / 60
                for b in pending:
                    b.at, b.epoch = len(calls), epoch
                blocks.extend(pending)
                pending = []
                by_id[mid] = len(calls)
                calls.append(dict(i=len(calls), ts=ts, model=m.get("model", "?"), ctx=ctx, epoch=epoch,
                                  gap=gap, sidechain=e.get("isSidechain", False), **u))
            last_ts = ts or last_ts
            ci = by_id[mid]
            for blk in m.get("content") or []:
                bt = blk.get("type")
                if bt == "tool_use":
                    name, inp = blk.get("name", "?"), blk.get("input") or {}
                    tool_uses[blk.get("id")] = (name, inp)
                    size = len(json.dumps(inp, ensure_ascii=False))
                    g, s, label, detail = classify_tool(name, inp)
                    b = Block(g, s, label, detail, size)
                elif bt == "text":
                    b = Block(T_TALK, "Antworttext", blk.get("text", "")[:60].replace("\n", " "), "", len(blk.get("text", "")))
                elif bt == "thinking":
                    b = Block(T_THINK, "Denken", "Denken", "", len(blk.get("thinking", "")))
                else:
                    continue
                b.out = ci  # merkt den Aufruf, der den Block ausgegeben hat
                pending.append(b)
            continue
        if t == "user":
            c = m.get("content")
            if isinstance(c, str):
                if c.startswith("This session is being continued"):
                    add(Block("Zusammenfassung", "Text der Zusammenfassung", "Zusammenfassung", "", len(c)))
                elif "<command-name>" in c or "<local-command" in c:
                    add(Block(T_TALK, "Befehle des Nutzers", c[:60], "", len(c)))
                else:
                    add(Block(T_TALK, "Nachrichten des Nutzers", c[:60].replace("\n", " "), "", len(c)))
                continue
            for b in c or []:
                bt = b.get("type")
                if bt == "tool_result":
                    name, inp = tool_uses.get(b.get("tool_use_id"), ("?", {}))
                    cont = b.get("content")
                    has_img = isinstance(cont, list) and any(x.get("type") == "image" for x in cont)
                    if isinstance(cont, list):
                        chars = sum(len(x.get("text", "")) for x in cont if x.get("type") == "text")
                    else:
                        chars = len(str(cont or ""))
                    g, s, label, detail = classify_tool(name, inp, has_img)
                    blk = Block(g, s, label, detail, chars, img=has_img)
                    blk.out = None  # Ergebnis, keine Ausgabe
                    pending.append(blk)
                elif bt == "image":
                    add(Block(T_SHOTS, "Bild im Auftrag", "Bild", "", 0, img=True))
                elif bt == "text":
                    txt = b.get("text", "")
                    mm = re.match(r"Base directory for this skill: (\S+)", txt)
                    if mm:
                        add(Block(T_RULES, "Skill " + fname(mm.group(1).strip()), "SKILL.md", mm.group(1).strip(), len(txt)))
                    elif txt.startswith("This session is being continued"):
                        add(Block("Zusammenfassung", "Text der Zusammenfassung", "Zusammenfassung", "", len(txt)))
                    else:
                        add(Block(T_TALK, "Nachrichten des Nutzers", txt[:60].replace("\n", " "), "", len(txt)))
    return calls, blocks, factor, compactions, first_ts, last_ts


def attribute(calls, blocks):
    """Verteilt die Gewichts-Einheiten jedes Aufrufs auf Blöcke; Summe bleibt exakt."""
    rewrites = []
    by_call = collections.defaultdict(list)
    for b in blocks:
        by_call[b.at].append(b)
    live = []
    prev_ctx = 0
    prev_epoch = 0
    for c in calls:
        n = c["i"]
        if c["epoch"] != prev_epoch:
            live = [b for b in live if b.base]
            prev_epoch = c["epoch"]
            prev_ctx = sum(b.tokens for b in live)
        new = by_call.get(n, [])
        # Tokens der neuen Blöcke aus dem Zuwachs, verteilt nach Zeichen; Bilder bekommen den Rest
        added = max(c["ctx"] - prev_ctx, 0)
        imgs = [b for b in new if b.img]
        text = [b for b in new if not b.img]
        tchars = sum(b.chars for b in text)
        ttok = min(added, tchars / CHARS_PER_TOKEN) if imgs else added
        for b in text:
            b.tokens = ttok * b.chars / tchars if tchars else 0
        if not tchars and text and not imgs:
            for b in text:
                b.tokens = added / len(text)
        for b in imgs:
            b.tokens = (added - ttok) / len(imgs)
        old = list(live)
        live.extend(new)
        # Ausgabe: an die Blöcke, die dieser Aufruf erzeugt — sie stehen erst beim nächsten Aufruf in `new`
        out_units = c["out"] * W_OUT
        c["outUnits"] = out_units
        written = c["w1h"] + c["w5m"] + c["inp"]
        wunit = (c["w1h"] * W_1H + c["w5m"] * W_5M + c["inp"] * W_IN) / written if written else W_1H
        new_tok = sum(b.tokens for b in new)
        rewrite_tok = written - new_tok if n > 0 else 0
        if rewrite_tok > REWRITE_MIN:
            gap = round(c["gap"] or 0)
            first_of_epoch = n > 0 and calls[n - 1]["epoch"] != c["epoch"]
            reason = ("nach Zusammenfassung" if first_of_epoch
                      else f"nach {gap} min Pause (Cache abgelaufen)" if gap >= 55
                      else "Cache-Anfang verändert")
            rewrites.append(dict(atCall=n, tokens=rewrite_tok, units=rewrite_tok * wunit,
                                 gapMin=gap, reason=reason))
            w_for_new = new_tok
        else:
            rewrite_tok = 0
            w_for_new = written
        for b in new:
            share = b.tokens / new_tok if new_tok else 1 / max(len(new), 1)
            b.write += w_for_new * share * wunit
        read_units = c["read"] * W_READ
        pool = old if old and n > 0 else live
        ptok = sum(b.tokens for b in pool)
        for b in pool:
            b.read += read_units * (b.tokens / ptok if ptok else 1 / len(pool))
        c["rewriteUnits"] = rewrite_tok * wunit
        prev_ctx = c["ctx"]
    # Ausgabe-Einheiten auf die Blöcke des Aufrufs, nach Zeichen; Denken nach thinking_tokens
    outs = collections.defaultdict(list)
    for b in blocks:
        if isinstance(b.out, int):
            outs[b.out].append(b)
    orphan = 0.0
    for c in calls:
        bs = outs.get(c["i"], [])
        u = c["outUnits"]
        if not bs:
            orphan += u
            continue
        think = [b for b in bs if b.sub == "Denken"]
        rest = [b for b in bs if b.sub != "Denken"]
        tu = min(c["think"], c["out"]) * W_OUT if think else 0
        for b in think:
            b.cost += tu / len(think)
        rc = sum(b.chars for b in rest)
        for b in rest:
            b.cost += (u - tu) * (b.chars / rc if rc else 1 / len(rest))
        if not rest and think:
            for b in think:
                b.cost += (u - tu) / len(think)
    for b in blocks:
        b.cost += b.write + b.read
    return rewrites, orphan


def carried(blocks, calls):
    last = {}
    for c in calls:
        last[c["epoch"]] = c["i"]
    return {id(b): (last[b.epoch] - b.at if not b.base else len(calls) - 1 - b.at) for b in blocks}


def subagent_files(path):
    d = path[:-6]
    out = []
    for f in sorted(glob.glob(os.path.join(d, "subagents", "agent-*.jsonl"))):
        meta = {}
        mp = f[:-6] + ".meta.json"
        if os.path.exists(mp):
            try:
                meta = json.load(open(mp, encoding="utf-8"))
            except ValueError:
                pass
        out.append((f, meta))
    return out


# Ersatz, wenn ein Transkript keinen `cost-state` hat: Median der Faktoren aus 14 Tagen (Dollar je
# Million Gewichts-Token), gemessen 2026-12-01 über alle Transkripte dieses Rechners.
FALLBACK = {"opus": 2.96e-6, "sonnet": 1.53e-6, "haiku": 0.51e-6, "fable": 5.62e-6}


def fallback(model):
    for k, v in FALLBACK.items():
        if k in model:
            return v
    return FALLBACK["sonnet"]


def head(path):
    calls, blocks, factor, comps, t0, t1 = parse(path)
    total_units = sum(units(c) for c in calls)
    models = collections.Counter()
    for c in calls:
        models[c["model"]] += units(c)
    usd = sum(units(c) * (factor.get(c["model"]) or fallback(c["model"])) for c in calls)
    return calls, blocks, factor, comps, t0, t1, total_units, models, usd


def session(path, out_path=None):
    calls, blocks, factor, comps, t0, t1, total_units, models, usd = head(path)
    rewrites, orphan = attribute(calls, blocks)
    car = carried(blocks, calls)
    dollars = (usd / total_units) if total_units else 0
    subs = []
    for f, meta in subagent_files(path):
        sc, _, sf, _, s0, s1, su, sm, susd = head(f)
        if not sc:
            continue
        model = sm.most_common(1)[0][0]
        f2 = sf.get(model) or factor.get(model) or dollars
        subs.append(dict(type=meta.get("agentType", "?"), description=meta.get("description", ""),
                         model=model, calls=len(sc), usd=round(susd if susd else su * f2, 4),
                         peak=max(x["ctx"] for x in sc)))
    sub_usd = sum(s["usd"] for s in subs)
    main_usd = usd if usd else total_units * dollars
    # Gruppen
    groups = collections.OrderedDict()
    for b in blocks:
        g = groups.setdefault(b.group, collections.OrderedDict())
        s = g.setdefault(b.sub, [])
        s.append(b)
    total_usd = main_usd + sub_usd
    k = (main_usd / total_units) if total_units else 0

    def money(u):
        return round(u * k, 5)

    gl = []
    for gname, subsd in groups.items():
        sl = []
        for sname, bs in subsd.items():
            merged = collections.OrderedDict()
            for b in bs:
                key = (b.label, b.detail)
                it = merged.setdefault(key, dict(label=b.label, detail=b.detail, count=0, tokens=0, cost=0,
                                                 at=b.at, carried=car[id(b)]))
                if b.out is not None:  # ein Werkzeug-Ergebnis zählt nicht als eigener Aufruf
                    it["count"] += 1
                it["tokens"] += b.tokens
                it["cost"] += b.cost
            items = sorted(merged.values(), key=lambda x: -x["cost"])
            for it in items:
                it["tokens"] = round(it["tokens"])
                it["cost"] = money(it["cost"])
            sl.append(dict(name=sname, cost=round(sum(i["cost"] for i in items), 5),
                           tokens=round(sum(i["tokens"] for i in items)), count=sum(i["count"] for i in items),
                           items=items[:40], more=max(len(items) - 40, 0)))
        sl.sort(key=lambda x: -x["cost"])
        gl.append(dict(name=gname, cost=round(sum(s["cost"] for s in sl), 5), subs=sl))
    if rewrites:
        by_reason = collections.OrderedDict()
        for r in rewrites:
            key = "nach Pause (Cache abgelaufen)" if "Pause" in r["reason"] else r["reason"]
            by_reason.setdefault(key, []).append(r)
        gl.append(dict(name="Cache neu geschrieben", cost=money(sum(r["units"] for r in rewrites)), subs=[
            dict(name=key, cost=money(sum(r["units"] for r in rs)), tokens=round(sum(r["tokens"] for r in rs)), count=len(rs),
                 items=[dict(label=f"Aufruf #{r['atCall']} {r['reason']}", detail="", count=1,
                             tokens=round(r["tokens"]), cost=money(r["units"]), at=r["atCall"], carried=0)
                        for r in rs], more=0) for key, rs in by_reason.items()]))
    if subs:
        ua = next((g for g in gl if g["name"] == "Unteragenten"), None)
        if ua is None:
            ua = dict(name="Unteragenten", cost=0, subs=[])
            gl.append(ua)
        ua["subs"].append(dict(name="eigene Aufrufe", cost=round(sub_usd, 5), tokens=0, count=sum(s["calls"] for s in subs),
                               items=[dict(label=s["description"] or s["type"], detail=f'{s["type"]} · {s["model"]}', count=1,
                                           tokens=s["peak"], cost=s["usd"], at=0, carried=0) for s in subs], more=0))
        ua["cost"] = round(sum(x["cost"] for x in ua["subs"]), 5)
        ua["subs"].sort(key=lambda x: -x["cost"])
    if orphan:
        gl.append(dict(name="Nicht zugeordnet", cost=money(orphan), subs=[]))
    gl.sort(key=lambda x: -x["cost"])
    top = sorted(blocks, key=lambda b: -b.cost)[:25]
    reads = collections.defaultdict(lambda: dict(count=0, tokens=0, cost=0))
    for b in blocks:
        if (b.detail and b.out is None and b.group in (T_READ, T_RULES, T_SHOTS)
                and b.label != "SKILL.md" and b.sub != "Suche"):
            r = reads[b.detail]
            r["count"] += 1
            r["tokens"] += b.tokens
            r["cost"] += b.cost
    repeated = sorted(([dict(path=p, name=fname(p), count=v["count"], tokens=round(v["tokens"]), cost=money(v["cost"]))
                        for p, v in reads.items() if v["count"] >= 2]), key=lambda x: -x["cost"])[:15]
    split = dict(read=money(sum(c["read"] * W_READ for c in calls)),
                 write=money(sum(c["w1h"] * W_1H + c["w5m"] * W_5M for c in calls)),
                 input=money(sum(c["inp"] * W_IN for c in calls)),
                 output=money(sum(c["out"] * W_OUT for c in calls)))
    base_tok = sum(b.tokens for b in blocks if b.base)
    res = dict(
        file=os.path.basename(path), calls=len(calls), usd=round(total_usd, 4), usdMain=round(main_usd, 4),
        models=[dict(model=m, share=round(v / total_units, 4)) for m, v in models.most_common()],
        startCtx=calls[0]["ctx"] if calls else 0, peakCtx=max((c["ctx"] for c in calls), default=0),
        baseTokens=round(base_tok), split=split,
        thinkingShare=round(sum(c["think"] for c in calls) / max(sum(c["out"] for c in calls), 1), 3),
        compactions=comps, rewrites=[dict(r, cost=money(r["units"])) for r in rewrites],
        firstAt=t0, lastAt=t1, subagents=subs,
        curve=[dict(i=c["i"], ctx=c["ctx"], cost=money(units(c)), model=c["model"][7:] if c["model"].startswith("claude-") else c["model"]) for c in calls],
        groups=gl,
        top=[dict(group=b.group, sub=b.sub, label=b.label, detail=b.detail, tokens=round(b.tokens), at=b.at,
                  carried=car[id(b)], cost=money(b.cost)) for b in top],
        repeated=repeated,
    )
    if out_path:
        json.dump(res, open(out_path, "w", encoding="utf-8"), ensure_ascii=False)
    return res


if __name__ == "__main__":
    mode, p = sys.argv[1], sys.argv[2]
    r = session(p, sys.argv[3] if len(sys.argv) > 3 else None)
    tot = r["usd"] or 1
    print(f"{r['file'][:8]} Aufrufe {r['calls']} · {r['usd']:.2f} $ · Start {r['startCtx']/1e3:.0f}k · Spitze {r['peakCtx']/1e3:.0f}k · "
          f"Grundlast {r['baseTokens']/1e3:.0f}k · Zusf. {len(r['compactions'])} · Neu-Schreiben {len(r['rewrites'])} · Unteragenten {len(r['subagents'])}")
    print("Aufteilung:", {k: f"{v/tot:.0%}" for k, v in r["split"].items()})
    for g in r["groups"][:12]:
        print(f"  {g['cost']/tot:6.1%}  {g['name']}: " + ", ".join(f"{s['name']} {s['cost']/tot:.1%}" for s in g["subs"][:4]))
    print("Summe Gruppen:", f"{sum(g['cost'] for g in r['groups'])/tot:.1%}")
