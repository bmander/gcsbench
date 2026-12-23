// The performance page: what each solver's runs cost, in one measure at a time (the median frame,
// the slowest frame, all of a case's frames, peak memory).  Every case's measure is a dot on one
// logarithmic axis, a row a solver, with a table of the same; then each solver against each other
// on the cases both pass, the medians by category and by task, the runs that cost most, and the
// solvers' sizes.  One row of filters above scopes all but the last, and is kept in the address.
// Solvers keep solvers.json's order, but for the strip's rows, which its header can put in order
// of their median.  From brep-bench's.
import { load, esc, casePage, solverPage, failed, secondsText, megabytesText, quantile, option,
         placeTip, GROUPS, groupOf, geometricMean, count } from './board.js';
import { sortable } from './sort.js';

const main = document.getElementById('performance');
load().then(start, (e) => failed(main, e));

// a frame longer than this is seen as a stutter: a screen draws sixty in a second
const SMOOTH = 1 / 60;

// What can be measured of a run: each reads one of a solver's lists (board.js), a value a case.
// `least` and `most` head the summary's ends, `top` the runs that cost most; `smooth` is whether
// it is held against SMOOTH, and `additive` whether a total means anything.
const timeTick = (x) => (x < 0.001 ? `${Number((x * 1e6).toPrecision(1))} µs`
  : x < 1 ? `${Number((x * 1000).toPrecision(1))} ms` : `${Math.round(x)} s`);
const mbTick = (x) => (x < 1000 ? `${x} MB` : `${x / 1000} GB`);
const time = { text: secondsText, tick: timeTick, least: 'fastest', most: 'slowest' };
const METRICS = [
  {
    ...time, key: 'frame', label: 'time a frame', top: 'The cases with the slowest frames',
    smooth: true,
    about: `Each dot is the median time of one case's frames. A case that is solved once has one
      frame.`,
  },
  {
    ...time, key: 'slowest', label: 'slowest frame', top: 'The slowest single frames',
    smooth: true,
    about: `Each dot is the longest any one frame of a case took: a motion whose frames are quick
      but for one still stutters there.`,
  },
  {
    ...time, key: 'seconds', label: 'time over all frames', top: 'The cases that took longest',
    additive: true,
    about: `Each dot is the time of all of one case's frames together, at the case's own number of
      them.`,
  },
  {
    key: 'mb', label: 'peak memory', text: megabytesText, tick: mbTick, least: 'least',
    most: 'most', top: 'The runs that held the most memory',
    about: `Each dot is the most memory one case's runner held resident at once, with the runtime
      it runs on: Node and Python hold more before they solve anything than a compiled runner
      does.`,
  },
];

const WHICH = [['', 'every case it ran'], ['pass', 'the cases it passes']];

const passes = (s, i) => s.outcomes[i] === 'pass';
const ascending = (list) => list.sort((x, y) => x - y);
const nothing = '<td class="muted empty">·</td>';

