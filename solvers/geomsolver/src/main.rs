//! The gcsbench runner for geomsolver.
//!
//!     solvers/geomsolver/target/release/gcsbench-geomsolver CASE        a session (SPEC.md)
//!     solvers/geomsolver/target/release/gcsbench-geomsolver --version
//!
//! A case is a Solvent document whose names are the case's own, and nothing else: what a frame's
//! numbers mean is read off the document. A number it declares to run, `param t: … over (a, b)`, is
//! an instant the drawing is stood at; one it binds, `w := 10`, is written over and the drawing
//! solved again from where it stood; and `px`, `py` (and `pz`) are the pointer.
use gcs_core::constraints::{seed_param, Arg};
use gcs_core::decompose::PlanDrag;
use gcs_core::diagnose::{diagnose, DiagnoseOptions};
use gcs_core::model::{EntKind, EntRef, Sketch};
use gcs_core::program::{elaborate, Elaborated};
use gcs_core::newton::Method;
use gcs_core::solve::{solve, Drag, SolveOpts};
use gcs_core::units::Dim;
use gcs_core::{edit, follow, library};
use serde_json::{json, Map, Value};
use std::f64::consts::FRAC_PI_2;
use std::io::BufRead;
use std::time::Instant;

/// What the pointer pulls, in the cases that have one.
const DRAGGED: [(&str, &str); 15] =
    [("plane/two-bar-arm-dragged", "T"), ("plane/rounded-rectangle-dragged", "M"),
     ("plane/arm-stretched-dragged", "T"), ("plane/trammel-dragged", "T"),
     ("plane/rod-against-a-stop-dragged", "P"), ("space/rod-over-hills-dragged", "P"),
     ("space/rod-on-two-wires-dragged", "P"), ("assembly/sarrus-dragged", "grip of top"),
     ("assembly/lamp-dragged", "bulb of head"), ("plane/saw-blade-dragged", "T[0]"),
     ("assembly/crane-trolley-dragged", "hook of trolley"), ("assembly/scissor-lift-dragged", "grip of platform"),
     ("plane/butterfly-dragged", "A"), ("plane/coin-dragged-past-two-posts", "P"), ("assembly/blocks-pushed-dragged", "grip of b")];

/// The cases a hand would drag in looking straight down, as at a map.
const FROM_ABOVE: [&str; 2] = ["space/rod-over-hills-dragged", "assembly/crane-trolley-dragged"];

/// The cases that ask what is wrong with a sketch, not where it stands.
const DIAGNOSED: [&str; 13] =
    ["plane/four-bar-counted", "plane/right-triangle-agrees", "plane/right-triangle-conflicts",
     "plane/steiner-chain-counted", "plane/pappus-counted", "plane/square-braced-counted",
     "space/double-banana-counted", "assembly/bennett-counted", "assembly/door-counted",
     "plane/rods-straight-counted", "assembly/kaleidocycle-counted", "plane/triangle-that-cannot-be",
     "space/shaky-icosahedron-counted"];

fn main() {
    let asked = std::env::args().nth(1).unwrap_or_default();
    if asked == "--version" {
        return println!("geomsolver a7476d0293f9");
    }
    let path = format!("{}/cases/{}.sv", env!("CARGO_MANIFEST_DIR"), asked.replace('-', "_"));
    let Ok(source) = std::fs::read_to_string(&path) else {
        eprintln!("no implementation of {asked}");
        std::process::exit(2);
    };
    let diagnosed = DIAGNOSED.contains(&asked.as_str());
    println!("{}", json!({"status": "ready"}));
    let mut lines = std::io::stdin().lock().lines().map(|line| {
        serde_json::from_str::<Value>(&line.expect("a line")).expect("a message")
    });
    let start = lines.next().expect("the start")["start"].as_object().expect("the start").clone();
    let mut drawing: Option<Drawing> = None;
    for asks in lines {
        let began = Instant::now();
        let numbers = asks["numbers"].as_object().expect("numbers");
        let drawn = match drawing.as_mut() {
            Some(d) => Ok(d),
            None => Drawing::open(&asked, &source, &start).map(|d| drawing.insert(d)),
        };
        let mut answer = match drawn.and_then(|d| if diagnosed { Ok(d) } else { d.frame(numbers).map(|()| d) }) {
            Ok(d) if diagnosed => d.diagnosis(),
            Ok(d) => json!({"status": "ok", "at": d.at(&start)}),
            Err(why) => json!({"status": "unsolved", "reason": why}),
        };
        answer["seconds"] = json!(began.elapsed().as_secs_f64());
        println!("{answer}");
    }
}

