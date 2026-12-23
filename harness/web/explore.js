// The explorer: every case, a row each, and each shown solver's outcome of it, filtered by words,
// category, task, a view, and each solver's outcome.  What it shows is in the address, so a view
// can be linked to.  From brep-bench's.
import { load, tally, words, bar, legend, esc, casePage, solverPage, failed, secondsText,
         megabytesText, option, groupOf, rungWords } from './board.js';
import { sortButton, compare, next, rank } from './sort.js';

const main = document.getElementById('explore');
load().then(start, (e) => failed(main, e));

// what a solver's column can be filtered to
const FILTERS = [
  ['', 'any'],
  ['pass', 'pass'],
  ['not-pass', 'not pass'],
  ['refused', 'refused'],
  ['unsolved', 'unsolved'],
  ['failed', 'jumped, wrong, crashed or timeout'],
  ['jumped', 'jumped'],
  ['wrong', 'wrong'],
  ['crashed', 'crashed'],
  ['timeout', 'timeout'],
  ['missing', 'missing'],
  ['workaround', 'workaround †'],
];
const FILTER_LABEL = Object.fromEntries(FILTERS);
// whether solver `s`'s outcome of case `i` is one its column's `filter` admits
function admits(filter, s, i) {
  const o = s.outcomes[i];
  switch (filter) {
    case '': return true;
    case 'workaround': return !!s.workaround[i];
    case 'not-pass': return o !== 'pass';
    case 'failed': return groupOf(o) === 'failed';
    default: return o === filter;
  }
}

const VIEWS = [
  ['', 'every case'],
  ['nopass', 'where no solver passes'],
  ['onepass', 'where one solver alone passes'],
  ['differ', 'where the shown solvers differ'],
  ['workaround', 'with a workaround'],
];