function start(b) {
  const params = new URLSearchParams(location.search);
  const state = {
    metric: METRICS.find((m) => m.key === params.get('m')) || METRICS[0],
    which: params.get('which') === 'pass' ? 'pass' : '',
    cat: b.categories.some((c) => c.key === params.get('cat')) ? params.get('cat') : '',
    // the strip's rows: the board's order, or by their median
    order: params.get('order') === 'median' ? 'median' : '',
  };
  main.innerHTML = `
    <div class=controls>
      <select name=metric aria-label='Measure'>
        ${METRICS.map((m) => option(m.key, m.label, state.metric.key)).join('')}</select>
      <select name=which aria-label='Which cases'>
        ${WHICH.map(([v, l]) => option(v, l, state.which)).join('')}</select>
      <select name=cat aria-label='Category'>${option('', 'every category', state.cat)}
        ${b.categories.map((c) => option(c.key, `${c.name} (${c.cases.length})`, state.cat))
          .join('')}</select>
    </div>
    ${machines(b)}
    <div id=figures></div>
    <div class=tip hidden></div>`;
  const figures = main.querySelector('#figures');
  const tip = main.querySelector('.tip');

  // the strip is drawn to the page's width, and again when that changes (not its height, which
  // each drawing changes)
  let redraw = null;
  let width = null;
  new ResizeObserver(([entry]) => {
    if (entry.contentRect.width === width) return;
    width = entry.contentRect.width;
    if (redraw) redraw();
  }).observe(figures);

  function address() {
    const p = new URLSearchParams();
    if (state.metric !== METRICS[0]) p.set('m', state.metric.key);
    if (state.which) p.set('which', state.which);
    if (state.cat) p.set('cat', state.cat);
    if (state.order) p.set('order', state.order);
    const query = p.toString();
    history.replaceState(null, '', query ? `?${query}` : location.pathname);
  }

  function update() {
    address();
    const m = state.metric;
    const indices = b.cases.filter((c) => !state.cat || c.category === state.cat).map((c) => c.i);
    // each solver's cases in the filter that it has a measure of
    const rows = b.ran.map((s) => ({ s, at: indices.filter((i) => s[m.key][i] != null
      && (!state.which || passes(s, i))) }));
    figures.innerHTML = `${rows.some((r) => r.at.length) ? `
      <h2>By solver <span class=order role=group aria-label='Order the solvers'>${
        [['', 'as on the board'], ['median', `by median ${m.label}`]].map(([v, l]) => `<button type=button
        class=chip data-order='${v}' aria-pressed=${state.order === v}>${esc(l)}</button>`)
        .join('')}</span></h2>
      <p class=muted>${m.about} The scale is logarithmic.${m.smooth ? ` The dashed line is a 60th of
        a second, the time a screen allows a frame that is dragged smoothly.` : ''} Over the dots,
        a faint box spans the middle half of the cases each solver passes, with their median across
        it, and its whiskers reach the furthest of those within 1.5 times the box's width. A case
        whose first frame had no answer in time has no dot. Point at a dot for its case, or open
        it.</p>
      <p class=legend>${GROUPS.filter((g) => rows.some(({ s, at }) =>
        at.some((i) => groupOf(s.outcomes[i]) === g.key))).map((g) =>
        `<span class=key><span class='${g.key} dot'></span>${esc(g.label)}</span>`).join('')}<span
        class=key><span class=tick></span>median of the passed</span></p>
      <div class='perf-strip cases'></div>
      ${summary(rows, m)}
      <h2>Solver against solver</h2>${versus(b.ran, indices, m)}
      <h2>By category and task</h2>${byGroup(b, rows, m)}
      <h2>${esc(m.top)}</h2>${top(b, rows, m)}`
      : '<p class=muted>No solver ran any case in this selection.</p>'}${sizes(b)}`;
    sortable(figures);
    const holder = figures.querySelector('.perf-strip.cases');
    redraw = holder ? () => strip(b, ordered(rows, state.order, m), m, holder, tip) : null;
    if (redraw) redraw();
  }

  // the strip's order changes only the strip
  main.addEventListener('click', (event) => {
    const button = event.target.closest('button[data-order]');
    if (!button) return;
    state.order = button.dataset.order;
    address();
    for (const other of figures.querySelectorAll('button[data-order]')) {
      other.setAttribute('aria-pressed', String(other.dataset.order === state.order));
    }
    if (redraw) redraw();
  });

  main.addEventListener('change', (event) => {
    const el = event.target;
    if (el.name === 'metric') state.metric = METRICS.find((m) => m.key === el.value);
    else if (el.name === 'which') state.which = el.value;
    else if (el.name === 'cat') state.cat = el.value;
    else return;
    update();
  });
  update();
}

/** The measures `m` of the cases at `at` that solver `s` passes, least first. */
const passed = ({ s, at }, m) => ascending(at.filter((i) => passes(s, i)).map((i) => s[m.key][i]));

// The strip's rows in `order`: the board's, or by the median the strip marks, least first, the
// solvers with none last.
function ordered(rows, order, m) {
  if (order !== 'median') return rows;
  const median = new Map(rows.map((r) => [r, quantile(passed(r, m), 0.5) ?? Infinity]));
  return [...rows].sort((p, q) => (median.get(p) === median.get(q) ? 0 : median.get(p) - median.get(q)));
}

// A column's shading: washes a value from green at the least of `values` through amber to red at
// the greatest, on a logarithmic scale.
function shading(values) {
  const known = values.filter((x) => x != null).map(Math.log);
  const [lo, hi] = [Math.min(...known), Math.max(...known)];
  return (x) => {
    if (x == null || !(hi > lo)) return '';
    const t = (Math.log(x) - lo) / (hi - lo);
    const [from, to, part] = t < 0.5 ? ['--best', '--m-refused', t * 2]
      : ['--m-refused', '--m-failed', t * 2 - 1];
    return ` style='background: color-mix(in srgb, color-mix(in srgb, var(${to}) ${
      Math.round(100 * part)}%, var(${from})) 35%, transparent)'`;
  };
}

