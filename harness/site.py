"""The board, as a static site: cases/, solvers.json and results/ into site/.

    python3 harness/site.py            then serve it: python3 -m http.server -d site

The overview, the explorer and the solvers' pages are harness/web/'s, drawn in the page from
board.json, which holds every outcome and what it cost. Each case has a page made here: its
description, every solver's result, a viewer that plays its answer over the true one, and its
implementation. Laid out as brep-bench's are. Standard library only; the case pages load three.js
and KaTeX from a CDN."""
import hashlib
import html
import json
import os
import re
import shutil

from formula import numbers
from freeform import clamped
from highlight import highlight, loc
from markdown import render
from suite import CATEGORIES, ROOT, cases, flags, refusal, solvers, source

SITE = os.path.join(ROOT, "site")
WEB = os.path.join(ROOT, "harness", "web")
REPO = "https://github.com/bmander/gcsbench"
THREE = "https://cdn.jsdelivr.net/npm/three@0.161.0"
KATEX = "https://cdn.jsdelivr.net/npm/katex@0.16.11/dist"
FINE = 180  # points a path is drawn through

TEX = f"""<link rel=stylesheet href='{KATEX}/katex.min.css'>
<script src='{KATEX}/katex.min.js'></script>
<script>
if (window.katex) for (const el of document.querySelectorAll('.math')) {{
  const displayMode = el.classList.contains('display');
  katex.render(el.dataset.tex, el, {{ displayMode, throwOnError: false }});
}}
</script>"""


def esc(x):
    return html.escape(str(x))


def nav(up="", here=None):
    """The links at the head of a page, `up` the way from it to the site's root."""
    links = [(f"{up}index.html", "gcsbench"), (f"{up}explore.html", "Cases"),
             (f"{up}performance.html", "Performance"),
             (f"{REPO}/blob/main/SPEC.md", "Rules"), (REPO, "Source")]
    return "<nav class=top>" + "".join(
        f"<a href='{to}'{' aria-current=page' if to == here else ''}>{name}</a>"
        for to, name in links) + "</nav>"


def load():
    """The solvers with a command, each with its results and flags."""
    out = []
    for solver in solvers():
        path = os.path.join(ROOT, "results", f"{solver['name']}.json")
        if os.path.exists(path):
            with open(path, encoding="utf-8") as f:
                out.append({**solver, "results": json.load(f),
                            "workarounds": flags(solver, "workarounds"),
                            "elegance": flags(solver, "elegance")})
    return out


def time_text(s):
    if s is None:
        return ""
    for unit, scale in (("s", 1), ("ms", 1e3), ("µs", 1e6)):
        if s * scale >= 1:
            break
    return f"{s * scale:.3g} {unit}"


def memory_text(mb):
    return "" if mb is None else f"{mb:.3g} MB"


def result(solver, case):
    return solver["results"]["cases"].get(case.id, {"outcome": "missing", "why": "not run", "frames": []})


def code_of(solver, case):
    """A solver's implementation of a case and its path, or None where it has none."""
    path = source(solver, case)
    full = os.path.join(ROOT, path)
    if refusal(solver, case) or not os.path.exists(full):
        return None, path
    with open(full, encoding="utf-8") as f:
        return f.read(), path


def board_data(suite, listed):
    """Everything the board's own pages show, as one JSON object: `categories`, every case, every
    solver in solvers.json with what it says of it and, for those with results, by the solver's
    name a list for each thing in `cases`' order: its `outcomes` and `why`; the time over all of a
    case's frames (`seconds`), the median of a frame (`frame`) and the `slowest`; the runner's peak memory in
    megabytes (`mb`); its `workaround` and `elegance` notes; the lines of code of its
    implementation (`loc`); and, of a motion or an edit, the outcome at each number of frames tried,
    fewest first (`ladder`), and the `fewest` from which all pass. null, or '' for a text, where
    there is none."""
    about = ("name", "title", "url", "license", "backend", "frontend", "used_by")
    results = {}
    for s in listed:
        said, rows = s["results"], [result(s, c) for c in suite]
        codes = [code_of(s, c) for c in suite]
        ran = [[f["seconds"] for f in r["frames"] if "seconds" in f] if "seconds" in r else []
               for r in rows]
        results[s["name"]] = {
            "version": said["version"], "run": said["date"], "host": said["host"],
            "binary": {**said.get("binary", {}), "of": s.get("binary", [])},
            "outcomes": [r["outcome"] for r in rows], "why": [r["why"] for r in rows],
            "seconds": [float(f"{sum(x):.4g}") if x else None for x in ran],
            "frame": [r.get("seconds") for r in rows],
            "slowest": [r.get("slowest") for r in rows], "mb": [r.get("peak_mb") for r in rows],
            "workaround": [s["workarounds"].get(c.id, "") for c in suite],
            "elegance": [s["elegance"].get(c.id, "") for c in suite],
            "loc": [loc(*x) if x[0] else None for x in codes],
            "ladder": [[[int(n), o] for n, o in sorted(r["ladder"].items(), key=lambda x: int(x[0]))]
                       if "ladder" in r else None for r in rows],
            "fewest": [r.get("fewest") for r in rows]}
    return {"repo": REPO, "categories": CATEGORIES,
            "cases": [{"id": c.id, "title": c.title, "category": c.category, "task": c.task,
                       "frames": c.frames, "counts": c.ladder()} for c in suite],
            "solvers": [{k: s[k] for k in about} for s in solvers()], "results": results}