function start(b) {
  const byName = Object.fromEntries(b.ran.map((s) => [s.name, s]));
  const hay = b.cases.map((c) => `${c.id} ${c.title} ${c.task}`.toLowerCase());
  const tasks = {};
  for (const c of b.cases) tasks[c.task] = (tasks[c.task] || 0) + 1;

  // the state, read from the address
  const params = new URLSearchParams(location.search);
  const state = {
    q: params.get('q') || '',
    cats: new Set(params.getAll('cat')),
    tasks: new Set(params.getAll('task')),
    view: VIEWS.some(([v]) => v === params.get('view')) ? params.get('view') : '',
    // what a cell shows: its outcome, or what the run cost (its colour is the outcome's)
    cells: ['time', 'memory', 'frames'].includes(params.get('cells')) ? params.get('cells') : '',
    shown: params.get('show')
      ? params.get('show').split(',').filter((n) => byName[n])
      : b.ran.map((s) => s.name),
    filters: new Map(),
    // the column the rows are sorted by, as the address has it: 'case' or a solver's name, '-'
    // before it for descending; '' for the cases' order
    sort: params.get('sort') || '',
  };
  const sortedBy = () => state.sort.replace(/^-/, '');
  if (sortedBy() !== 'case' && !byName[sortedBy()]) state.sort = '';
  // which way the column `key` is sorted: ascending, descending or none
  const orderOf = (key) => (state.sort === key ? 'ascending'
    : state.sort === `-${key}` ? 'descending' : 'none');
  for (const [key, value] of params) {
    if (key.startsWith('f.') && byName[key.slice(2)] && FILTER_LABEL[value] !== undefined) {
      state.filters.set(key.slice(2), value);
    }
  }

  function address() {
    const p = new URLSearchParams();
    if (state.q) p.set('q', state.q);
    for (const c of state.cats) p.append('cat', c);
    for (const t of state.tasks) p.append('task', t);
    if (state.view) p.set('view', state.view);
    if (state.cells) p.set('cells', state.cells);
    if (state.sort) p.set('sort', state.sort);
    if (state.shown.length !== b.ran.length) p.set('show', state.shown.join(','));
    for (const [s, f] of state.filters) if (f && state.shown.includes(s)) p.set(`f.${s}`, f);
    const s = p.toString();
    history.replaceState(null, '', s ? `?${s}` : location.pathname);
  }

  main.innerHTML = `
    <div class=controls>
      <input type=search placeholder='Search titles, ids and tasks' aria-label='Search'
        value='${esc(state.q)}'>
      <select data-add=cat aria-label='Add a category'><option value=''>category…</option>
        ${b.categories.map((c) => option(c.key, `${c.name} (${c.cases.length})`)).join('')}</select>
      <select data-add=task aria-label='Add a task'><option value=''>task…</option>
        ${Object.entries(tasks).map(([t, n]) => option(t, `${t} (${n})`)).join('')}</select>
      <select name=view aria-label='View'>
        ${VIEWS.map(([v, l]) => option(v, l, state.view)).join('')}</select>
      <select name=cells aria-label='What a cell shows'>
        ${option('', 'cells: outcome', state.cells)}${option('time', 'cells: time a frame', state.cells)}
        ${option('memory', 'cells: memory', state.cells)}${option('frames', 'cells: fewest frames', state.cells)}
      </select>
    </div>
    <div class=columns role=group aria-label='Solvers shown'><span class=muted>Solvers:</span>
      ${b.ran.map((s) => `<button type=button class=chip data-solver='${esc(s.name)}'
        aria-pressed=${state.shown.includes(s.name)}>${esc(s.title)}</button>`).join('')}</div>
    <div class=active></div>
    <p class=found></p>
    <div class=table-frame><table class=explore><thead></thead><tbody></tbody></table></div>
    <p class=legend>${legend()}</p>
    <p class=muted>A cell's outcome links to the solver's answer; point at it for why, or how long
      it took. The other choices of <em>cells</em> show the median time of a frame, the most
      memory the run used, or the fewest frames from which every number tried passes, coloured by
      outcome; <a href='performance.html'>Performance</a> compares the first two. † marks a result reached by working around something the solver lacks. Choose
      solvers above to compare only them: <em>where the shown solvers differ</em> then lists the
      cases they do not agree on.</p>`;

  const search = main.querySelector('input[type=search]');
  const active = main.querySelector('.active');
  const found = main.querySelector('.found');
  const frame = main.querySelector('.table-frame');
  const thead = main.querySelector('thead');
  const tbody = main.querySelector('tbody');

  let matched = [];
  let shown = [];

  function filter() {
    shown = state.shown.map((n) => byName[n]);
    const terms = state.q.toLowerCase().split(/\s+/).filter(Boolean);
    const solverFilters = shown.map((s) => [s, state.filters.get(s.name) || ''])
      .filter(([, f]) => f);
    matched = b.cases.filter((c) => {
      const i = c.i;
      if (state.cats.size && !state.cats.has(c.category)) return false;
      if (state.tasks.size && !state.tasks.has(c.task)) return false;
      for (const w of terms) if (!hay[i].includes(w)) return false;
      for (const [s, f] of solverFilters) if (!admits(f, s, i)) return false;
      switch (state.view) {
        case 'nopass': return !b.ran.some((s) => s.outcomes[i] === 'pass');
        case 'onepass': return b.ran.filter((s) => s.outcomes[i] === 'pass').length === 1;
        case 'differ': {
          const seen = new Set(shown.map((s) => s.outcomes[i]).filter((o) => o !== 'missing'));
          return seen.size > 1;
        }
        case 'workaround': return shown.some((s) => s.workaround[i]);
        default: return true;
      }
    }).map((c) => c.i);
    sort();
  }

  // the matched cases in the order of the column sorted by: a case by its title, a solver's
  // column by what its cells show (an outcome in the outcomes' order, or what the run cost),
  // its blanks last; ties keep the cases' order
  function sort() {
    const by = sortedBy();
    if (by !== 'case' && !state.shown.includes(by)) state.sort = '';
    if (!state.sort) return;
    const s = byName[by];
    const list = { time: s?.frame, memory: s?.mb, frames: s?.fewest }[state.cells];
    const key = by === 'case' ? (i) => b.cases[i].title
      : list ? (i) => list[i] : (i) => rank(s.outcomes[i]);
    const keys = [];
    for (const i of matched) keys[i] = key(i);
    const dir = orderOf(by) === 'descending' ? -1 : 1;
    matched.sort((x, y) => compare(keys[x], keys[y], dir));
  }

  function chips() {
    const out = [];
    for (const c of state.cats) out.push(['cat', c, `category: ${c}`]);
    for (const t of state.tasks) out.push(['task', t, `task: ${t}`]);
    for (const s of state.shown) {
      const f = state.filters.get(s);
      if (f) out.push(['filter', s, `${byName[s].title}: ${FILTER_LABEL[f]}`]);
    }
    active.innerHTML = out.map(([kind, value, label]) => `<button type=button class=chip
      data-remove='${kind}' data-value='${esc(value)}' title='Remove'>${esc(label)}</button>`)
      .join('') + (out.length || state.q || state.view
      ? `<a href='explore.html' class=muted>clear everything</a>` : '');
    active.hidden = !out.length && !state.q && !state.view;
  }

  function head() {
    const select = (s) => `<select data-filter='${esc(s.name)}' aria-label='${esc(s.title)}: outcome'>
      ${FILTERS.map(([v, l]) => option(v, l, state.filters.get(s.name) || '')).join('')}</select>`;
    const tallies = shown.map((s) => {
      const t = tally(s, matched);
      return `<th class=k title='${esc(words(t))}'>${bar(t)}${t.pass} of ${matched.length}
        </th>`;
    }).join('');
    const sorted = (key) => (orderOf(key) === 'none' ? '' : ` aria-sort=${orderOf(key)}`);
    const button = (key, label) => sortButton(label, orderOf(key), ` data-sort='${esc(key)}'`);
    thead.innerHTML = `<tr><th class=case${sorted('case')}>case ${
      button('case', 'case')}</th>${shown.map((s) => `<th class=k${sorted(s.name)}>
      <a href='${solverPage(s.name)}'>${esc(s.title)}</a> ${button(s.name, s.title)}<br>${
      select(s)}</th>`).join('')}</tr>
      <tr class=tally><th class='case muted'>pass</th>${tallies}</tr>`;
    frame.style.setProperty('--head', `${thead.rows[0].offsetHeight}px`);
  }

  // the rows in sight, and a spacer above and below for the rest
  let rowHeight = 48;
  let drawn = '';
  function body(force) {
    const top = frame.scrollTop - thead.offsetHeight;
    const first = Math.max(0, Math.floor(top / rowHeight) - 10);
    const last = Math.min(matched.length, Math.ceil((top + frame.clientHeight) / rowHeight) + 10);
    const key = `${first}:${last}`;
    if (!force && key === drawn) return;
    drawn = key;
    const span = shown.length + 1;
    const spacer = (rows) => (rows ? `<tr class=spacer aria-hidden=true><td colspan=${span}
      style='height:${rows * rowHeight}px'></td></tr>` : '');
    const rows = [];
    for (let j = first; j < last; j++) rows.push(row(b.cases[matched[j]]));
    tbody.innerHTML = spacer(first) + rows.join('') + spacer(matched.length - last);
    const one = tbody.querySelector('tr:not(.spacer)');
    if (one) {
      const h = one.getBoundingClientRect().height;
      if (h && Math.abs(h - rowHeight) > 0.5) { rowHeight = h; body(true); }
    }
  }

  function row(c) {
    const { i } = c;
    const cells = shown.map((s) => {
      const o = s.outcomes[i];
      if (o === 'missing') return `<td class='cell missing' title='${esc(s.title)}: no implementation yet'>–</td>`;
      const wa = s.workaround[i];
      const rungs = s.ladder[i];
      const tip = [`${s.title}: ${o}`, wa && `workaround: ${wa}`, s.why[i],
                   s.frame[i] != null && `${secondsText(s.frame[i])} a frame`,
                   s.mb[i] != null && megabytesText(s.mb[i]),
                   rungs && `by number of frames, ${rungWords({ rungs })}`].filter(Boolean).join(' · ');
      const shows = { time: () => secondsText(s.frame[i]), memory: () => megabytesText(s.mb[i]),
                      frames: () => (rungs ? s.fewest[i] ?? 'none' : '–') }[state.cells]?.() ?? o;
      return `<td class='cell ${o}' title='${esc(tip)}'><a href='${casePage(c.id, s.name)}'>${shows}${
        wa ? ' <span class=wa>†</span>' : ''}</a></td>`;
    }).join('');
    return `<tr><td class=case><div class=cc><div><a class=t href='${casePage(c.id)}'
      title='${esc(c.title)}'>${esc(c.title)}</a><small>${esc(c.category)} · ${esc(c.task)}${
      c.frames > 1 ? ` · ${c.frames} frames` : ''}</small></div></div></td>${cells}</tr>`;
  }

  function update() {
    filter();
    chips();
    head();
    found.textContent = `${matched.length} of ${b.cases.length} cases`;
    drawn = '';
    body(true);
    address();
  }

  let typing = 0;
  search.addEventListener('input', () => {
    clearTimeout(typing);
    typing = setTimeout(() => { state.q = search.value.trim(); frame.scrollTop = 0; update(); }, 120);
  });
  main.addEventListener('change', (event) => {
    const el = event.target;
    if (el.dataset.add === 'cat' && el.value) state.cats.add(el.value);
    else if (el.dataset.add === 'task' && el.value) state.tasks.add(el.value);
    else if (el.name === 'view') state.view = el.value;
    else if (el.name === 'cells') state.cells = el.value;
    else if (el.dataset.filter) state.filters.set(el.dataset.filter, el.value);
    else return;
    if (el.dataset.add) el.value = '';
    frame.scrollTop = 0;
    update();
  });
  main.addEventListener('click', (event) => {
    const el = event.target.closest('button');
    if (!el) return;
    if (el.dataset.solver) {
      const name = el.dataset.solver;
      const on = state.shown.includes(name);
      if (on && state.shown.length === 1) return;
      state.shown = on ? state.shown.filter((n) => n !== name)
        : b.ran.map((s) => s.name).filter((n) => n === name || state.shown.includes(n));
      el.setAttribute('aria-pressed', String(!on));
    } else if (el.dataset.sort) {
      const key = el.dataset.sort;
      state.sort = { ascending: key, descending: `-${key}` }[next(orderOf(key))] || '';
      frame.scrollTop = 0;
    } else if (el.dataset.remove === 'cat') state.cats.delete(el.dataset.value);
    else if (el.dataset.remove === 'task') state.tasks.delete(el.dataset.value);
    else if (el.dataset.remove === 'filter') state.filters.delete(el.dataset.value);
    else return;
    update();
  });
  frame.addEventListener('scroll', () => requestAnimationFrame(() => body(false)));
  new ResizeObserver(() => body(false)).observe(frame);
  update();
}