/// A drag in hand: of a point in a drawing's plane, or of one in space.
enum Held {
    Plane(PlanDrag),
    Space(Drag),
}

struct Drawing {
    source: String,
    made: Elaborated,
    sketch: Sketch,
    drag: Option<Held>,
    solved: bool,
    pulled: Option<&'static str>,
    eye: (f64, f64),
}

impl Drawing {
    fn open(case: &str, source: &str, start: &Map<String, Value>) -> Result<Drawing, String> {
        let made = read(source)?;
        let mut sketch = made.sketch.clone();
        for (name, at) in start {
            put(&made, &mut sketch, name, &floats(at));
        }
        // a handle in space, `bulb of head`, starts where the part's own point is
        let pulled = DRAGGED.iter().find(|(c, _)| *c == case).map(|(_, p)| *p);
        if let Some((name, part)) = pulled.and_then(|p| p.split_once(" of ")) {
            let at = made.map.entity_path(&sketch, &format!("{part}.{name}")).expect("a handle");
            let at = sketch.world_point(at.i());
            put(&made, &mut sketch, name, &at);
        }
        // a part's axes run through its origin, and its normal is square to them
        for f in 0..sketch.frames.len() {
            let Some((u, v)) = sketch.frames[f].chart.as_ref().map(|c| (c.u, c.v)) else { continue };
            let origin = sketch.basis(f).o;
            for axis in [u as usize, v as usize] {
                if !sketch.axes[axis].a.iter().any(|&p| sketch.params[p as usize].fixed) {
                    sketch.stand_axis_through(axis, origin);
                }
            }
        }
        sketch.seed_normals();
        // and what a relation reads of a part, its hidden points in space, where the parts are
        for l in sketch.lifts.clone() {
            for (x, at) in l.x.iter().zip(sketch.world_point(l.point as usize)) {
                sketch.params[*x as usize].value = at;
            }
        }
        // and a place on a curve or a surface, which was read off the drawing before anything in it was
        // put where the case starts: one that no longer fits, by the solver's own rule for one left out
        for c in sketch.constraints.clone() {
            if c.error(&sketch).abs() < 1e-9 {
                continue;
            }
            for (i, _) in c.kind.param_slots() {
                if let Arg::Param(p) = c.args[i] {
                    if !sketch.params[p as usize].fixed {
                        sketch.params[p as usize].value = seed_param(&sketch, c.kind, &c.args, i);
                    }
                }
            }
        }
        Ok(Drawing { source: source.to_string(), made, sketch, drag: None, solved: false, pulled,
                     eye: if FROM_ABOVE.contains(&case) { (-FRAC_PI_2, FRAC_PI_2) } else { (-FRAC_PI_2, 0.0) } })
    }

    fn frame(&mut self, numbers: &Map<String, Value>) -> Result<(), String> {
        let (running, bound): (Vec<_>, Vec<_>) = numbers.iter()
            .map(|(name, v)| (name.clone(), v.as_f64().expect("a number")))
            .partition(|(name, _)| self.sketch.parameters.contains_key(name));
        if let Some(pulled) = self.pulled {
            self.solve()?;
            let of = |name: &str| numbers.get(name).and_then(Value::as_f64);
            return self.pull(pulled, of("px").expect("px"), of("py").expect("py"), of("pz"));
        }
        if !bound.is_empty() {
            let values: Vec<_> = bound.iter().map(|(n, v)| (n.clone(), format!("{v}"))).collect();
            (self.source, _) = edit::rebind(&self.source, &values)?;
            let stood = self.sketch.get_x();
            self.made = read(&self.source)?;
            self.sketch = self.made.sketch.clone();
            // what the new number holds in place is where it says, and the rest where it stood
            let x: Vec<_> = self.sketch.params.iter().zip(&stood)
                .map(|(p, was)| if p.fixed { p.value } else { *was }).collect();
            self.sketch.set_x(&x);
            self.solved = false;
        }
        self.solve()?;
        for (name, v) in running {
            // the cases' angles are in radians, and Solvent's in degrees
            let angle = self.sketch.parameters[&name].dim == Dim::ANGLE;
            follow::stand(&mut self.sketch, &name, if angle { v.to_degrees() } else { v })?;
        }
        Ok(())
    }