def web(data):
    """Copy harness/web/ into site/, its pages' `{{nav PAGE}}` written out, and each address of a
    script, of the style sheet or of board.json given a version, a hash of those files and of
    `data`, board.json's bytes: a browser may keep a file for some minutes, and would otherwise pair
    one version's pages with another's scripts. Returns the version, for the case pages."""
    names = sorted(os.listdir(WEB))
    digest = hashlib.sha256(data)
    for name in names:
        with open(os.path.join(WEB, name), "rb") as f:
            digest.update(name.encode() + b"\0" + f.read())
    v = "?v=" + digest.hexdigest()[:12]
    for name in names:
        with open(os.path.join(WEB, name), encoding="utf-8") as f:
            text = f.read()
        text = text.replace("'board.json'", f"'board.json{v}'")
        text = re.sub(r"(src='|from '\./)(\w+\.js)'", rf"\1\2{v}'", text)
        text = text.replace("href='style.css'", f"href='style.css{v}'")
        text = re.sub(r"\{\{nav (\S+)\}\}", lambda m: nav(here=m[1]), text)
        with open(os.path.join(SITE, name), "w", encoding="utf-8") as f:
            f.write(text)
    return v


def scene(case, listed):
    """What the viewer draws: the true figure at every frame, and every solver's."""
    diagnosed = case.task == "diagnose"
    frames = 0 if diagnosed else case.frames

    # a number the drawing reads, a circle's radius or a coordinate of a line's end, that the case sends and
    # the solver need not say
    draw = case.meta.get("draw", {})
    given = [r for _, r in draw.get("circles", []) if r in case.sends]
    given += [x for p in sum(draw.get("lines", []), []) if isinstance(p, list) for x in p if x in case.sends]
    shapes = {name: {"poles": None if names else table["poles"], "weights": table.get("weights"), "pipe": table.get("pipe"),
                     "degrees": table.get("degrees") or [table["degree"]],
                     "knots": knots(table), "on": table.get("on")}
              for name, (table, names) in case.shapes.items() if not table.get("hidden")}

    def radii(s):
        return {r: [case.sent(s)[r]] for r in given}

    def true(s):
        return {k: [float(f"{x:.8g}") for x in numbers(v)] for k, v in case.answer(s).items()} | radii(s)
    start = {k: numbers(v) for k, v in case.start.items()} | radii(0)
    answers = [{**start, **true(k / frames)} for k in range(1, frames + 1)]
    out = {"shapes": shapes, "moving": [case.shapes_at(case.read(at), k / max(frames, 1))
                                        for k, at in enumerate([start, *answers])],
           "task": case.task, "size": case.size, "near": case.near, "start": start,
           "truth": [start, *answers], "draw": case.meta.get("draw", {}),
           "parts": case.meta.get("parts", {}), "pointer": case.pointer,
           "sent": [case.sent(k / frames) for k in range(1, frames + 1)] if case.sends else [],
           "path": [true(k / FINE) for k in range(FINE + 1)] if frames > 1 else [], "solvers": {}}
    for s in listed:
        r = result(s, case)
        out["solvers"][s["name"]] = {
            "title": s["title"], "outcome": r["outcome"],
            "frames": [] if diagnosed or r["outcome"] == "refused" else [
                f | {"at": f["at"] | radii(k / frames),
                     "moving": case.shapes_at(case.read(f["at"]), k / frames)} if "at" in f else f
                for k, f in enumerate(r["frames"], 1)]}
    return out


