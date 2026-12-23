// A case page's viewer: a solver's answer played over the true one, frame by frame, and a strip for each
// solver of how far every frame is from the answer.
//
// What is drawn comes from the case's scene (site.py): `truth[k]` and a solver's `frames[k - 1].at` say
// where each named thing stands, as a list of numbers: one a number, two a point of the plane, three a
// point in space, seven a part. Frame 0 is the start. A plane figure is drawn as one in space seen
// square on, so there is one viewer for all three categories.
import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { Line2 } from 'three/addons/lines/Line2.js';
import { LineGeometry } from 'three/addons/lines/LineGeometry.js';
import { LineMaterial } from 'three/addons/lines/LineMaterial.js';

const $ = (id) => document.getElementById(id);
const box = $('viewer');
const scene = await (await fetch(box.dataset.scene)).json();
const flat = Object.values(scene.start).every((v) => v.length < 3)
  && Object.values(scene.shapes).every((s) => (s.poles ?? [[0]]).flat(s.degrees.length - 1)[0].length < 3);
const last = scene.truth.length - 1;
const state = { solver: null, frame: last };
// what picks a solver: its cells of the table of results, and its button
const picks = [...document.querySelectorAll('[data-k]:not(section)')];

// ---- the stage

const dark = matchMedia('(prefers-color-scheme: dark)');
const ink = (name) => getComputedStyle(document.documentElement).getPropertyValue(name).trim();
// a part's colour, by its place in the case: three hues a reader of any colour vision can tell apart
const PARTS = () => (dark.matches ? ['#338ced', '#e76624', '#00a888'] : ['#257de0', '#f47230', '#00b894']);

const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
renderer.setPixelRatio(devicePixelRatio);
box.append(renderer.domElement);
const world = new THREE.Scene();
world.add(new THREE.HemisphereLight('#ffffff', '#9a9aa5', 2.4));
const sun = new THREE.DirectionalLight('#ffffff', 1.6);
world.add(sun);
const drawn = new THREE.Group();
world.add(drawn);

const bounds = new THREE.Box3();
for (const at of [...scene.truth, ...scene.path]) reach(at);
for (const shape of scene.draw.still ?? []) bounds.expandByObject(new THREE.Mesh(shaped(shape)));
for (const p of (scene.draw.lines ?? []).flat()) if (typeof p[0] === 'number') bounds.expandByPoint(place(p));
scene.moving.forEach((moving, k) => {
  for (const [name, s] of Object.entries(scene.shapes)) {
    const on = s.on ? pose(scene.truth[k][s.on]) : new THREE.Matrix4();
    for (const row of sampled(name, moving)) for (const p of row) bounds.expandByPoint(p.applyMatrix4(on));
  }
});
const middle = bounds.getCenter(new THREE.Vector3());
const radius = Math.max(bounds.getSize(new THREE.Vector3()).length() / 2, scene.size / 10);
const camera = new THREE.OrthographicCamera(-1, 1, 1, -1, -20 * radius, 20 * radius);
camera.up.set(0, 0, 1);
if (flat) camera.up.set(0, 1, 0);
camera.position.copy(middle).add(flat ? new THREE.Vector3(0, 0, 1) : new THREE.Vector3(1.1, -1.9, 1).normalize());
camera.position.sub(middle).multiplyScalar(4 * radius).add(middle);
const controls = new OrbitControls(camera, renderer.domElement);
controls.target.copy(middle);
controls.enableRotate = !flat;
controls.update();
if (flat) controls.mouseButtons.LEFT = THREE.MOUSE.PAN;
if (flat) controls.touches.ONE = THREE.TOUCH.PAN;
controls.addEventListener('change', render);

/** Past this many points their names and dots would cover the figure. */
const named = Object.keys(scene.truth[0]).length <= 30;

/** The radius of a circle or a ball about `c`: a number the solver finds, by its name, a point it goes
 * through, or a number the case gives. */