    fn solve(&mut self) -> Result<(), String> {
        if !self.solved {
            let stood = self.sketch.get_x();
            let r = solve(&mut self.sketch, SolveOpts::default());
            if !r.settled() {
                // a solve that fails leaves the drawing where it was
                self.sketch.set_x(&stood);
                return Err(format!("{}: {}", r.outcome(), r.message));
            }
            self.solved = true;
        }
        Ok(())
    }

    /// The pointer at (`x`, `y`) of the drawing's plane, or in space where it has a `z`: a point in
    /// space is dragged across the picture an eye sees, one looking along y with z up, or down from above.  That
    /// drag is over the whole sketch: `PlanDrag::seen`, over the part of it the point can move,
    /// leaves out joints between points fixed in moving frames, and takes the parts asunder.  Its
    /// method and its weight are the core's other method and a heavier pull than its own of 1: by
    /// those, a mechanism that is almost straight trails far behind the pointer.
    fn pull(&mut self, name: &str, x: f64, y: f64, z: Option<f64>) -> Result<(), String> {
        let sk = &mut self.sketch;
        let eye = self.eye;
        let (right, up) = gcs_core::space::eye(eye.0, eye.1);
        let seen = |p: [f64; 3]| [right, up].map(|a| (0..3).map(|k| a[k] * p[k]).sum::<f64>());
        if self.drag.is_none() {
            let name = name.split(' ').next().unwrap();
            let tip = self.made.map.entity_path(sk, name).ok_or("nothing to drag")?.i();
            self.drag = Some(match z {
                Some(z) => {
                    let [h, v] = seen([x, y, z]);
                    Held::Space(Drag::seen(sk, tip, h, v, eye, Method::Lm, 100.0, vec![], 0.05))
                }
                None => Held::Plane(PlanDrag::new(sk, tip, x, y, None, 0.02)),
            });
        }
        let r = match self.drag.as_mut().unwrap() {
            Held::Space(d) => {
                let [h, v] = seen([x, y, z.expect("pz")]);
                d.move_to(sk, h, v)
            }
            Held::Plane(d) => d.move_to(sk, None, x, y),
        };
        if r.success { Ok(()) } else { Err(r.message) }
    }

    fn diagnosis(&mut self) -> Value {
        solve(&mut self.sketch, SolveOpts::default());
        let d = diagnose(&mut self.sketch, DiagnoseOptions::default());
        json!({"status": "ok", "freedoms": d.dof, "redundant": d.n_redundant > 0,
               "conflict": d.conflicts.is_some_and(|c| !c.is_empty())})
    }

    fn at(&self, names: &Map<String, Value>) -> Value {
        let mut at = Map::new();
        for (name, was) in names {
            at.insert(name.clone(), json!(self.read(name, was.as_array().unwrap().len())));
        }
        Value::Object(at)
    }

    /// Where a named thing stands: a circle's radius, a point, or an instance's frame.
    fn read(&self, name: &str, numbers: usize) -> Vec<f64> {
        let sk = &self.sketch;
        match numbers {
            1 => {
                let (p, scale) = number(&self.made, sk, name);
                vec![sk.params[p as usize].value * scale]
            }
            2 => {
                let (x, y) = sk.point_xy(drawn(&self.made, name).expect(name).i());
                vec![x, y]
            }
            3 => sk.world_point(drawn(&self.made, name).expect(name).i()).to_vec(),
            _ => {
                let b = sk.basis(frame(sk, name));
                let mut out = b.o.to_vec();
                out.extend(quaternion(b.u, b.v, b.normal()));
                out
            }
        }
    }
}

fn read(source: &str) -> Result<Elaborated, String> {
    let (program, errors, linked) = library::parse_linked(source);
    if !errors.is_empty() || !linked.is_empty() {
        return Err(format!("does not parse: {errors:?} {linked:?}"));
    }
    let made = elaborate(&program);
    let said = made.errors().next().map(|d| d.message.clone());
    match said {
        Some(why) => Err(why),
        None => Ok(made),
    }
}

/// The entity a case names: by that name, or as a copy of a repeated statement, the case's `P7` the
/// document's `P[7]`.  A case that counts from 1 has no `P0`, and its `C1` is `C[0]`.
fn drawn(made: &Elaborated, name: &str) -> Option<EntRef> {
    let copy = || {
        let (base, k) = numbered(name)?;
        let from = usize::from(name.starts_with(['C', 'c']));
        made.map.entity_path(&made.sketch, &format!("{base}[{}]", k - from))
    };
    made.map.ent_named(name).or_else(copy)
}