def knots(table):
    """The knots of a shape as the viewer reads them, a list for each way it runs."""
    if "degree" in table:
        return [table.get("knots") or clamped(table["degree"], len(table["poles"]))]
    counts = len(table["poles"]), len(table["poles"][0])
    return table.get("knots") or [clamped(d, n) for d, n in zip(table["degrees"], counts)]


def diagnosis_text(d):
    return ", ".join(f"{k}: {'—' if v is None else str(v).lower()}" for k, v in (d or {}).items())


MEANS = {"pass": "Everything asked holds, and the figure is the answer.",
         "missing": "No implementation yet."}


def case_page(case, listed, before, after, v):
    m, up = case.meta, "../../"
    folder = os.path.join(SITE, "cases", case.category)
    os.makedirs(folder, exist_ok=True)
    with open(os.path.join(folder, case.name + ".json"), "w", encoding="utf-8") as f:
        json.dump(scene(case, listed), f, ensure_ascii=False, separators=(",", ":"))
    kind = {"solve": "solved once, from a rough start",
            "edit": "a dimension is changed in one step",
            "move": f"a number is driven, {case.frames} frames",
            "drag": f"dragged by a pointer, {case.frames} frames",
            "diagnose": "what is free, repeated or in conflict, or how many solutions there are"}[case.task]
    form = f"<span class=math data-tex='{esc(m['tex'])}'>{esc(m['exact'])}</span>" if "tex" in m \
        else esc(m["exact"])
    steps = [f"<a href='{up}explore.html?cat={case.category}'>{CATEGORIES[case.category]}</a>"]
    if before:
        steps.append(f"<a href='{up}cases/{before.id}.html' rel=prev>← {esc(before.title)}</a>")
    if after:
        steps.append(f"<a href='{up}cases/{after.id}.html' rel=next>{esc(after.title)} →</a>")
    entries = [entry_of(s, case) for s in listed]
    body = [f"<p class=muted>{' · '.join(steps)}</p>",
            f"<h1>{esc(case.title)}</h1><p class=muted>{case.id} · "
            f"<a href='{up}explore.html?task={case.task}'>{case.task}</a>: {kind}</p>",
            f"<div class=description>{render(case.text)}</div>",
            f"<p>Answer: {form}</p>",
            "<h2 id=results>Results</h2>", results_table(case, entries),
            "<p class=muted>Distances are over the case's size, "
            f"{case.size:g}. A condition holds within 1e-6, and the figure is the answer within "
            f"{case.near:g}. † works around something the solver lacks, and ✦ shows it at its best. "
            "Pick a solver to see its answer and its implementation.</p>",
            "<div class=pick role=group aria-label='Whose answer'>" + "".join(
                f"<button type=button data-k='{en['name']}'>{esc(en['title'])} "
                f"<span class=muted>{en['label']}</span></button>" for en in entries) + "</div>",
            f"""<div class=stage><div id=viewer data-scene='{case.name}.json'></div>
<div id=labels></div><p id=readout class=readout></p></div>
<div class=controls id=controls hidden><button class=chip id=play>Play</button>
<input type=range id=time min=0 value=0 step=1 aria-label=Frame><span id=frame class=muted></span></div>
<div id=strips></div>"""]
    body += [section(en, case) for en in entries]
    with open(os.path.join(folder, case.name + ".html"), "w", encoding="utf-8") as f:
        f.write(f"""<!doctype html><html lang=en><head><meta charset=utf-8>
<meta name=viewport content='width=device-width, initial-scale=1'>
<title>{esc(case.title)} · gcsbench</title>
<link rel=stylesheet href='{up}style.css{v}'></head><body>
{nav(up)}
{chr(10).join(body)}
{TEX}<script type=importmap>
{{"imports": {{"three": "{THREE}/build/three.module.js", "three/addons/": "{THREE}/examples/jsm/"}}}}
</script><script type=module src='{up}viewer.js{v}'></script>
<script type=module>import {{ sortable }} from '{up}sort.js{v}'; sortable();</script>
</body></html>
""")


def entry_of(solver, case):
    """What a case's page shows of one solver: its result, its flags and its implementation."""
    r = result(solver, case)
    code, path = code_of(solver, case)
    worked, neat = (solver[k].get(case.id) for k in ("workarounds", "elegance"))
    return {"name": solver["name"], "title": solver["title"], "row": r, "code": code, "path": path,
            "worked": worked, "neat": neat, "loc": loc(code, path) if code else None,
            "label": r["outcome"] + (" †" if worked else "") + (" ✦" if neat else "")}