// The table beside the strip, which says in numbers what it draws, over the cases each solver
// passes, whatever the filter.
function summary(measured, m) {
  const rows = measured.map((r) => ({ s: r.s, xs: passed(r, m) }));
  // the columns washed, each a value a row
  const columns = [
    m.additive && ((xs) => (xs.length ? xs.reduce((n, x) => n + x, 0) : null)),
    (xs) => xs[0], (xs) => quantile(xs, 0.5), (xs) => quantile(xs, 0.9), (xs) => xs.at(-1),
  ].filter(Boolean).map((value) => {
    const values = rows.map(({ xs }) => value(xs));
    return { values, style: shading(values) };
  });
  return `<div class=scroll><table><tr><th>solver</th><th class=num title='the cases it passes'>cases</th>
    ${m.additive ? '<th class=num>total</th>' : ''}<th class=num>${m.least}</th>
    <th class=num>median</th><th class=num title='nine cases in ten have no more'>90th
    percentile</th><th class=num>${m.most}</th>${m.smooth ? `<th class=num
    title='how many of them take no more than a 60th of a second'>within 1/60 s</th>` : ''}</tr>${
    rows.map(({ s, xs }, r) => {
      const smooth = xs.filter((x) => x <= SMOOTH).length;
      return `<tr><td><a href='${solverPage(s.name)}'>${esc(s.title)}</a></td>
        <td class=num>${xs.length}</td>${columns.map(({ values, style }) => (values[r] == null
          ? '<td class=num><span class=muted>–</span></td>'
          : `<td class=num data-v=${values[r]}${style(values[r])}>${m.text(values[r])}</td>`)).join('')}${
        m.smooth ? `<td class=num data-v=${xs.length ? smooth / xs.length : ''}>${smooth} <span
          class=muted>/ ${xs.length}</span></td>` : ''}</tr>`;
    }).join('')}</table></div>
    <p class=muted>The table counts only the cases each solver passes, which are not the same ones:
      the comparison below is over cases in common. Each shaded column runs from green at its least
      to red at its greatest, on a logarithmic scale.</p>`;
}

// The ticks of a logarithmic axis from 10^lo to 10^hi: each power of ten, and 2 and 5 times it
// where the axis spans few enough of them to have room.
function logTicks(lo, hi) {
  const steps = hi - lo > 2.5 ? [1] : [1, 2, 5];
  const out = [];
  for (let d = Math.floor(lo); d <= Math.ceil(hi); d++) {
    for (const f of steps) {
      const v = Number((f * 10 ** d).toPrecision(1));
      if (Math.log10(v) >= lo - 1e-9 && Math.log10(v) <= hi + 1e-9) out.push(v);
    }
  }
  return out;
}

// How far in from the left a strip's axis starts: past the widest solver's name, as drawn.
function labelWidth(names) {
  const measure = document.createElement('canvas').getContext('2d');
  measure.font = '13px system-ui, sans-serif';
  return Math.ceil(Math.max(...names.map((n) => measure.measureText(n).width))) + 14;
}

// An axis's grid lines at `ticks`, from `top` down to its labels at the foot of `height`.
function grid(ticks, x, top, height, tick) {
  return ticks.flatMap((v) => [
    `<line class=grid x1=${x(v)} x2=${x(v)} y1=${top} y2=${height - 22} />`,
    `<text class=axis x=${x(v)} y=${height - 6} text-anchor=middle>${tick(v)}</text>`]);
}

