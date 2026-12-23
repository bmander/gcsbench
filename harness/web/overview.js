// The overview: the solvers, and a strip of every case. From brep-bench's.
import { load, tally, words, legend, esc, casePage, solverPage, groupOf, markColours, failed,
         placeTip, secondsText, megabytesText, GROUPS, geometricMean, ladders, rungBar, rungWords,
         count } from './board.js';
import { sortable } from './sort.js';

const main = document.getElementById('board');
load().then(draw, (e) => failed(main, e));

function draw(b) {
  const scale = sparkScale(b);
  const host = b.ran[0]?.host.processor.replace(/\((R|TM)\)/g, '') ?? 'an unknown machine';
  main.innerHTML = `
    <h2>Solvers</h2>${solvers(b)}
    <p class=legend>${legend()}</p>
    <p class=muted><em>Outcomes</em> draws each case as a bar in its outcome's colour, grouped
      as the key orders them and slowest first within each group: the time over all of the case's
      frames rising above the middle (${secondsText(scale.t[0])} to ${secondsText(scale.t[1])}),
      and the most memory its run used hanging below (${megabytesText(scale.mb[0])} to
      ${megabytesText(scale.mb[1])}), both on logarithmic scales every solver shares. A case a
      solver refuses, or answers no frame of, is a thin line. Point at a bar for its case, or open it.
      Beside it, its <em>total</em>: the time of every case it ran, and those runs' peak memory
      summed. <em>Frame counts</em> has a bar for each motion and each edit, which are run at five
      numbers of frames: the most frames at the foot, the fewest, and so the largest steps, at the
      top. Under it, how many of those runs pass, and after ⚠ how many fail of a motion that
      passes at its own number of frames. <em>Workarounds</em> counts the passes reached by working
      around something the solver lacks. <em>Mean</em> gives, over the cases it passes, the
      geometric mean of the median time of a frame, and under it that of the lines of code
      (comments and blank lines left out) of its implementations; <em>binary</em> is the size on
      disk of the solver as it is run. <a href='performance.html'>Performance</a> has these in full.
      Times are on ${esc(host)}, and those of a solver called
      through WebAssembly or Python include it, as its memory includes Node's or Python's.</p>
    <h2>Every case</h2>
    <p class=muted>All ${b.cases.length} cases, a column each, grouped by category; a row a solver.
      Point at one for its outcomes, or open it. <a href='explore.html'>The explorer</a> lists
      them.</p>
    <p class=legend>${legend()}</p>
    <div class=strip><canvas role=img aria-label='The outcome each solver had of every case. The explorer lists them as a table.'></canvas></div>
    <div class=tip hidden></div>`;
  sortable(main);
  sparks(b, scale, main.querySelectorAll('canvas.spark'), main.querySelector('.tip'));
  strip(b, main.querySelector('.strip canvas'), main.querySelector('.tip'));
}

/** A solver's version, without the name beside it. */
const versionText = (s) => (s.version.startsWith(s.title) ? s.version.slice(s.title.length) : s.version)
  .replace(/^\s*(\([^)]*\))?[\s,]*/, '');

/** Solver `s`'s cell: its name and its languages on a line, then its version and last run, then
 * its license and the software it is used in, each line cut to the cell's width (whole in its
 * title). */
function solverCell(s) {
  const lines = [s.outcomes && `${versionText(s)} · ${s.run}`,
                 [s.license, s.used_by.length && `used in ${s.used_by.join(', ')}`].filter(Boolean).join(' · ')];
  return `<td class=solver data-v='${esc(s.title)}'><div class=sname><a href='${solverPage(s.name)}'>${
    esc(s.title)}</a> ${languages(s)}</div>${lines.filter(Boolean).map((line) =>
    `<small class=muted title='${esc(line)}'>${esc(line)}</small>`).join('')}</td>`;
}