def results_table(case, entries):
    """Every solver's result at a glance, a column each; a click on any of its cells picks it."""
    def most(key):
        return lambda en: max((f[key] for f in en["row"]["frames"] if key in f), default=None)

    def small(x):
        return f"{x:.1e}"
    # each row's name and what it means, a cell's value, and that value in words
    rows = [("farthest from the answer", "the farthest any named thing is from where it should be, "
             "in the worst frame", most("stray"), small),
            ("worst condition", "how far the worst condition is from holding, in the worst frame",
             most("miss"), small),
            ("time a frame", "the median over its frames", lambda en: en["row"].get("seconds"),
             time_text),
            ("memory", "the most the runner held resident at once",
             lambda en: en["row"].get("peak_mb"), memory_text)]
    if case.ladder():
        rows.append(("fewest frames", "the fewest from which every number tried passes",
                     lambda en: en["row"].get("fewest"), str))
    rows.append(("LOC", "lines of code, comments and blank lines left out",
                 lambda en: en["loc"], str))

    def line(first, tag, cell):
        return f"<tr>{first}" + "".join(
            f"<{tag} data-k='{en['name']}'{attrs}><a href='#k={en['name']}'>{text}</a></{tag}>"
            for en in entries for attrs, text in [cell(en)]) + "</tr>"

    def valued(value, words):
        def cell(en):
            x = value(en)
            return ("", "") if x is None else (f" data-v='{x!r}'", words(x))
        return cell
    out = [line("<th></th>", "th", lambda en: (" class=k", esc(en["title"]))),
           line("<th scope=row>outcome</th>", "td",
                lambda en: (f" class='cell {en['row']['outcome']}'", en["label"]))]
    out += [line(f"<th scope=row title='{esc(means)}'>{name}</th>", "td", valued(value, words))
            for name, means, value, words in rows]
    return f"<div class=scroll><table class=entries data-sort=columns>{''.join(out)}</table></div>"


def section(en, case):
    """One solver's entry, hidden until it is picked: why it had its outcome, its motion at other
    numbers of frames, and its implementation. The viewer above draws its answer."""
    r = en["row"]
    why = r["why"]
    if case.diagnosis and r["frames"]:
        said = diagnosis_text(r["frames"][0].get("at"))
        why = f"{said} ({why})" if said and why else said or why
    if "bad" in r:
        why = f"frame {r['first']} first, {r['bad']} of {case.frames}: {why}"
    out = [f"<section class=entry data-k='{en['name']}' hidden aria-label='{esc(en['title'])}'>",
           "<h3>Notes</h3>", f"<p><span class='badge {r['outcome']}'>{r['outcome']}</span> "
           f"{esc(why or MEANS.get(r['outcome'], ''))}</p>"]
    if en["worked"]:
        out.append(f"<p><strong>Workaround †</strong> {esc(en['worked'])}</p>")
    if en["neat"]:
        out.append(f"<p><strong>At its best ✦</strong> {esc(en['neat'])}</p>")
    if "ladder" in r:
        rungs = sorted(r["ladder"].items(), key=lambda x: int(x[0]))
        out.append("<h3>Frame counts</h3><div class=scroll><table data-nosort><tr><th>frames</th>"
                   + "".join(f"<th class=num>{n}</th>" for n, _ in rungs) + "</tr><tr><th>outcome</th>"
                   + "".join(f"<td class='cell {o}{' own' if int(n) == case.frames else ''}'>{o}</td>"
                             for n, o in rungs) + "</tr></table></div>")
    out.append("<h3>Implementation</h3>")
    if en["code"]:
        out.append(f"<p class=muted><a href='{REPO}/blob/main/{en['path']}'>{en['path']}</a> · "
                   f"{en['loc']} lines of code, comments left out</p>"
                   f"<pre class=code>{highlight(en['code'], en['path'])}</pre>")
    else:
        out.append("<p class=muted>None.</p>")
    return "\n".join(out) + "</section>"


def main():
    suite, listed = cases(), load()
    shutil.rmtree(SITE, ignore_errors=True)
    os.makedirs(SITE)
    data = json.dumps(board_data(suite, listed), ensure_ascii=False, separators=(",", ":")).encode()
    with open(os.path.join(SITE, "board.json"), "wb") as f:
        f.write(data)
    v = web(data)
    for i, case in enumerate(suite):
        beside = [c if c and c.category == case.category else None for c in
                  (suite[i - 1] if i else None, suite[i + 1] if i + 1 < len(suite) else None)]
        case_page(case, listed, *beside, v)
    print(f"site/: {len(suite)} cases, {len(listed)} solvers")


if __name__ == "__main__":
    main()