/// `P7` as `P` and 7.
fn numbered(name: &str) -> Option<(&str, usize)> {
    let (base, k) = name.split_at(name.find(|c: char| c.is_ascii_digit())?);
    Some((base, k.parse().ok()?))
}

/// A case's number, and how many of its units go to one of the document's: an unknown the document declares, whose
/// angles are in degrees, or a radius.
fn number(made: &Elaborated, sk: &Sketch, name: &str) -> (u32, f64) {
    match sk.free_vars.get(name) {
        Some(&p) if sk.declared[name].dim == Dim::ANGLE => (p, 1f64.to_radians()),
        Some(&p) => (p, 1.0),
        None => (radius(made, name), 1.0),
    }
}

/// A case's number, `r` or `r1`: the radius of the drawing's `coin` or its one circle, or of its `c[0]`; from
/// `r0` on, of its `coin[0]`.
fn radius(made: &Elaborated, name: &str) -> u32 {
    let circle = match numbered(name) {
        Some((_, k)) => made.map.entity_path(&made.sketch, &format!("coin[{k}]"))
            .or_else(|| drawn(made, &format!("c{k}"))),
        None => made.map.ent_named("coin")
            .or_else(|| made.map.of_entity.keys().find(|e| e.kind == EntKind::Circle).copied()),
    };
    made.sketch.circles[circle.expect(name).i()].radius
}

/// The frame an instance stands in.
fn frame(sk: &Sketch, name: &str) -> usize {
    (0..sk.frames.len()).find(|&i| sk.plane_name(i) == name).unwrap_or_else(|| panic!("no {name}"))
}

/// A named thing put where the case starts it; a number the document holds stays.
fn put(made: &Elaborated, sk: &mut Sketch, name: &str, at: &[f64]) {
    let mut set = |p: u32, v: f64| {
        let p = &mut sk.params[p as usize];
        if !p.fixed {
            p.value = v;
        }
    };
    if let (Some(e), 2 | 3) = (drawn(made, name), at.len()) {
        let p = &made.sketch.points[e.i()];
        for (q, v) in [Some(p.x), Some(p.y), p.z].into_iter().flatten().zip(at) {
            set(q, *v);
        }
    }
    if at.len() == 1 {
        let (p, scale) = number(made, &made.sketch, name);
        set(p, at[0] / scale);
    }
    if at.len() == 7 {
        let chart = made.sketch.frames[frame(&made.sketch, name)].chart.as_ref().expect("a plane");
        let [u, v] = axes(&at[3..]);
        let [along_u, along_v] = [chart.u, chart.v].map(|a| made.sketch.axes[a as usize].d);
        for (ps, vs) in [(chart.o, &at[..3]), (along_u, &u[..]), (along_v, &v[..])] {
            for (p, v) in ps.iter().zip(vs) {
                set(*p, *v);
            }
        }
    }
}

fn floats(v: &Value) -> Vec<f64> {
    v.as_array().expect("numbers").iter().map(|x| x.as_f64().expect("a number")).collect()
}

fn axes(q: &[f64]) -> [[f64; 3]; 2] {
    let (w, x, y, z) = (q[0], q[1], q[2], q[3]);
    [[1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
     [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)]]
}

fn quaternion(u: [f64; 3], v: [f64; 3], n: [f64; 3]) -> [f64; 4] {
    // from the largest of its four numbers, so that none is found by dividing by nearly nothing
    let t = u[0] + v[1] + n[2];
    let squares = [1.0 + t, 1.0 + 2.0 * u[0] - t, 1.0 + 2.0 * v[1] - t, 1.0 + 2.0 * n[2] - t];
    let k = (0..4).max_by(|&a, &b| squares[a].total_cmp(&squares[b])).unwrap();
    let r = 2.0 * squares[k].sqrt();
    let (a, b, c) = (v[2] - n[1], n[0] - u[2], u[1] - v[0]);
    let (d, e, f) = (u[1] + v[0], u[2] + n[0], v[2] + n[1]);
    match k {
        0 => [r / 4.0, a / r, b / r, c / r],
        1 => [a / r, r / 4.0, d / r, e / r],
        2 => [b / r, d / r, r / 4.0, f / r],
        _ => [c / r, e / r, f / r, r / 4.0],
    }
}