function solvers(b) {
  const rows = b.solvers.map((s) => {
    const about = solverCell(s);
    if (!s.outcomes) return `<tr>${about}<td class=muted colspan=7>awaiting an implementation</td></tr>`;
    const t = tally(s);
    return `<tr>${about}${passCell(s, t, b.cases.length)}
      <td class=spark data-v=${t.pass}><canvas class=spark data-k='${esc(s.name)}'
        role=img aria-label='${esc(`${words(t)}; a bar a case, its time above and its memory below`)}'></canvas></td>${sumCell(s)}${ladderCell(b, s)}${workaroundCell(s)}${meanCell(s)}${sizeCell(s)}</tr>`;
  });
  return `<div class=scroll><table class=solvers><tr><th title='the solver, the language it is written in and after a slash the language its implementations of the cases are written in where that is another; its version and last run; its license and the software it is used in'>solver</th>
    <th class=num title='cases it passes: open them in the explorer'>pass</th>
    <th title='a bar a case in its outcome&#39;s colour: its time above the middle, its memory below'>outcomes</th>
    <th class=num title='its time over every case it ran (the bars above the middle, summed), and the peak memory of those runs summed (the bars below)'>total</th>
    <th title='a bar a motion or an edit, run at five numbers of frames: the most at the foot, the fewest at the top. ⚠ counts the runs that fail of a motion that passes at its own number of frames'>frame counts</th>
    <th class=num title='passes reached by working around something the solver lacks'>workarounds</th>
    <th class=num title='over the cases it passes, the geometric mean of the median time of a frame (above), and of the lines of code (comments and blank lines left out) of its implementations (below)'>mean</th>
    <th class=num title='the size on disk of the solver as it is run'>binary</th></tr>
    ${rows.join('')}</table></div>`;
}

// a language's pill: its colour (GitHub's, where it has one), the text's on it, and its page
const LANGUAGES = {
  'Rust': ['#dea584', '#1d1d1f', 'https://www.rust-lang.org/'],
  'C++': ['#f34b7d', '#1d1d1f', 'https://isocpp.org/'],
  'Python': ['#3572a5', '#fff', 'https://www.python.org/'],
  'JavaScript': ['#f1e05a', '#1d1d1f', 'https://developer.mozilla.org/docs/Web/JavaScript'],
  'Solvent': ['#2f5fb3', '#fff',
              'https://github.com/bmander/geomsolver/blob/main/docs/solvent-spec.md'],
};

/** A language as a pill in its colour, linked to its page; plain where it has none. */
function pill(name) {
  const known = LANGUAGES[name];
  if (!known) return `<span class=lang>${esc(name)}</span>`;
  const [bg, fg, url] = known;
  return `<a class=lang href='${url}' style='background:${bg};color:${fg}'>${esc(name)}</a>`;
}

/** Solver `s`'s languages: the one it is written in, and after a slash the one its
 * implementations of the cases are written in where that is another. solvers.json says more of
 * each after a comma or in brackets, which goes in the title. */