function radiusOf(at, r, c) {
  if (typeof r === 'number') return r;
  return at[r].length === 1 ? at[r][0] : place(at[r]).distanceTo(traced(at, c));
}

function reach(at) {
  for (const [c, r] of scene.draw.circles ?? []) {
    const wide = radiusOf(at, r, c);
    if (typeof c !== 'string') continue; // a circle that is held may be far larger than the figure
    for (const way of [-wide, wide]) bounds.expandByPoint(place(at[c]).add(new THREE.Vector3(way, way, 0)));
  }
  for (const [c, r] of scene.draw.balls ?? []) {
    const wide = radiusOf(at, r, c);
    for (const way of [-wide, wide]) bounds.expandByPoint(place(at[c]).add(new THREE.Vector3(way, way, way)));
  }
  for (const [name, v] of Object.entries(at)) {
    if (v.length === 1) continue;
    if (v.length < 7) bounds.expandByPoint(place(v));
    else for (const p of corners(name)) bounds.expandByPoint(p.applyMatrix4(pose(v)));
  }
}

function corners(part) {
  return scene.parts[part].flatMap(({ box: b, ...round }) => {
    const [c] = Object.values(round);
    if (c) return [c.slice(0, 3), c.slice(3, 6)].filter((p) => p.length === 3).map((p) => new THREE.Vector3(...p));
    return [0, 1, 2, 3, 4, 5, 6, 7].map((i) => new THREE.Vector3(b[i & 1 ? 3 : 0], b[i & 2 ? 4 : 1], b[i & 4 ? 5 : 2]));
  });
}

/** A point as it is drawn: from the case's `about`, if it says one, since a graphics card has seven digits. */
function place(v) {
  const [x, y, z] = scene.draw.about ?? [0, 0, 0];
  return new THREE.Vector3(v[0] - x, v[1] - y, (v[2] ?? 0) - z);
}

function pose([x, y, z, qw, qx, qy, qz]) {
  const turn = new THREE.Quaternion(qx, qy, qz, qw).normalize();
  return new THREE.Matrix4().compose(new THREE.Vector3(x, y, z), turn, new THREE.Vector3(1, 1, 1));
}

function resize() {
  const { clientWidth: w, clientHeight: h } = box;
  renderer.setSize(w, h);
  const half = 1.12 * Math.max(flat ? bounds.getSize(new THREE.Vector3()).y / 2 : radius * 0.95,
    (flat ? bounds.getSize(new THREE.Vector3()).x / 2 : radius) * h / w);
  Object.assign(camera, { left: -half * w / h, right: half * w / h, top: half, bottom: -half });
  camera.updateProjectionMatrix();
  draw();
}

// ---- drawing one frame

let labels = [];

function draw() {
  drawn.traverse((o) => { o.geometry?.dispose(); o.material?.dispose(); });
  drawn.clear();
  labels = [];
  const { frame } = state;
  const truth = scene.truth[frame];
  const answer = frame ? answers()[frame - 1]?.at : truth;
  const moving = frame ? answers()[frame - 1]?.moving : scene.moving[0];
  still();
  for (const f of scene.draw.floor ?? []) floor(f);
  for (const tracer of scene.draw.trace ?? []) {
    if (scene.path.length) polyline(scene.path.map((at) => traced(at, tracer)), '--muted', 1, 0.8);
    const run = answers().slice(0, frame).map((f) => f.at && traced(f.at, tracer));
    if (frame) polyline([traced(scene.truth[0], tracer), ...run.filter(Boolean)], '--accent', 1.5, 0.7);
  }
  if (scene.task !== 'diagnose') figure(truth, true, scene.moving[frame]);
  if (answer) {
    figure(answer, false, moving);
    // where it strayed: from each thing to where it should be
    for (const name of Object.keys(truth)) {
      if (truth[name].length === 1) continue;
      const [is, should] = [place(answer[name]), place(truth[name])];
      if (is.distanceTo(should) > scene.near * scene.size) polyline([is, should], '--m-failed', 2, 1);
    }
  }
  if (scene.pointer && frame) ring(traced(truth, scene.pointer));
  say();
  render();
}

