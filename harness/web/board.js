// What the board's pages share: board.json read into cases and solvers, and the pieces they draw.
// From brep-bench's.  board.json's form is site.py's `board_data`.  Solvers keep solvers.json's
// order everywhere: the board ranks nothing.

// best first, as run.py has them
export const OUTCOMES = ['pass', 'refused', 'unsolved', 'jumped', 'wrong', 'crashed', 'timeout',
                         'missing'];

// The colour groups of the bars and the strip: jumped, wrong, crashed and timeout share one red
// there, and are counted apart in words.
export const GROUPS = [
  { key: 'pass', label: 'pass', of: ['pass'] },
  { key: 'refused', label: 'refused: it cannot state the case', of: ['refused'] },
  { key: 'unsolved', label: 'unsolved: it says it found nothing', of: ['unsolved'] },
  { key: 'failed', label: 'jumped, wrong, crashed or timed out',
    of: ['jumped', 'wrong', 'crashed', 'timeout'] },
  { key: 'missing', label: 'missing (no implementation yet)', of: ['missing'] },
];
const GROUP = {};
for (const g of GROUPS) for (const o of g.of) GROUP[o] = g.key;
export const groupOf = (outcome) => GROUP[outcome];

export const esc = (s) => String(s).replace(/[&<>"']/g, (c) => (
  { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

// a case's page, showing `solver`'s entry if one is named
export const casePage = (id, solver) => `cases/${id}.html${
  solver ? `#k=${encodeURIComponent(solver)}` : ''}`;
export const solverPage = (name) => `solver.html?k=${encodeURIComponent(name)}`;

/** The value a fraction `q` of the way up `sorted` (ascending), or null for an empty list. */
export function quantile(sorted, q) {
  return sorted.length ? sorted[Math.max(0, Math.ceil(q * sorted.length) - 1)] : null;
}

/** The geometric mean of `xs`, each above 0; null if there are none. */
export const geometricMean = (xs) => (xs.length
  ? Math.exp(xs.reduce((s, x) => s + Math.log(x), 0) / xs.length) : null);

/** A select's option, picked when its value is `chosen`. */
export const option = (value, label, chosen) =>
  `<option value='${esc(value)}'${value === chosen ? ' selected' : ''}>${esc(label)}</option>`;

/** `n` of `what`, in the plural but for one. */
export const count = (n, what) => `${n} ${what}${n === 1 ? '' : 's'}`;

/** Places a shown tooltip beside the pointer, kept inside the window. */
export function placeTip(tip, event) {
  const pad = 14;
  tip.style.left = `${Math.min(event.clientX + pad, innerWidth - tip.offsetWidth - 8)}px`;
  tip.style.top = `${event.clientY + pad + tip.offsetHeight > innerHeight
    ? event.clientY - tip.offsetHeight - pad : event.clientY + pad}px`;
}

/** board.json, read: `cases` (in the board's order, each with its index `i`), `categories` (each
 * with its cases' indices), `solvers` (every one; those with results carry `outcomes`, `seconds`
 * (its time over all of a case's frames), `frame` (the median of a frame), `slowest`, `mb`, `why`,
 * `workaround`, `elegance`, `loc`, `ladder` ([frames, outcome] at each number tried, fewest
 * first) and `fewest`, one entry a case, null where there is none) and `ran` (those with
 * results). */
export async function load() {
  const response = await fetch('board.json');
  if (!response.ok) throw new Error(`board.json: ${response.status}`);
  const b = await response.json();
  const cases = b.cases.map((c, i) => ({ i, ...c }));
  const categories = Object.entries(b.categories).map(([key, name]) => (
    { key, name, cases: cases.filter((c) => c.category === key).map((c) => c.i) }));
  const solvers = b.solvers.map((s) => ({ ...s, ...b.results[s.name] }));
  return { repo: b.repo, cases, categories, solvers, ran: solvers.filter((s) => s.outcomes) };
}

/** A time in seconds, as a table shows it: 42 ns, 4.2 µs, 420 µs, 3.7 ms, 420 ms, 4.21 s, 12.3 s,
 * 2.1 min. */
export function secondsText(x) {
  if (x == null) return '–';
  if (x < 0.000001) return `${Number((x * 1e9).toPrecision(2))} ns`;
  if (x < 0.001) return `${Number((x * 1e6).toPrecision(2))} µs`;
  if (x < 0.01) return `${Number((x * 1000).toPrecision(2))} ms`;
  if (x < 1) return `${Math.round(x * 1000)} ms`;
  if (x < 60) return x < 10 ? `${x.toFixed(2)} s` : `${x.toFixed(1)} s`;
  return `${(x / 60).toFixed(1)} min`;
}

/** Megabytes, as a table shows them: 0.52 MB, 4.2 MB, 245 MB, 1.24 GB. */
export function megabytesText(x) {
  if (x == null) return '–';
  if (x < 1) return `${x.toFixed(2)} MB`;
  if (x < 10) return `${x.toFixed(1)} MB`;
  return x < 1000 ? `${Math.round(x)} MB` : `${(x / 1000).toFixed(2)} GB`;
}

/** How many of the cases at `indices` (every case if omitted) solver `s` has of each outcome. */
export function tally(s, indices = s.outcomes.keys()) {
  const t = Object.fromEntries(OUTCOMES.map((o) => [o, 0]));
  for (const i of indices) t[s.outcomes[i]]++;
  return t;
}

/** A tally in words, outcome by outcome, leaving out the ones that are none. */
export const words = (t) => OUTCOMES.filter((o) => t[o]).map((o) => `${t[o]} ${o}`).join(', ');

/** A tally as a bar: a segment a colour group, as long as its count. */
export function bar(t) {
  const parts = GROUPS.map((g) => [g, g.of.reduce((n, o) => n + t[o], 0)]).filter(([, n]) => n);
  const spans = parts.map(([g, n]) =>
    `<span class=${g.key} style='flex-grow:${n}' title='${n} ${esc(g.key)}'></span>`).join('');
  return `<div class=bar role=img aria-label='${esc(words(t))}'>${spans}</div>`;
}

/** Solver `s`'s motions at other numbers of frames (SPEC.md, "The fewest frames"): for each case
 * that is one, the outcome at each number tried, fewest first. One it refused or has not
 * implemented is so at every number. `astray` is at how many it failed where the case's own
 * number passes. */
export function ladders(b, s) {
  return b.cases.filter((c) => c.counts.length).map((c) => {
    const own = s.outcomes[c.i];
    const rungs = s.ladder[c.i] ?? c.counts.map((n) => [n, own]);
    const passed = rungs.filter(([, o]) => o === 'pass').length;
    return { ...c, own, rungs, passed, ran: s.ladder[c.i] != null, fewest: s.fewest[c.i],
             astray: own === 'pass' ? rungs.length - passed : 0 };
  });
}

/** A motion's numbers of frames as a bar standing up: a segment a number, the most at the foot. */
export const rungBar = (l) => `<span class=set>${[...l.rungs].reverse().map(([, o]) =>
  `<span class=${groupOf(o)}></span>`).join('')}</span>`;

/** What a motion's bar says, in words. */
export const rungWords = (l) => l.rungs.map(([n, o]) => `${n}: ${o}`).join(', ');

/** The key to the bars' colours. */
export const legend = () => GROUPS.map((g) =>
  `<span class=key><span class=${g.key}></span>${esc(g.label)}</span>`).join('');

/** A mark's colour for an outcome, read from the stylesheet (it changes with the theme). */
export function markColours() {
  const style = getComputedStyle(document.documentElement);
  return Object.fromEntries(GROUPS.map((g) => [g.key, style.getPropertyValue(`--m-${g.key}`).trim()]));
}

/** Says on the page that the board could not be read. */
export function failed(where, error) {
  where.innerHTML = `<p>The board could not be read: ${esc(error.message)}. Its pages read
    <code>board.json</code> beside them, so they must be served over HTTP (for one made locally,
    <code>python3 -m http.server -d site</code>).</p>`;
}
