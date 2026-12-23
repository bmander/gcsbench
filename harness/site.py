"""The board, as a static site: cases/, solvers.json and results/ into site/.

    python3 harness/site.py            then serve it: python3 -m http.server -d site

One page of every case against every solver, and one for each case: its description, a viewer that
plays every solver's answer over the true one, and the implementations. Standard library only; the
pages load three.js and KaTeX from a CDN."""
import html
import json
import os
import shutil

from formula import numbers
from freeform import clamped
from highlight import highlight, loc
from markdown import render
from suite import CATEGORIES, ROOT, cases, flags, refusal, solvers, source

SITE = os.path.join(ROOT, "site")
REPO = "https://github.com/bmander/gcsbench"
THREE = "https://cdn.jsdelivr.net/npm/three@0.161.0"
KATEX = "https://cdn.jsdelivr.net/npm/katex@0.16.11/dist"
FAILED = ("jumped", "wrong", "crashed", "timeout")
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


def page(path, title, body):
    up = "../" * path.count("/")
    path = os.path.join(SITE, path)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(f"""<!doctype html><html lang=en><head><meta charset=utf-8>
<meta name=viewport content='width=device-width, initial-scale=1'>
<title>{esc(title)}</title>
<link rel=stylesheet href='{up}style.css'></head><body>
<nav class=top><a href='{up}index.html'>gcsbench</a><a href='{REPO}/blob/main/SPEC.md'>Rules</a>
<a href='{REPO}'>Source</a></nav>
{body}
</body></html>
""")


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


def version(solver):
    """What the runner says it is, without the name beside it."""
    said = solver["results"]["version"]
    return said.removeprefix(solver["title"]).strip(" ,")


def group(outcome):
    """The colour an outcome is marked in, where the colour stands beside its name."""
    return "failed" if outcome in FAILED else outcome


def result(solver, case):
    return solver["results"]["cases"].get(case.id, {"outcome": "missing", "why": "not run", "frames": []})


def marks(solver, case):
    out = ""
    if case.id in solver["workarounds"]:
        out += f" <span class=wa title='{esc(solver['workarounds'][case.id])}'>†</span>"
    if case.id in solver["elegance"]:
        out += f" <span title='{esc(solver['elegance'][case.id])}'>✦</span>"
    return out