/** What never moves: the case's own surroundings, and the curves and surfaces that are held. */
function still() {
  const colour = PARTS()[1];
  for (const shape of scene.draw.still ?? []) {
    const geometry = shaped(shape);
    drawn.add(new THREE.Mesh(geometry, new THREE.MeshLambertMaterial({ color: colour, transparent: true, opacity: 0.35, side: THREE.DoubleSide, depthWrite: false })));
    drawn.add(new THREE.LineSegments(new THREE.EdgesGeometry(geometry, 30), new THREE.LineBasicMaterial({ color: ink('--fg'), transparent: true, opacity: 0.35 })));
  }
  for (const [name, s] of Object.entries(scene.shapes)) if (s.poles && !s.on) freeform(name, {}, new THREE.Matrix4(), '--fg', 2, 0.7, colour);
}

/** A curve or a surface, where `on` puts it. A surface is a sheet with the lines its parameters run along. */
function freeform(name, moving, on, tone, width, opacity, colour) {
  const rows = sampled(name, moving);
  for (const row of rows) for (const p of row) p.applyMatrix4(on);
  if (rows.length === 1 && scene.shapes[name].pipe) {
    const pipe = new THREE.TubeGeometry(new THREE.CatmullRomCurve3(rows[0]), 96, scene.shapes[name].pipe, 32);
    drawn.add(new THREE.Mesh(pipe, new THREE.MeshLambertMaterial({ color: colour, transparent: true, opacity: 0.5 })));
  }
  if (rows.length === 1) return polyline(rows[0], tone, width, opacity);
  const [n, m] = [rows.length, rows[0].length];
  const geometry = new THREE.BufferGeometry().setFromPoints(rows.flat());
  const index = [];
  for (let i = 0; i + 1 < n; i++) {
    for (let j = 0; j + 1 < m; j++) {
      const a = i * m + j;
      index.push(a, a + m, a + 1, a + 1, a + m, a + m + 1);
    }
  }
  geometry.setIndex(index);
  geometry.computeVertexNormals();
  if (colour) drawn.add(new THREE.Mesh(geometry, new THREE.MeshLambertMaterial({ color: colour, transparent: true, opacity: 0.45, side: THREE.DoubleSide, depthWrite: false })));
  for (let i = 0; i < n; i += 4) polyline(rows[i], tone, 1, i % (n - 1) ? 0.35 : 0.8);
  for (let j = 0; j < m; j += 4) polyline(rows.map((r) => r[j]), tone, 1, j % (m - 1) ? 0.35 : 0.8);
}

/** The points a shape is drawn through: one row for a curve, and for a surface a row for each place along u. */
function sampled(name, moving) {
  const s = scene.shapes[name];
  const poles = s.poles ?? moving[name];
  const curve = s.degrees.length === 1;
  const rows = curve ? [poles] : poles;
  const weights = s.weights ? (curve ? [s.weights] : s.weights) : rows.map((r) => r.map(() => 1));
  const [knots, degree] = [s.knots.at(-1), s.degrees.at(-1)];
  const lifted = rows.map((r, i) => r.map((p, j) => [...p.map((x) => x * weights[i][j]), weights[i][j]]));
  const along = lifted.map((r) => spread(knots, curve ? 48 : 12).map((t) => deBoor(degree, knots, r, t)));
  const flatten = ([...p]) => { const w = p.pop(); return place(p.map((x) => x / w)); };
  if (curve) return [along[0].map(flatten)];
  return spread(s.knots[0], 12).map((u) => along[0].map((_, j) => flatten(deBoor(s.degrees[0], s.knots[0], along.map((r) => r[j]), u))));
}