function languages(s) {
  const names = [...new Set([s.backend, s.frontend].map((x) => x.split(/[,(]/)[0].trim()))];
  return `<span class=langs title='${esc(`the solver in ${s.backend}; its cases in ${s.frontend}`)}'>${
    names.map(pill).join('<span class=muted>/</span>')}</span>`;
}

/** How many cases solver `s` passes, linked to the explorer showing them in its column alone. */
function passCell(s, t, total) {
  const n = encodeURIComponent(s.name);
  return `<td class=num data-v=${t.pass} title='${esc(words(t))}'><a href='explore.html?show=${n}&amp;f.${n}=pass'>${
    t.pass} <span class=muted>/ ${total}</span></a></td>`;
}

/** Solver `s`'s totals, beside its outcomes cell: its time over every case it ran, the sum of the
 * bars above the middle, over the sum of its runs' peak memory, of the bars below. */
function sumCell(s) {
  const time = s.seconds.filter((x) => x != null);
  const memory = s.mb.filter((x) => x != null);
  const sum = (xs) => xs.reduce((x, y) => x + y, 0);
  return `<td class='num sums' data-v=${sum(time)}><span title='over ${count(time.length, 'case')}'>${
    secondsText(sum(time))}</span><span class=muted title='peak memory over ${count(memory.length, 'case')}, summed'>${
    megabytesText(sum(memory))}</span></td>`;
}

/** Solver `s`'s motions at other numbers of frames: a bar each in the board's order, linked to
 * the case; under them how many of those runs pass, and a warning where one does not of a motion
 * that passes at its own number. Sorted by passes. */
function ladderCell(b, s) {
  const all = ladders(b, s);
  const bars = all.map((l) => `<a href='${casePage(l.id, s.name)}' title='${
    esc(`${l.title}: ${l.ran ? `by number of frames, ${rungWords(l)}` : l.own}`)}'>${rungBar(l)}</a>`).join('');
  const pass = all.reduce((n, l) => n + l.passed, 0);
  const of = all.reduce((n, l) => n + l.rungs.length, 0);
  const astray = all.reduce((n, l) => n + l.astray, 0);
  const warn = astray ? ` <a class=warn href='${solverPage(s.name)}#frames' title='${
    count(astray, 'failure')} at some other number of frames, of a motion that passes at its own'>⚠ ${astray}</a>` : '';
  return `<td class=ladders data-v=${pass}><div class=sets role=img aria-label='${
    pass} of ${of} runs at different numbers of frames pass'>${bars}</div><small class=muted>${pass} / ${of}${warn}</small></td>`;
}

function workaroundCell(s) {
  const n = s.workaround.filter((w, i) => w && s.outcomes[i] === 'pass').length;
  return `<td class=num data-v=${n}>${n ? `<a href='${solverPage(s.name)}#workarounds'>${n}</a>`
    : '<span class=muted>0</span>'}</td>`;
}

/** Solver `s`'s means over the cases it passes: the median time of a frame, over the lines of
 * code of its implementations. */
function meanCell(s) {
  const passed = (list) => list.filter((x, i) => x > 0 && s.outcomes[i] === 'pass');
  const [frames, lines] = [passed(s.frame), passed(s.loc)];
  if (!frames.length) return '<td class=num><span class=muted>–</span></td>';
  const over = `geometric mean over ${count(frames.length, 'case')}`;
  return `<td class='num stack' data-v=${geometricMean(frames)}><span title='${over}'>${
    secondsText(geometricMean(frames))}</span><span title='${over}'>${
    Math.round(geometricMean(lines))} <span class=muted>LOC</span></span></td>`;
}

function sizeCell(s) {
  if (!s.binary?.files) return '<td class=num><span class=muted>–</span></td>';
  return `<td class=num data-v=${s.binary.bytes} title='${count(s.binary.files, 'file')}'>${
    megabytesText(s.binary.bytes / 1e6)}</td>`;
}

// The outcomes cell's graph, a bar a case with no gap between them: grouped by outcome in the
// key's order and slowest first within each group, its time over all the case's frames (`seconds`)
// rising from the middle and its run's peak memory (`mb`) hanging from it, a case that was not run
// a stub each way.  Heights are logarithmic, on scales every solver shares (`sparkScale`), so rows
// compare.
// The cell's size is its canvas's, set in style.css (`--spark-h`).
// how opaque the memory below the middle is drawn, so it reads apart from the time above it
const SPARK_MEMORY_ALPHA = 0.5;
// each outcome group's place in the key, which orders a cell's bars
const GROUP_RANK = Object.fromEntries(GROUPS.map((g, j) => [g.key, j]));

// how tall the line of a case that was not run is, each way, in the page's pixels
const SPARK_STUB = 2;

/** The scales of the outcomes cells: from the least any solver took or used to the most, each
 * `[low, high]`. */
function sparkScale(b) {
  const over = (lists) => {
    const xs = lists.flat().filter((x) => x > 0);
    const [lo, hi] = [Math.min(...xs), Math.max(...xs)];
    return hi > lo ? [lo, hi] : [1, 1000];
  };
  return { t: over(b.ran.map((s) => s.seconds)), mb: over(b.ran.map((s) => s.mb)) };
}

/** Solver `s`'s cases' indices in the order its outcomes cell draws them. */
function sparkOrder(s) {
  const rank = s.outcomes.map((o) => GROUP_RANK[groupOf(o)]);
  const slow = (i) => s.seconds[i] ?? -1;
  return rank.map((r, i) => i).sort((i, j) => rank[i] - rank[j] || slow(j) - slow(i) || i - j);
}

/** Draws the outcomes cells' graphs on `canvases` (each naming its solver), and says of the case
 * pointed at in `tip`; a click opens it. */
function sparks(b, scale, canvases, tip) {
  const byName = Object.fromEntries(b.ran.map((s) => [s.name, s]));
  const cells = [...canvases].map((canvas) => {
    const s = byName[canvas.dataset.k];
    return { canvas, s, order: sparkOrder(s), lit: null };
  });
  // a height in [0, 1] of `x` between `lo` and `hi` on a logarithmic scale
  const frac = (x, [lo, hi]) => Math.min(1, Math.max(0,
    Math.log(Math.max(x, lo) / lo) / Math.log(hi / lo)));
  // the theme's colours and the pixel ratio, read once a full paint rather than on every hover
  let ink = null;

  function paint(cell) {
    const { canvas, s, order, lit } = cell;
    const { colours, fg, ratio } = ink;
    const W = canvas.width;
    const H = canvas.height;
    const ctx = canvas.getContext('2d');
    ctx.clearRect(0, 0, W, H);
    const px = Math.max(1, Math.round(ratio));
    // a hairline of surface along the middle, time above it and memory below
    const up = Math.round(H / 2) - Math.ceil(px / 2);
    const down = up + px;
    const n = order.length;
    // device-pixel edges, so neighbouring bars meet with no seam and no gap
    const edge = (j) => Math.floor((j * W) / n);
    order.forEach((i, j) => {
      const x = edge(j);
      const w = edge(j + 1) - x;
      if (w <= 0) return;
      const o = s.outcomes[i];
      ctx.globalAlpha = 1;
      ctx.fillStyle = colours[groupOf(o)];
      const stub = SPARK_STUB * px;
      const tall = (y, of, room) => (y == null ? stub : Math.max(stub, Math.round(frac(y, of) * room)));
      const above = tall(s.seconds[i], scale.t, up);
      ctx.fillRect(x, up - above, w, above);
      ctx.globalAlpha = SPARK_MEMORY_ALPHA;
      ctx.fillRect(x, down, w, tall(s.mb[i], scale.mb, H - down));
    });
    ctx.globalAlpha = 1;
    if (lit != null) {
      // the bar pointed at, marked at the top and the bottom
      const x = edge(lit);
      const w = Math.max(px, edge(lit + 1) - x);
      ctx.fillStyle = fg;
      ctx.fillRect(x, 0, w, px);
      ctx.fillRect(x, H - px, w, px);
    }
  }

  const hit = (cell, event) => {
    const box = cell.canvas.getBoundingClientRect();
    const j = Math.floor(((event.clientX - box.left) / box.width) * cell.order.length);
    return j >= 0 && j < cell.order.length ? j : null;
  };
  for (const cell of cells) {
    const { canvas, s } = cell;
    canvas.addEventListener('mousemove', (event) => {
      const j = hit(cell, event);
      if (j == null) { tip.hidden = true; return; }
      if (j !== cell.lit) {
        cell.lit = j;
        paint(cell);
        const i = cell.order[j];
        const ran = s.seconds[i] == null ? '' : `<div>time ${secondsText(s.seconds[i])} · memory ${
          megabytesText(s.mb[i])}</div>`;
        tip.innerHTML = `${caseHead(b.cases[i])}<div><strong>${outcomeText(s, i)}</strong></div>${ran}`;
      }
      tip.hidden = false;
      placeTip(tip, event);
    });
    canvas.addEventListener('mouseleave', () => {
      tip.hidden = true;
      if (cell.lit != null) { cell.lit = null; paint(cell); }
    });
    canvas.addEventListener('click', (event) => {
      const j = hit(cell, event);
      if (j != null) location.href = casePage(b.cases[cell.order[j]].id, s.name);
    });
  }
  function all() {
    const ratio = window.devicePixelRatio || 1;
    const fg = getComputedStyle(document.documentElement).getPropertyValue('--fg').trim();
    ink = { colours: markColours(), fg, ratio };
    for (const cell of cells) {
      cell.canvas.width = Math.round(cell.canvas.clientWidth * ratio);
      cell.canvas.height = Math.round(cell.canvas.clientHeight * ratio);
      paint(cell);
    }
  }
  all();
  matchMedia('(prefers-color-scheme: dark)').addEventListener('change', all);
}

/** A case, as a tooltip heads it: its title, and its id under it. */
const caseHead = (c) => `<b>${esc(c.title)}</b><span class=muted>${esc(c.id)} · ${esc(c.task)}</span>`;

/** What solver `s` had of case `i`, as a tooltip says it: its outcome, then its workaround and why
 * it was refused or failed. */
function outcomeText(s, i) {
  const extra = [s.workaround[i] && `† ${s.workaround[i]}`, s.why[i]].filter(Boolean).join(' · ');
  return `${esc(s.title)}: ${s.outcomes[i]}${extra ? ` <span class=muted>${esc(extra)}</span>` : ''}`;
}

// The strip: a column a case, grouped by category with a column's gap between them and each
// category's name above it where it fits; a row a solver.  Its cells are as
// large as keep it to one band, or where they would be under 10 px, it wraps into several.
function strip(b, canvas, tip) {
  const ran = b.ran;
  const ctx = canvas.getContext('2d');
  let layout = null;

  function plan(width) {
    ctx.font = '12px system-ui, sans-serif';
    const left = Math.ceil(Math.max(...ran.map((s) => ctx.measureText(s.title).width))) + 12;
    const columns = (cell) => Math.max(8, Math.floor((width - left) / cell));
    let best = null;
    for (const cell of [18, 16, 14, 12, 10, 8, 7, 6, 5, 4, 3, 2]) {
      const per = columns(cell);
      // each case's band and column, and each category's run of columns in each band it is in
      const at = [];
      const runs = [];
      let band = 0;
      let col = 0;
      for (const cat of b.categories) {
        if (col && col + 1 >= per) { band++; col = 0; }
        else if (col) col++;
        let run = null;
        for (const i of cat.cases) {
          if (col >= per) { band++; col = 0; }
          if (!run || run.band !== band) runs.push(run = { name: cat.name, band, col, span: 0 });
          run.span++;
          at[i] = [band, col++];
        }
      }
      // a row is never less than 10 px tall, so its solver's name fits beside it
      const row = Math.max(cell, 10);
      const bandHeight = 16 + ran.length * row + 10;
      best = { cell, row, per, left, at, runs, bands: band + 1, bandHeight };
      if (best.bands === 1 || (cell < 10 && best.bands * bandHeight <= 640)) break;
    }
    // the case at each band and column
    best.grid = new Map();
    best.at.forEach(([band, col], i) => best.grid.set(band * best.per + col, i));
    return best;
  }

  function paint() {
    const width = canvas.clientWidth;
    layout = plan(width);
    const { cell, row, left, at, runs, bands, bandHeight } = layout;
    const height = bands * bandHeight;
    const ratio = window.devicePixelRatio || 1;
    canvas.style.height = `${height}px`;
    canvas.width = Math.round(width * ratio);
    canvas.height = Math.round(height * ratio);
    ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
    ctx.clearRect(0, 0, width, height);
    const colours = markColours();
    const ink = getComputedStyle(canvas).color;
    const muted = getComputedStyle(document.documentElement).getPropertyValue('--muted').trim();
    ctx.font = `${Math.min(12, row)}px system-ui, sans-serif`;
    ctx.textBaseline = 'middle';
    ctx.fillStyle = ink;
    for (let band = 0; band < bands; band++) {
      const top = band * bandHeight + 16;
      ran.forEach((s, r) => ctx.fillText(s.title, 0, top + r * row + row / 2));
    }
    // each category's name over each of its runs, where it fits; a run continued from the band
    // before is marked so
    ctx.font = '12px system-ui, sans-serif';
    ctx.fillStyle = muted;
    ctx.textBaseline = 'alphabetic';
    runs.forEach((run, j) => {
      const label = j && runs[j - 1].name === run.name ? `${run.name} (continued)` : run.name;
      const fits = [label, run.name].find((t) => ctx.measureText(t).width <= (run.span + 1) * cell);
      if (fits) ctx.fillText(fits, left + run.col * cell, run.band * bandHeight + 12);
    });
    const gapX = cell >= 5 ? 1 : 0;
    for (const [i, [band, col]] of at.entries()) {
      const x = left + col * cell;
      const top = band * bandHeight + 16;
      ran.forEach((s, r) => {
        ctx.fillStyle = colours[groupOf(s.outcomes[i])];
        ctx.fillRect(x, top + r * row, cell - gapX, row - 1);
      });
    }
  }

  function hit(event) {
    if (!layout) return null;
    const box = canvas.getBoundingClientRect();
    const x = event.clientX - box.left - layout.left;
    const y = event.clientY - box.top;
    if (x < 0) return null;
    const band = Math.floor(y / layout.bandHeight);
    const row = Math.floor((y - band * layout.bandHeight - 16) / layout.row);
    if (row < 0 || row >= ran.length) return null;
    const i = layout.grid.get(band * layout.per + Math.floor(x / layout.cell));
    return i === undefined ? null : { i, row };
  }

  canvas.addEventListener('mousemove', (event) => {
    const h = hit(event);
    if (!h) { tip.hidden = true; return; }
    const c = b.cases[h.i];
    const lines = ran.map((s, r) => {
      const text = outcomeText(s, h.i);
      return r === h.row ? `<div><strong>${text}</strong></div>` : `<div>${text}</div>`;
    }).join('');
    tip.innerHTML = `${caseHead(c)}${lines}`;
    tip.hidden = false;
    placeTip(tip, event);
  });
  canvas.addEventListener('mouseleave', () => { tip.hidden = true; });
  canvas.addEventListener('click', (event) => {
    const h = hit(event);
    if (h) location.href = casePage(b.cases[h.i].id, ran[h.row].name);
  });
  new ResizeObserver(paint).observe(canvas);
  matchMedia('(prefers-color-scheme: dark)').addEventListener('change', paint);
}