def board(suite, listed):
    body = ["""<h1>gcsbench</h1>
<p class=lede>Geometric constraint solvers, put the same questions. Each case is a figure in words with a
closed-form answer: some are solved once, some are driven or dragged and graded at every frame. A
solver passes when what it was asked holds and the figure is the one a person would expect.</p>
<h2>Solvers</h2>
<div class=scroll><table><tr><th>Solver</th><th>Called from</th><th>Used by</th>
<th>Outcomes</th><th class=num>Pass</th><th class=num>Refused</th><th class=num>Failed</th></tr>"""]
    order = ("pass", "refused", "unsolved", "failed", "missing")
    for s in listed:
        tally = dict.fromkeys(order, 0)
        for c in suite:
            tally[group(result(s, c)["outcome"])] += 1
        bar = "".join(f"<span class={k} style='flex:{n}' title='{n} {k}'></span>"
                      for k, n in tally.items() if n)
        rest = s["used_by"][4:]
        more = f" <span title='{esc(', '.join(rest))}'>and {len(rest)} more</span>" if rest else ""
        body.append(
            f"<tr><td><a href='{esc(s['url'])}'>{esc(s['title'])}</a>"
            f"<br><small class=muted>{esc(version(s))}</small></td>"
            f"<td>{esc(s['frontend'])}<br><small class=muted>{esc(s['backend'])}; {esc(s['license'])}</small></td>"
            f"<td class=wrap>{esc(', '.join(s['used_by'][:4]))}{more}</td>"
            f"<td><div class=bar>{bar}</div></td><td class=num>{tally['pass']}</td>"
            f"<td class=num>{tally['refused']}</td>"
            f"<td class=num>{tally['failed'] + tally['unsolved']}</td></tr>")
    body.append("</table></div>\n<p class=legend>" + "".join(
        f"<span class=key><span class={k}></span>{words}</span>" for k, words in (
            ("pass", "pass"), ("refused", "refused: it cannot state the case"),
            ("unsolved", "unsolved: it says it found nothing"),
            ("failed", "jumped, wrong, crashed or timed out"), ("missing", "missing"))) + "</p>")
    for category, name in CATEGORIES.items():
        body.append(f"<h2>{name}</h2><div class=scroll><table class=grid><tr><th>Case</th>"
                    + "".join(f"<th>{esc(s['title'])}</th>" for s in listed) + "</tr>")
        for c in suite:
            if c.category != category:
                continue
            row = (f"<tr><td class=case><a href='cases/{c.id}.html'>{esc(c.title)}</a>"
                   f"<small>{c.task}{f', {c.frames} frames' if c.frames > 1 else ''}</small></td>")
            for s in listed:
                r = result(s, c)
                small = [time_text(r["seconds"])] if r["outcome"] == "pass" else []
                if "ladder" in r:
                    small.append(f"{r['fewest']}+ frames" if r["fewest"] else "at no count")
                row += (f"<td class='cell {r['outcome']}' title='{esc(r['why'])}'>"
                        f"<a href='cases/{c.id}.html#{s['name']}'>{r['outcome']}{marks(s, c)}"
                        f"<small>{' · '.join(small)}</small></a></td>")
            body.append(row + "</tr>")
        body.append("</table></div>")
    run = listed[0]["results"]["host"] if listed else {}
    body.append(f"""<p class=legend>Under a pass, the median time of a frame and, for a motion, the fewest
frames from which every number tried passes. † is a workaround and ✦ an implementation that shows its
solver at its best; hover for why. Times are on {esc(run.get('processor', '?'))}, and those of a solver
called through WebAssembly or Python include it.</p>""")
    page("index.html", "gcsbench: geometric constraint solvers compared", "\n".join(body))


def scene(case, listed):
    """What the viewer draws: the true figure at every frame, and every solver's."""
    diagnosed = case.task == "diagnose"
    frames = 0 if diagnosed else case.frames

    # a circle's radius that the case sends, and the solver need not say
    given = [r for _, r in case.meta.get("draw", {}).get("circles", []) if r in case.sends]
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