/** `count` places in each stretch between knots, and the last knot. */
function spread(knots, count) {
  const own = [...new Set(knots)];
  return [...own.slice(1).flatMap((b, i) => Array.from({ length: count }, (_, k) => own[i] + (b - own[i]) * k / count)), own.at(-1)];
}

function deBoor(p, knots, poles, t) {
  let i = p;
  while (i < poles.length - 1 && t >= knots[i + 1]) i++;
  const d = poles.slice(i - p, i + 1);
  for (let r = 1; r <= p; r++) {
    for (let j = p; j >= r; j--) {
      const [a, b] = [knots[i - p + j], knots[i + 1 + j - r]];
      const w = (t - a) / (b - a);
      d[j] = d[j].map((x, k) => (1 - w) * d[j - 1][k] + w * x);
    }
  }
  return d[p];
}

function figure(at, ghost, moving) {
  const tone = ghost ? '--muted' : '--accent';
  const [width, opacity] = ghost ? [5, 0.3] : [2.5, 1];
  for (const [a, b] of scene.draw.lines ?? []) polyline([traced(at, a), traced(at, b)], tone, width, opacity);
  if (scene.draw.water) surface(at, tone, width, opacity);
  for (const [c, r] of scene.draw.circles ?? []) {
    const o = traced(at, c);
    const wide = radiusOf(at, r, c);
    polyline(Array.from({ length: 97 }, (_, i) => new THREE.Vector3(
      o.x + wide * Math.cos(i * Math.PI / 48), o.y + wide * Math.sin(i * Math.PI / 48), o.z)), tone, width, opacity);
  }
  for (const [c, r] of scene.draw.balls ?? []) {
    const ball = new THREE.Mesh(new THREE.SphereGeometry(radiusOf(at, r, c), 32, 20), new THREE.MeshLambertMaterial({
      color: ghost ? ink('--muted') : PARTS()[0], transparent: true, opacity: ghost ? 0.25 : 0.7, depthWrite: !ghost }));
    ball.position.copy(place(at[c]));
    drawn.add(ball);
  }
  for (const [name, s] of Object.entries(scene.shapes)) {
    if (s.poles && !s.on) continue;
    const on = s.on ? pose(at[s.on]) : new THREE.Matrix4();
    const colour = s.on && !ghost ? PARTS()[Object.keys(at).indexOf(s.on) % 3] : null;
    freeform(name, moving, on, s.on && !ghost ? '--fg' : tone, width, opacity, colour);
  }
  Object.entries(at).forEach(([name, v], i) => {
    if (v.length === 7) return solid(name, v, PARTS()[i % 3], ghost);
    if (v.length === 1) return;
    if (!ghost) {
      if (named) dot(place(v), tone);
      if (named) labels.push([name, place(v)]);
    }
  });
}

function solid(name, v, colour, ghost) {
  const part = new THREE.Group();
  for (const shape of scene.parts[name]) {
    const geometry = shaped(shape);
    if (!ghost) part.add(new THREE.Mesh(geometry, new THREE.MeshLambertMaterial({ color: colour, side: shape.sheet ? THREE.DoubleSide : THREE.FrontSide })));
    const edges = new THREE.EdgesGeometry(geometry, 30);
    const line = new THREE.LineBasicMaterial({ color: ghost ? ink('--muted') : ink('--fg'), transparent: true, opacity: ghost ? 0.8 : 0.35 });
    part.add(new THREE.LineSegments(edges, line));
  }
  part.applyMatrix4(pose(v));
  drawn.add(part);
}

/** The surface of the water in a box that stands on its own origin, up to the height a case names. On each of the three
 * faces that meet there it runs from the edge along one axis, or what that edge leads to, to the edge along another. */
