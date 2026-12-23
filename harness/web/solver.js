// A solver's page (solver.html?k=NAME): what it is, its outcomes by category, its motions at other
// numbers of frames, its refusals by reason, what it failed, what it worked around, and how long it
// took.  From brep-bench's page of a kernel.
import { load, tally, bar, legend, esc, casePage, solverPage, OUTCOMES, failed, secondsText,
         megabytesText, quantile, groupOf, ladders, count } from './board.js';
import { sortable } from './sort.js';

const main = document.getElementById('solver');
load().then(draw, (e) => failed(main, e));

function draw(b) {
  const name = new URLSearchParams(location.search).get('k');
  const s = b.solvers.find((x) => x.name === name);
  if (!s) {
    main.innerHTML = `<h1>Solvers</h1>${name ? `<p>No solver is called ${esc(name)}.</p>` : ''}
      <ul>${b.solvers.map((x) => `<li><a href='${solverPage(x.name)}'>${esc(x.title)}</a></li>`)
        .join('')}</ul>`;
    return;
  }
  document.title = `${s.title} · gcsbench`;
  let out = `<h1>${esc(s.title)}</h1>
    <p class=muted>written in ${esc(s.backend)} · its cases written in ${esc(s.frontend)} ·
      license ${esc(s.license)} · <a href='${esc(s.url)}'>home page</a></p>
    ${s.used_by.length ? `<p>Used in ${esc(s.used_by.join(', '))}.</p>` : ''}`;
  if (!s.outcomes) {
    main.innerHTML = `${out}<p>Awaiting an implementation: none of its cases has been written yet.</p>`;
    return;
  }
  const t = tally(s);
  const had = OUTCOMES.filter((o) => t[o]);
  const explore = (extra) => `explore.html?${new URLSearchParams(extra)}`;
  const counted = (o, n, extra = {}) => (n
    ? `<a href='${explore({ ...extra, [`f.${s.name}`]: o })}'>${n}</a>` : '<span class=muted>·</span>');
  const heads = had.map((o) => `<th class=num>${o}</th>`).join('');
  const row = (label, cases, extra) => {
    const ct = tally(s, cases);
    return `<tr${extra ? '' : ' data-fixed'}><td>${label}</td><td class='num muted'>${cases.length}</td>
      <td data-v=${ct.pass / cases.length}>${bar(ct)}</td>${had.map((o) =>
      `<td class=num data-v=${ct[o]}>${counted(o, ct[o], extra)}</td>`).join('')}</tr>`;
  };
  const all = b.cases.map((c) => c.i);
  out += `<p class=muted>${esc(s.version)} · run ${esc(s.run)}</p>
    <div class=scroll><table><tr><th>category</th><th class=num>cases</th><th>outcomes</th>${heads}</tr>
    ${row('every case', all)}${b.categories.map((c) => row(
      `<a href='${explore({ cat: c.key })}'>${esc(c.name)}</a>`, c.cases, { cat: c.key })).join('')}</table></div>
    <p class=legend>${legend()}</p>`;

  const link = (i) => `<a href='${casePage(b.cases[i].id, s.name)}'>${esc(b.cases[i].title)}</a>
    <small>${esc(b.cases[i].id)}</small>`;
  const cell = (o) => `<td class='cell ${o}'>${o}</td>`;

  // the motions at other numbers of frames; the refused are listed below, with why
  const run = ladders(b, s).filter((l) => l.ran);
  const steps = Math.max(0, ...run.map((l) => l.rungs.length));
  out += '<h2 id=frames>Frame counts</h2>';
  out += run.length ? `<p class=muted>Each motion and each edit it ran, at every number of frames
    tried, fewest and so in the largest steps first. The case's outcome is that at its own number,
    outlined. ⚠ marks one that passes there and fails at another.</p>
    <div class=scroll><table data-nosort><tr><th>case</th><th class=num>fewest</th>
    <th colspan=${steps}>outcome at each number of frames</th></tr>${run.map((l) =>
      `<tr><td class=case>${link(l.i)}</td><td class=num>${l.fewest ?? '–'}${
        l.astray ? ' <span class=warn>⚠</span>' : ''}</td>${l.rungs.map(([n, o]) =>
        `<td class='cell ${o}${n === l.frames ? ' own' : ''}'>${o}<small>${n}</small></td>`).join('')}</tr>`)
      .join('')}</table></div>` : '<p class=muted>None run.</p>';

  // the cases of `texts` grouped by text, the commonest first
  const grouped = (cases, texts) => {
    const by = new Map();
    for (const i of cases) by.set(texts[i], [...(by.get(texts[i]) ?? []), i]);
    return [...by].sort((x, y) => y[1].length - x[1].length || x[0].localeCompare(y[0])).map(
      ([why, own]) => `<details><summary>${own.length} × <span style='font-weight:normal'>${
        esc(why || '(no reason given)')}</span></summary><ul>${own.map((i) =>
        `<li>${link(i)}${s.outcomes[i] === 'refused' ? '' : ` <span class=muted>${s.outcomes[i]}</span>`}</li>`).join('')}</ul></details>`).join('');
  };
  const refused = all.filter((i) => s.outcomes[i] === 'refused');
  out += `<h2>Refused</h2>${refused.length ? `<p class=muted>${count(refused.length, 'case')}, by
    the reason given.</p>${grouped(refused, s.why)}` : '<p class=muted>Nothing.</p>'}`;

  const bad = all.filter((i) => ['unsolved', 'failed'].includes(groupOf(s.outcomes[i])));
  out += `<h2>Unsolved, jumped, wrong, crashed or timed out</h2>${bad.length ? `<div class=scroll>
    <table><tr><th>case</th><th>outcome</th><th>why</th></tr>${bad.map((i) =>
      `<tr><td class=case>${link(i)}</td>${cell(s.outcomes[i])}<td class=why>${esc(s.why[i])}</td></tr>`)
      .join('')}</table></div>` : '<p class=muted>Nothing.</p>'}`;

  const worked = all.filter((i) => s.workaround[i]);
  out += `<h2 id=workarounds>Workarounds</h2>${worked.length ? `<p class=muted>Results reached by
    working around something the solver lacks, by what was done.</p>${grouped(worked, s.workaround)}`
    : '<p class=muted>None.</p>'}`;

  const neat = all.filter((i) => s.elegance[i]);
  if (neat.length) {
    out += `<h2 id=elegance>Elegance</h2><p class=muted>Implementations that show the solver at its
      best.</p><div class=scroll><table><tr><th>case</th><th>why</th></tr>${neat.map((i) =>
      `<tr><td class=case>${link(i)}</td><td class=why>${esc(s.elegance[i])}</td></tr>`).join('')}</table></div>`;
  }

  const timed = all.filter((i) => s.seconds[i] != null);
  if (timed.length) {
    const median = (list) => quantile(list.filter((x) => x != null).sort((x, y) => x - y), 0.5);
    const slowest = [...timed].sort((x, y) => s.frame[y] - s.frame[x]).slice(0, 10);
    out += `<h2>Times and memory</h2><p class=muted>${
      secondsText(timed.reduce((n, i) => n + s.seconds[i], 0))} over the frames of
      ${count(timed.length, 'case')}. The median case takes ${secondsText(median([...s.frame]))} a
      frame and ${megabytesText(median([...s.mb]))} at its peak. Loading the case is left out of
      the time, and none of it is graded. <a href='performance.html'>Performance</a> sets it beside
      the other solvers'.</p>
      <div class=scroll><table><tr><th>slowest</th><th class=num>time a frame</th>
      <th class=num>all its frames</th><th class=num>memory</th><th>outcome</th></tr>${slowest.map((i) =>
      `<tr><td class=case>${link(i)}</td><td class=num data-v=${s.frame[i]}>${secondsText(s.frame[i])}</td>
        <td class=num data-v=${s.seconds[i]}>${secondsText(s.seconds[i])}</td>
        <td class=num data-v='${s.mb[i] ?? ''}'>${megabytesText(s.mb[i])}</td>${cell(s.outcomes[i])}</tr>`).join('')}</table></div>`;
  }
  main.innerHTML = out;
  sortable(main);
  // drawn after the page loaded: a section the address names (#frames) is scrolled to now
  if (location.hash) document.getElementById(location.hash.slice(1))?.scrollIntoView();
}