// Every case a dot, a row a solver, on one logarithmic axis that does not move with the filters.
function strip(b, rows, m, holder, tip) {
  const all = b.ran.flatMap((s) => s[m.key]).filter((x) => x != null);
  const lo = Math.log10(Math.min(...all)) - 0.08;
  const hi = Math.max(lo + 0.5, Math.log10(Math.max(...all)) + 0.08);
  const width = Math.max(holder.clientWidth, 360);
  const left = labelWidth(rows.map((r) => r.s.title));
  const right = 16;
  const rowHeight = 44;
  const top = 4;
  const height = top + rows.length * rowHeight + 26;
  const x = (v) => left + (Math.log10(v) - lo) / (hi - lo) * (width - left - right);
  // a dot's place across its row: the same for a case in every row, so a case lines up
  const jitter = (i) => ((Math.imul(i + 1, 2654435761) >>> 0) / 2 ** 32) * 2 - 1;
  const dots = [];
  const medians = [];
  const out = grid(logTicks(lo, hi), x, top, height, m.tick);
  if (m.smooth) out.push(`<line class=smooth x1=${x(SMOOTH)} x2=${x(SMOOTH)} y1=${top} y2=${height - 22} />`);
  rows.forEach((row, r) => {
    const { s, at } = row;
    const mid = top + r * rowHeight + rowHeight / 2;
    out.push(`<a href='${solverPage(s.name)}'><text class=name x=${left - 10} y=${mid}
      text-anchor=end dominant-baseline=middle>${esc(s.title)}</text></a>`);
    for (const i of at) {
      const dot = { s, i, v: s[m.key][i], cx: x(s[m.key][i]), cy: mid + jitter(i) * (rowHeight / 2 - 7) };
      dots.push(dot);
      out.push(`<circle class='${groupOf(s.outcomes[i])}' cx=${dot.cx.toFixed(1)}
        cy=${dot.cy.toFixed(1)} r=4 />`);
    }
    // a ghost of a box and whiskers over the cases it passes, as the table counts them
    const xs = passed(row, m);
    if (!xs.length) return;
    const [q1, median, q3] = [0.25, 0.5, 0.75].map((q) => quantile(xs, q));
    const reach = (q3 / q1) ** 1.5;
    const inside = xs.filter((v) => v >= q1 / reach && v <= q3 * reach);
    const [low, high] = [inside[0], inside.at(-1)];
    const h = rowHeight / 2 - 3;
    medians.push(`${s.title}: median ${m.text(median)}`);
    out.push(`<g class=ghost><line x1=${x(low)} x2=${x(q1)} y1=${mid} y2=${mid} />
      <line x1=${x(q3)} x2=${x(high)} y1=${mid} y2=${mid} />
      <line x1=${x(low)} x2=${x(low)} y1=${mid - h / 2} y2=${mid + h / 2} />
      <line x1=${x(high)} x2=${x(high)} y1=${mid - h / 2} y2=${mid + h / 2} />
      <rect x=${x(q1)} y=${mid - h} width=${Math.max(x(q3) - x(q1), 1)} height=${2 * h} rx=2 />
      </g><line class=median x1=${x(median)} x2=${x(median)} y1=${mid - h} y2=${mid + h} />`);
  });
  holder.innerHTML = `<svg width=${width} height=${height} role=img aria-label='${esc(
    `Each case's ${m.label}, a row a solver, with a box and whiskers over the cases each passes. `
    + `${medians.join('; ')}. The table below gives more.`)}'>
    ${out.join('')}<circle class=hl r=7 visibility=hidden /></svg>`;
  const svg = holder.querySelector('svg');
  const ring = svg.querySelector('.hl');
  let hit = null;
  const leave = () => {
    hit = null;
    ring.setAttribute('visibility', 'hidden');
    tip.hidden = true;
    svg.style.cursor = '';
  };
  svg.addEventListener('pointermove', (event) => {
    const box = svg.getBoundingClientRect();
    const px = event.clientX - box.left;
    const py = event.clientY - box.top;
    const row = rows[Math.floor((py - top) / rowHeight)];
    // the nearest dot in the row, within reach
    const far = (d) => (d.cx - px) ** 2 + (d.cy - py) ** 2;
    const near = dots.filter((d) => d.s === row?.s && far(d) < 24 * 24).sort((p, q) => far(p) - far(q));
    if (!near.length || px < left - 8) { leave(); return; }
    [hit] = near;
    ring.setAttribute('cx', hit.cx);
    ring.setAttribute('cy', hit.cy);
    ring.setAttribute('visibility', 'visible');
    svg.style.cursor = 'pointer';
    const c = b.cases[hit.i];
    tip.innerHTML = `<b>${esc(m.text(hit.v))}</b><span>${esc(hit.s.title)} · ${
      esc(hit.s.outcomes[hit.i])}</span><div>${esc(c.title)}</div><span class=muted>${
      esc(c.id)} · ${esc(c.task)}${c.frames > 1 ? `, ${c.frames} frames` : ''}</span>`;
    tip.hidden = false;
    placeTip(tip, event);
  });
  svg.addEventListener('pointerleave', leave);
  svg.addEventListener('click', () => { if (hit) location.href = casePage(b.cases[hit.i].id, hit.s.name); });
}

// A ratio as a cell shows it: 26×, 2.3×, 0.42×, 0.04×.
function times(r) {
  if (r >= 10) return `${Math.round(r)}×`;
  if (r >= 1) return `${r.toFixed(1)}×`;
  return `${r.toPrecision(r >= 0.1 ? 2 : 1)}×`;
}

// A wash for a cell, from how far a ratio is from 1 (a factor of 10 to the `t`): blue where the
// row's solver takes less, orange where it takes more, none near even.
function diverging(t) {
  const a = Math.abs(t);
  if (a < 0.05) return '';
  const strength = a < 0.3 ? 14 : a < 0.7 ? 26 : a < 1.3 ? 40 : 55;
  return `background: color-mix(in srgb, var(${t < 0 ? '--m-pass' : '--slower'}) ${strength}%,
    transparent)`;
}

// Each solver against each other, over the cases both pass: the geometric mean of the row
// solver's measure over the column solver's.  Comparing on the same cases is what makes the
// numbers comparable at all: each solver passes different ones.
function versus(ran, indices, m) {
  const cell = (s, other) => {
    if (s === other) return nothing;
    const ratios = indices.filter((i) => passes(s, i) && passes(other, i)
      && s[m.key][i] != null && other[m.key][i] != null).map((i) => s[m.key][i] / other[m.key][i]);
    if (!ratios.length) return nothing;
    const r = geometricMean(ratios);
    const words = `${s.title} takes ${times(r)} the ${m.label} ${other.title} takes, over the `
      + `${count(ratios.length, 'case')} both pass`;
    return `<td class=num data-v=${r} style='${diverging(Math.log10(r))}' title='${esc(words)}'>${times(r)}
      <small class=muted>${ratios.length}</small></td>`;
  };
  const keys = [[-1.5, '20×'], [-1, '5×'], [-0.5, '2×'], [0, 'even'], [0.5, '2×'], [1, '5×'],
                [1.5, '20×']].map(([t, label]) => `<span class=swatch style='${diverging(t)}'>${
                  label}</span>`).join('');
  return `<p class=muted>Each cell is the row solver's ${esc(m.label)} as a multiple of the column
    solver's, the geometric mean over the cases both pass (how many, under it).</p>
    <p class=legend>row takes less ${keys} row takes more</p>
    <div class=scroll><table class=versus><tr><th></th>${ran.map((s) =>
      `<th class=num>${esc(s.title)}</th>`).join('')}</tr>${ran.map((s) => `<tr><th scope=row>${
      esc(s.title)}</th>${ran.map((other) => cell(s, other)).join('')}</tr>`).join('')}</table></div>`;
}

// Each category's and each task's median for each solver, washed blue the greater it is, on the
// strip's scale.
function byGroup(b, rows, m) {
  const all = b.ran.flatMap((s) => s[m.key]).filter((x) => x != null).map(Math.log);
  const [lo, hi] = [Math.min(...all), Math.max(...all)];
  const wash = (v) => `background: color-mix(in srgb, var(--m-pass) ${
    Math.round(4 + 46 * (Math.log(v) - lo) / (hi - lo || 1))}%, transparent)`;
  const line = (name, query, own) => {
    const cells = rows.map(({ s, at }) => {
      const xs = ascending(at.filter((i) => own(b.cases[i])).map((i) => s[m.key][i]));
      const median = quantile(xs, 0.5);
      return median == null ? nothing : `<td class=num data-v=${median} style='${wash(median)}'
        title='${esc(`${s.title}: median ${m.text(median)} over ${count(xs.length, 'case')}`)}'>${
        m.text(median)}</td>`;
    });
    return cells.every((c) => c === nothing) ? ''
      : `<tr><th scope=row><a href='explore.html?${query}'>${esc(name)}</a></th>${cells.join('')}</tr>`;
  };
  return `<p class=muted>The median ${esc(m.label)} of each solver's cases in each category, and of
    each kind of task, washed deeper the greater it is. Each is over the cases that solver ran, so
    two in one row may be over different ones.</p>
    <div class=scroll><table class=versus data-nosort><tr><th></th>${rows.map(({ s }) =>
      `<th class=num>${esc(s.title)}</th>`).join('')}</tr>${b.categories.map((c) =>
      line(c.name, `cat=${c.key}`, (x) => x.category === c.key)).join('')}${
      [...new Set(b.cases.map((c) => c.task))].map((task) =>
        line(task, `task=${task}`, (x) => x.task === task)).join('')}</table></div>`;
}

// The twenty runs that cost most, of every solver.
function top(b, rows, m) {
  const runs = rows.flatMap(({ s, at }) => at.map((i) => ({ s, i, v: s[m.key][i] })))
    .sort((x, y) => y.v - x.v).slice(0, 20);
  return `<div class=scroll><table><tr><th>case</th><th>solver</th><th class=num>${
    esc(m.label)}</th><th>outcome</th></tr>${runs.map(({ s, i, v }) => `<tr><td class=case>
      <a href='${casePage(b.cases[i].id, s.name)}'>${esc(b.cases[i].title)}</a><small>${
      esc(b.cases[i].id)}</small></td><td>${esc(s.title)}</td><td class=num data-v=${v}>${m.text(v)}</td>
      <td class='cell ${s.outcomes[i]}'>${s.outcomes[i]}</td></tr>`).join('')}</table></div>`;
}

// Which machine each solver's last run was made on: its measures are that machine's.
function machines(b) {
  const groups = new Map();
  for (const s of b.ran) {
    const h = `${s.host.processor}, ${s.host.cores} cores (${s.host.system})`;
    groups.set(h, [...(groups.get(h) ?? []), s.title]);
  }
  return `<p class=muted>Measured on ${[...groups].map(([h, names]) => esc(h)
    + (groups.size > 1 ? ` (${names.map(esc).join(', ')})` : '')).join('; ')}.</p>`;
}

// The size of each solver, a dot a solver on one logarithmic axis, and a table of the same with
// the files it counts.  Of the solver, not of a case: the filters do not touch it.
function sizes(b) {
  const rows = b.ran.filter((s) => s.binary?.files);
  if (!rows.length) return '';
  const mb = (s) => s.binary.bytes / 1e6;
  const lo = Math.log10(Math.min(...rows.map(mb))) - 0.15;
  const hi = Math.max(lo + 1, Math.log10(Math.max(...rows.map(mb))) + 0.15);
  const left = labelWidth(rows.map((s) => s.title));
  const width = 720;
  const right = 90;
  const rowHeight = 28;
  const height = rows.length * rowHeight + 26;
  const x = (v) => left + (Math.log10(v) - lo) / (hi - lo) * (width - left - right);
  const out = grid(logTicks(lo, hi), x, 0, height, mbTick);
  rows.forEach((s, r) => {
    const mid = r * rowHeight + rowHeight / 2;
    out.push(`<text class=name x=${left - 10} y=${mid} text-anchor=end
      dominant-baseline=middle>${esc(s.title)}</text>`,
      `<circle class=pass cx=${x(mb(s))} cy=${mid} r=5 style='fill-opacity:1' />`,
      `<text class=axis x=${x(mb(s)) + 10} y=${mid} dominant-baseline=middle>${
        megabytesText(mb(s))}</text>`);
  });
  return `<h2>Binary size</h2>
    <p class=muted>The size on disk of each solver as built for its last run, without the runtime it
      runs on (Node, Python) or the system's own libraries. A Rust or C++ runner's is its whole
      executable, with its implementations of the cases compiled in. The scale is logarithmic.</p>
    <div class=perf-strip><svg viewBox='0 0 ${width} ${height}' style='max-width:${width}px;
      width:100%' role=img aria-label='${esc(rows.map((s) => `${s.title}: ${megabytesText(mb(s))}`)
        .join('; '))}'>${out.join('')}</svg></div>
    <div class=scroll><table><tr><th>solver</th><th class=num>size</th><th>files</th></tr>${
      rows.map((s) => `<tr><td><a href='${solverPage(s.name)}'>${esc(s.title)}</a></td>
        <td class=num data-v=${s.binary.bytes}>${megabytesText(mb(s))}</td><td class='muted why'>${
        s.binary.of.map((f) => `<code>${esc(f)}</code>`).join(', ')}</td></tr>`).join('')}</table></div>`;
}