function surface(at, tone, width, opacity) {
  const [box, ...rest] = scene.draw.water, level = at[rest.pop()][0], frame = pose(at[box]);
  const edges = rest.map((long, i) => new THREE.Vector3().setComponent(i, long));
  const rise = edges.map((edge) => edge.clone().transformDirection(frame).z * edge.length());
  const share = (left, k) => Math.min(1, Math.max(0, left / rise[k]));
  const corner = ([i, j, k]) => new THREE.Vector3().addScaledVector(edges[i], share(level, i))
    .addScaledVector(edges[j], share(level - rise[i], j)).addScaledVector(edges[k], share(level - rise[i] - rise[j], k)).applyMatrix4(frame);
  const ring = [[0, 1, 2], [1, 0, 2], [1, 2, 0], [2, 1, 0], [2, 0, 1], [0, 2, 1], [0, 1, 2]].map(corner);
  polyline(ring, tone, width, opacity);
  const geometry = new THREE.BufferGeometry().setFromPoints([1, 2, 3, 4].flatMap((i) => [ring[0], ring[i], ring[i + 1]]));
  drawn.add(new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({ color: ink(tone), side: THREE.DoubleSide, transparent: true,
    opacity: 0.2, depthWrite: false })));
}

/** The body of one entry of [parts] or of `still` (SPEC.md, "A case"). */
function shaped({ box: b, ball, sheet, ...round }) {
  if (sheet) {
    const geometry = new THREE.BufferGeometry();
    geometry.setAttribute('position', new THREE.Float32BufferAttribute([0, 1, 2, 0, 2, 3].flatMap((i) => [sheet[2 * i], sheet[2 * i + 1], 0]), 3));
    geometry.computeVertexNormals();
    return geometry;
  }
  if (b) {
    const geometry = new THREE.BoxGeometry(b[3] - b[0], b[4] - b[1], b[5] - b[2]);
    return geometry.translate((b[0] + b[3]) / 2, (b[1] + b[4]) / 2, (b[2] + b[5]) / 2);
  }
  if (ball) return new THREE.SphereGeometry(ball[3], 32, 20).translate(...ball.slice(0, 3));
  const [[kind, c]] = Object.entries(round);
  const [from, to] = [new THREE.Vector3(...c.slice(0, 3)), new THREE.Vector3(...c.slice(3, 6))];
  const way = to.clone().sub(from);
  const up = new THREE.Vector3(0, 1, 0);
  if (kind === 'ring') {
    const geometry = new THREE.TorusGeometry(c[6], c[7], 20, 64).rotateX(Math.PI / 2);
    geometry.applyQuaternion(new THREE.Quaternion().setFromUnitVectors(up, way.normalize()));
    return geometry.translate(...from.toArray());
  }
  const geometry = new THREE.CylinderGeometry(kind === 'cone' ? 0 : c[6], c[6], way.length(), 40);
  geometry.applyQuaternion(new THREE.Quaternion().setFromUnitVectors(up, way.normalize()));
  return geometry.translate(...from.add(to).multiplyScalar(0.5).toArray());
}

function polyline(points, tone, width, opacity) {
  if (points.length < 2) return;
  const geometry = new LineGeometry();
  geometry.setPositions(points.flatMap((p) => p.toArray()));
  const material = new LineMaterial({ color: ink(tone), linewidth: width, transparent: opacity < 1, opacity, depthTest: !flat });
  material.resolution.set(box.clientWidth, box.clientHeight);
  const line = new Line2(geometry, material);
  line.renderOrder = drawn.children.length; // drawn in turn, since a plane figure has no depth
  drawn.add(line);
}

function dot(p, tone) {
  const mesh = new THREE.Mesh(new THREE.SphereGeometry(radius / 65, 20, 14), new THREE.MeshBasicMaterial({ color: ink(tone), depthTest: !flat }));
  mesh.position.copy(p);
  mesh.renderOrder = 1000;
  drawn.add(mesh);
}

function ring(p) {
  polyline(Array.from({ length: 33 }, (_, i) => p.clone().add(new THREE.Vector3(
    Math.cos(i * Math.PI / 16), Math.sin(i * Math.PI / 16), 0).multiplyScalar(radius / 22))), '--fg', 1.5, 1);
}