def case_page(case, listed, before, after):
    m = case.meta
    folder = os.path.join(SITE, "cases", case.id + ".json")
    os.makedirs(os.path.dirname(folder), exist_ok=True)
    with open(folder, "w", encoding="utf-8") as f:
        json.dump(scene(case, listed), f, ensure_ascii=False, separators=(",", ":"))
    form = f"<span class=math data-tex='{esc(m['tex'])}'>{esc(m['exact'])}</span>" if "tex" in m \
        else esc(m["exact"])
    kind = {"solve": "Solved once, from a rough start.",
            "edit": "A dimension is changed in one step.",
            "move": f"A number is driven, {case.frames} frames.",
            "drag": f"Dragged by a pointer, {case.frames} frames.",
            "diagnose": "Diagnosed: what is free, repeated or in conflict."}[case.task]
    body = [f"<h1>{esc(case.title)}</h1><p class=lede>{CATEGORIES[case.category]}. {kind}</p>",
            f"<div class=description>{render(case.text)}</div>",
            f"<p>Answer: {form}</p>",
            f"""<div class=stage><div id=viewer data-scene='{case.name}.json'></div>
<div id=labels></div><p id=readout class=readout></p></div>
<div class=controls id=controls hidden><button class=chip id=play>Play</button>
<input type=range id=time min=0 value=0 step=1 aria-label=Frame><span id=frame class=muted></span></div>
<div id=strips></div>""", "<h2 id=results>Results</h2><div class=scroll><table class=results><tr>"
            "<th>Solver</th><th>Outcome</th><th class=num>Farthest from the answer</th>"
            "<th class=num>Worst condition</th><th class=num>Time a frame</th>"
            + ("<th>Fewest frames</th>" if case.ladder() else "") + "<th>Lines</th><th>Why</th></tr>"]
    codes = []
    for s in listed:
        r = result(s, case)
        path = source(s, case)
        full = os.path.join(ROOT, path)
        written = os.path.exists(full) and not refusal(s, case)
        code = open(full, encoding="utf-8").read() if written else ""
        far = [f["stray"] for f in r["frames"] if "stray" in f]
        miss = [f["miss"] for f in r["frames"] if "miss" in f]
        why = r["why"]
        if case.diagnosis and r["frames"]:
            said = diagnosis_text(r["frames"][0].get("at"))
            why = f"{said} ({why})" if said and why else said or why
        if "bad" in r:
            why = f"frame {r['first']} first, {r['bad']} of {case.frames}: {why}"
        ladder = ""
        if case.ladder():
            missed = ", ".join(f"{o} at {n}" for n, o in r.get("ladder", {}).items() if o != "pass")
            ladder = (f"<td class=wrap>{r.get('fewest') or '—'}"
                      f"{f' <small class=muted>{missed}</small>' if missed else ''}</td>")
        body.append(
            f"<tr data-solver='{s['name']}'><th scope=row><button class=chip>{esc(s['title'])}</button>"
            f"{marks(s, case)}</th><td class='cell {r['outcome']}'>{r['outcome']}</td>"
            f"<td class=num>{f'{max(far):.1e}' if far else ''}</td>"
            f"<td class=num>{f'{max(miss):.1e}' if miss else ''}</td>"
            f"<td class=num>{time_text(r.get('seconds'))}</td>{ladder}"
            f"<td class=num>{loc(code, path) if code else ''}</td><td class=why>{esc(why)}</td></tr>")
        note = s["workarounds"].get(case.id)
        codes.append(
            f"<section class=entry data-solver='{s['name']}' hidden><h2>{esc(s['title'])}</h2>"
            + (f"<p>† {esc(note)}</p>" if note else "")
            + (f"<p class=muted><a href='{REPO}/blob/main/{path}'>{path}</a></p>"
               f"<pre class=code>{highlight(code, path)}</pre>" if code else
               f"<p class=muted>{esc(r['why'])}</p>") + "</section>")
    body.append("</table></div>\n<p class=legend>Distances are over the case's size, "
                f"{case.size:g}. A condition holds within 1e-6, and the figure is the answer within "
                f"{case.near:g}. Pick a solver to see its answer and its implementation.</p>")
    body += codes
    links = [f"<a href='../{c.id}.html'>{arrow} {esc(c.title)}</a>"
             for c, arrow in ((before, "←"), (after, "→")) if c]
    body.append(f"<nav class=top>{' '.join(links)}</nav>{TEX}")
    body.append(f"""<script type=importmap>
{{"imports": {{"three": "{THREE}/build/three.module.js", "three/addons/": "{THREE}/examples/jsm/"}}}}
</script><script type=module src='../../viewer.js'></script>""")
    page(f"cases/{case.id}.html", f"{case.title} · gcsbench", "\n".join(body))


def main():
    suite, listed = cases(), load()
    shutil.rmtree(SITE, ignore_errors=True)
    os.makedirs(SITE)
    for name in os.listdir(os.path.join(ROOT, "harness", "web")):
        shutil.copy(os.path.join(ROOT, "harness", "web", name), SITE)
    board(suite, listed)
    for i, case in enumerate(suite):
        case_page(case, listed, suite[i - 1] if i else None,
                  suite[i + 1] if i + 1 < len(suite) else None)
    print(f"site/: {len(suite)} cases, {len(listed)} solvers")


if __name__ == "__main__":
    main()