function floor([ox, oy, oz, ux, uy, uz, vx, vy, vz]) {
  const [o, u, v] = [new THREE.Vector3(ox, oy, oz), new THREE.Vector3(ux, uy, uz), new THREE.Vector3(vx, vy, vz)];
  const square = [o, o.clone().add(u), o.clone().add(u).add(v), o.clone().add(v)];
  const geometry = new THREE.BufferGeometry().setFromPoints([0, 1, 2, 0, 2, 3].map((i) => square[i]));
  drawn.add(new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({
    color: ink('--muted'), transparent: true, opacity: 0.1, side: THREE.DoubleSide, depthWrite: false })));
  polyline([...square, o], '--muted', 1, 0.5);
}

/** The point a trace follows: a named point, `[part, x, y, z]` of a part, or numbers alone. */
function traced(at, tracer) {
  if (typeof tracer === 'string') return place(at[tracer]);
  if (typeof tracer[0] === 'number') return place(tracer);
  const [part, ...p] = tracer;
  if (at[part].length === 1) return place(tracer.map((x) => at[x]?.[0] ?? x));
  return new THREE.Vector3(...p).applyMatrix4(pose(at[part]));
}

function render() {
  sun.position.copy(camera.position).sub(controls.target);
  renderer.render(world, camera);
  const { clientWidth: w, clientHeight: h } = box;
  $('labels').replaceChildren(...labels.map(([name, p]) => {
    const span = document.createElement('span');
    const q = p.clone().project(camera);
    span.textContent = name;
    span.style.transform = `translate(${(q.x + 1) * w / 2 + 8}px, ${(1 - q.y) * h / 2 - 22}px)`;
    return span;
  }));
}

// ---- what is shown: a solver and a frame

function answers() {
  return scene.solvers[state.solver]?.frames ?? [];
}

function say() {
  const { title, outcome } = scene.solvers[state.solver] ?? {};
  const now = answers()[state.frame - 1];
  let words = title ?? '';
  if (scene.task === 'diagnose') words = 'as drawn, before any solve';
  else if (!state.frame) words = 'the start';
  else if (!answers().length) words += `: ${outcome}. The true answer is in grey`;
  else if (!now) words += ': no answer for this frame';
  else words += `: ${now.outcome}${now.stray === undefined ? '' : `, ${now.stray.toExponential(1)} from the answer`}`;
  $('readout').textContent = words;
  const sent = Object.entries(scene.sent[state.frame - 1] ?? {}).slice(0, 2)
    .map(([k, v]) => `${k} = ${v.toFixed(2)}`).join(', ');
  $('frame').textContent = state.frame ? `${state.frame} of ${last}${sent && `: ${sent}`}` : 'start';
  $('time').value = state.frame;
  for (const strip of document.querySelectorAll('.run')) {
    strip.setAttribute('aria-current', strip.dataset.solver === state.solver);
    strip.querySelector('.now').setAttribute('x', (state.frame - 1) * 10);
    strip.querySelector('.now').style.display = state.frame ? '' : 'none';
  }
}

function show(solver, frame = state.frame) {
  Object.assign(state, { solver, frame });
  for (const el of document.querySelectorAll('section.entry')) el.hidden = el.dataset.k !== solver;
  for (const el of picks) el.setAttribute('aria-current', el.dataset.k === solver);
  draw();
}

// ---- the strips: a bar a frame, as tall as the frame is far from the answer, from 1e-12 to all of it

const height = (stray) => Math.min(40, Math.max(2, 40 * (12 + Math.log10(Math.max(stray, 1e-12))) / 12));

function strips() {
  const failed = ['jumped', 'wrong', 'crashed', 'timeout'];
  const rows = Object.entries(scene.solvers).filter(([, s]) => s.frames.length);
  if (last < 2 || !rows.length) return;
  const wide = last * 10;
  const near = 42 - height(scene.near);
  $('strips').innerHTML = `<p class=legend>How far each frame is from the answer, over the case's size, from 10⁻¹² at the
    foot to 1 at the top. The dashed line is how near counts as the answer. A frame with no answer is a full bar.</p>`
    + rows.map(([name, s]) => `<div class=run data-solver='${name}'><b>${s.title}</b>
      <svg viewBox='0 0 ${wide} 44' preserveAspectRatio=none role=img aria-label='${s.title}, ${s.outcome}'>
      <rect class=now y=0 width=10 height=44></rect><line class=base x1=0 x2=${wide} y1=42.5 y2=42.5></line>
      ${s.frames.map((f, i) => {
    const tall = f.stray === undefined ? 40 : height(f.stray);
    const group = failed.includes(f.outcome) ? 'failed' : f.outcome;
    return `<rect class=${group} x=${i * 10 + 1} width=8 y=${42 - tall} height=${tall}></rect>`;
  }).join('')}<line class=near x1=0 x2=${wide} y1=${near} y2=${near} vector-effect=non-scaling-stroke></line></svg></div>`).join('')
    + '<div class=tip hidden></div>';
  const tip = $('strips').querySelector('.tip');
  for (const strip of document.querySelectorAll('.run')) {
    const svg = strip.querySelector('svg');
    const under = (e) => {
      const r = svg.getBoundingClientRect();
      return Math.min(last, Math.max(1, Math.ceil((e.clientX - r.left) / r.width * last)));
    };
    strip.addEventListener('click', (e) => { stop(); show(strip.dataset.solver, under(e)); });
    svg.addEventListener('pointermove', (e) => {
      const f = scene.solvers[strip.dataset.solver].frames[under(e) - 1];
      tip.hidden = !f;
      if (!f) return;
      const head = document.createElement('b');
      head.textContent = `Frame ${under(e)}: ${f.outcome}`;
      tip.replaceChildren(head, [f.stray !== undefined && `${f.stray.toExponential(1)} from the answer`,
        f.miss !== undefined && `worst condition off by ${f.miss.toExponential(1)}`,
        f.seconds !== undefined && `${(f.seconds * 1e3).toPrecision(3)} ms`].filter(Boolean).join(', '));
      tip.style.left = `${Math.min(e.clientX + 12, innerWidth - 300)}px`;
      tip.style.top = `${e.clientY + 14}px`;
    });
    svg.addEventListener('pointerleave', () => { tip.hidden = true; });
  }
}

// ---- the controls

let timer = null;

function stop() {
  clearInterval(timer);
  timer = null;
  $('play').textContent = 'Play';
}

$('play').addEventListener('click', () => {
  if (timer) return stop();
  $('play').textContent = 'Pause';
  timer = setInterval(() => show(state.solver, (state.frame + 1) % (last + 1)), last > 1 ? 4000 / last : 900);
});
$('time').max = last;
$('time').addEventListener('input', (e) => { stop(); show(state.solver, +e.target.value); });
$('controls').hidden = last < 1;
for (const el of picks) {
  el.addEventListener('click', (event) => {
    event.preventDefault();
    history.replaceState(null, '', `#k=${el.dataset.k}`);
    show(el.dataset.k);
  });
}
dark.addEventListener('change', draw);

strips();
const asked = () => new URLSearchParams(location.hash.slice(1)).get('k');
const first = Object.keys(scene.solvers).find((s) => scene.solvers[s].frames.length) ?? Object.keys(scene.solvers)[0];
state.frame = last > 1 ? Math.max(1, Math.round(last / 6)) : last;
show(scene.solvers[asked()] ? asked() : first);
addEventListener('hashchange', () => { if (scene.solvers[asked()]) show(asked()); });
// arriving for one solver's answer (from the overview, say): scroll to it
if (scene.solvers[asked()]) $('results').scrollIntoView();
new ResizeObserver(resize).observe(box);
