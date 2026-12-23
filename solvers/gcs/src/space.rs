//! What the cases in space share: a gcs sketch in three dimensions, and what of it is asked for.
use crate::{Law, Model, Numbers, Start, counted};
pub use gcs::space3d::{SpaceConstraint, SpaceConstraint::*, SpaceEntityId, SpacePointRef, SpaceSketch, SurfaceBasis};
pub use gcs::{Expr, Spline};
use gcs::rigid3d::Cursor;
use serde_json::{Map, Value, json};

type Reading = Box<dyn Fn(&SpaceSketch) -> Vec<f64>>;

pub struct Space {
    pub sk: SpaceSketch,
    pub start: Start,
    named: Vec<(String, Reading)>,
    given: Vec<(usize, Law)>,
    pointer: Option<(SpacePointRef, Option<gcs::space3d::SpaceDrag>)>,
    counted: bool,
    begun: bool,
    solutions: bool,
    origin: Option<SpacePointRef>,
}

impl Space {
    pub fn at(&self, name: &str) -> [f64; 3] {
        let at = &self.start[name];
        [at[0], at[1], at[2]]
    }

    /// What the case asks for by this name.
    pub fn named(&mut self, name: &str, read: impl Fn(&SpaceSketch) -> Vec<f64> + 'static) {
        self.named.push((name.into(), Box::new(read)));
    }

    /// A point the case names, by a point of something else.
    pub fn named_point(&mut self, name: &str, p: SpacePointRef) {
        self.named(name, move |sk| {
            let (x, y, z) = sk.point_position(p).expect("a point");
            vec![x, y, z]
        });
    }

    /// A point the case names, to be found.
    pub fn point(&mut self, name: &str) -> SpacePointRef {
        let p = self.helper(self.at(name));
        self.named_point(name, p);
        p
    }

    /// One it names, held where it starts.
    pub fn fixed(&mut self, name: &str) -> SpacePointRef {
        let p = self.held(self.at(name));
        self.named_point(name, p);
        p
    }

    /// A point held in place, of no name.
    pub fn held(&mut self, at: [f64; 3]) -> SpacePointRef {
        let id = self.sk.add_point(at[0], at[1], at[2]);
        self.sk.fix_entity(id);
        SpacePointRef::Point(id)
    }

    pub fn origin(&mut self) -> SpacePointRef {
        if self.origin.is_none() {
            self.origin = Some(self.held([0.0; 3]));
        }
        self.origin.unwrap()
    }

    /// A point to be found that the case has no name for.
    pub fn helper(&mut self, at: [f64; 3]) -> SpacePointRef {
        SpacePointRef::Point(self.sk.add_point(at[0], at[1], at[2]))
    }

    /// The line between two points.
    pub fn line(&mut self, a: SpacePointRef, b: SpacePointRef) -> SpaceEntityId {
        let [p, q] = [a, b].map(|p| self.sk.point_position(p).expect("a point"));
        let line = self.sk.add_line(p.0, p.1, p.2, q.0, q.1, q.2);
        self.say(Coincident(SpacePointRef::LineStart(line), a));
        self.say(Coincident(SpacePointRef::LineEnd(line), b));
        line
    }

    /// A line that is held.
    pub fn held_line(&mut self, a: [f64; 3], b: [f64; 3]) -> SpaceEntityId {
        let line = self.sk.add_line(a[0], a[1], a[2], b[0], b[1], b[2]);
        self.sk.fix_entity(line);
        line
    }

    /// A plane that is held: where n · p = d, for a normal of length one.
    pub fn held_plane(&mut self, n: [f64; 3], d: f64) -> SpaceEntityId {
        let plane = self.sk.add_plane(n[0], n[1], n[2], d);
        self.sk.fix_entity(plane);
        plane
    }

    pub fn say(&mut self, c: SpaceConstraint) -> usize {
        self.sk.add_constraint(c)
    }

    pub fn distance(&mut self, p1: SpacePointRef, p2: SpacePointRef, distance: f64) -> usize {
        self.say(PointDistance { p1, p2, distance })
    }

    /// A constraint whose value each frame's numbers give. Until then it is what it measures.
    pub fn given(&mut self, c: SpaceConstraint, law: impl Fn(&Numbers) -> f64 + 'static) -> usize {
        let index = self.say(c);
        let now = self.sk.measure(index).expect("a constraint with a value");
        self.sk.set_constraint_value(index, now);
        self.give(index, law);
        index
    }

    /// Gives a constraint that is there its value in each frame.
    pub fn give(&mut self, index: usize, law: impl Fn(&Numbers) -> f64 + 'static) {
        self.given.push((index, Box::new(law)));
    }

    /// How far a point is along `way` from the origin.
    pub fn off(&mut self, p1: SpacePointRef, way: [f64; 3], distance: f64) -> usize {
        let p2 = self.origin();
        self.say(PointDistanceAlongDir { p1, p2, dx: way[0], dy: way[1], dz: way[2], distance })
    }

    /// The same, as each frame's numbers give it.
    pub fn along(&mut self, p1: SpacePointRef, way: [f64; 3], law: impl Fn(&Numbers) -> f64 + 'static) -> usize {
        let p2 = self.origin();
        self.given(PointDistanceAlongDir { p1, p2, dx: way[0], dy: way[1], dz: way[2], distance: 0.0 }, law)
    }

    /// A constraint whose value is an expression.
    pub fn equation(&mut self, c: SpaceConstraint, value: Expr) -> usize {
        let index = self.say(c);
        assert!(self.sk.set_constraint_expression(index, Some(value)), "no value to give it");
        index
    }

    /// A number to be found, from where it starts.
    pub fn number(&mut self, start: f64) -> Expr {
        Expr::var(self.sk.add_variable(start))
    }

    /// An expression that is to come to a number.
    pub fn comes_to(&mut self, expression: Expr, value: f64) {
        let variable = self.sk.add_variable(value);
        self.say(VariableValue { variable, value });
        self.equation(VariableValue { variable, value }, expression);
    }

    /// An expression that is to come to what each frame's numbers give.
    pub fn comes_to_given(&mut self, expression: Expr, law: impl Fn(&Numbers) -> f64 + 'static) {
        let variable = self.sk.add_variable(0.0);
        self.equation(VariableValue { variable, value: 0.0 }, expression);
        self.given(VariableValue { variable, value: 0.0 }, law);
    }

    /// The point is where three expressions say.
    pub fn put(&mut self, p1: SpacePointRef, at: [Expr; 3]) {
        let p2 = self.origin();
        for (k, value) in at.into_iter().enumerate() {
            let [dx, dy, dz] = [0, 1, 2].map(|j| if j == k { 1.0 } else { 0.0 });
            self.equation(PointDistanceAlongDir { p1, p2, dx, dy, dz, distance: 0.0 }, value);
        }
    }

    /// The coordinates of a point, to go in an expression.
    pub fn coordinates(&mut self, p1: SpacePointRef) -> [Expr; 3] {
        let (x, y, z) = self.sk.point_position(p1).expect("a point");
        let found = [x, y, z].map(|start| self.number(start));
        self.put(p1, found.clone());
        found
    }

    /// A rigid part the case names, as four marks that keep their distances: a 3D sketch has points and not parts.
    pub fn part(&mut self, name: &str) -> Part {
        let q = self.start[name].clone();
        let turn = glam::DQuat::from_xyzw(q[4], q[5], q[6], q[3]);
        let origin = glam::DVec3::new(q[0], q[1], q[2]);
        let marks = [glam::DVec3::ZERO, glam::DVec3::X, glam::DVec3::Y, glam::DVec3::Z]
            .map(|way| self.helper((origin + Part::SIZE * (turn * way)).to_array()));
        for i in 0..4 {
            for j in i + 1..4 {
                self.distance(marks[i], marks[j], if i == 0 { Part::SIZE } else { Part::SIZE * 2f64.sqrt() });
            }
        }
        self.named(name, move |sk| {
            let [o, x, y, z] = marks.map(|p| glam::DVec3::from(sk.point_position(p).expect("a point")));
            let turn = glam::DQuat::from_mat3(&glam::DMat3::from_cols((x - o).normalize(), (y - o).normalize(), (z - o).normalize()));
            vec![o.x, o.y, o.z, turn.w, turn.x, turn.y, turn.z]
        });
        let at = marks.map(|p| self.coordinates(p));
        Part { marks, at }
    }

    /// A NURBS surface that is held, of any knots, by its rows of poles.
    pub fn held_surface(&mut self, rows: &[Vec<[f64; 3]>], basis: SurfaceBasis) -> SpaceEntityId {
        let poles: Vec<_> = rows.iter().flatten().map(|p| (p[0], p[1], p[2])).collect();
        let surface = self.sk.add_nurbs_surface(rows.len(), rows[0].len(), &poles, basis);
        self.sk.fix_entity(surface);
        surface
    }

    /// The point the pointer drags, to (px, py, pz).
    pub fn drag(&mut self, p: SpacePointRef) {
        self.pointer = Some((p, None));
    }

    /// The case asks what is free, said twice or in conflict.
    pub fn count(&mut self) {
        self.counted = true;
    }

    /// It asks how many solutions there are.
    pub fn count_solutions(&mut self) {
        self.solutions = true;
    }
}

pub fn stated(start: Start, state: fn(&mut Space)) -> Box<dyn Model> {
    let mut space = Space { sk: SpaceSketch::new(), start, named: vec![], given: vec![], pointer: None, counted: false, begun: false,
        solutions: false, origin: None };
    state(&mut space);
    Box::new(space)
}

impl Model for Space {
    fn answer(&mut self, numbers: &Numbers) -> Value {
        if self.solutions {
            // one is where it stands, once it is solved; two that read alike are one
            self.sk.solve();
            let mut there = self.sk.clone();
            let mut seen: Vec<Vec<f64>> = vec![];
            for other in std::iter::once(self.sk.params_snapshot())
                .chain(self.sk.alternatives(1000, 1000).into_iter().map(|a| a.params)) {
                there.set_params(other);
                let at: Vec<f64> = self.named.iter().flat_map(|(_, read)| read(&there)).collect();
                if seen.iter().all(|s| s.iter().zip(&at).any(|(a, b)| (a - b).abs() > 1.0e-6)) {
                    seen.push(at);
                }
            }
            return json!({"status": "ok", "solutions": seen.len()});
        }
        if self.counted {
            let said = self.sk.diagnose();
            return counted(said.dof, &said.redundant, &said.conflicting, !self.sk.conflicts().is_empty());
        }
        let (status, met) = if let Some((p, drag)) = &mut self.pointer {
            if drag.is_none() {
                self.sk.solve();
                *drag = Some(self.sk.begin_drag(&[*p]));
            }
            let at = glam::DVec3::new(numbers["px"], numbers["py"], numbers["pz"]);
            let frame = self.sk.drag_to(drag.as_ref().unwrap(), &[Cursor::At(at)]);
            (frame.status, frame.status == gcs::SolveStatus::Converged || frame.status == gcs::SolveStatus::BranchFlip)
        } else {
            // the drawing as it is opened, before anything is driven
            if !self.begun && !self.given.is_empty() {
                self.sk.solve();
            }
            self.begun = true;
            for (index, law) in &self.given {
                self.sk.set_constraint_value(*index, law(numbers));
            }
            let result = self.sk.solve();
            (result.status, result.converged)
        };
        if !met {
            return json!({"status": "unsolved", "reason": format!("{status:?}")});
        }
        let at: Map<_, _> = self.named.iter().map(|(name, read)| (name.clone(), json!(read(&self.sk)))).collect();
        json!({"status": "ok", "at": at})
    }
}

/// Where a Bezier curve is at the parameter `t`, and its first and second derivatives, written out. gcs has such curves in
/// space, and can put a point on one; it has not the way one runs there, nor how it bends.
pub fn bezier(poles: &[[f64; 3]], weights: &[f64], t: &Expr) -> [[Expr; 3]; 3] {
    let last = poles.len() - 1;
    // the polynomial of these coefficients in Bernstein's form
    let sum = |of: &[f64]| {
        let n = of.len() - 1;
        let mut choose = 1.0;
        let mut out = Expr::from(0.0);
        for (i, &c) in of.iter().enumerate() {
            out = out + choose * c * t.clone().powi(i as i32) * (1.0 - t.clone()).powi((n - i) as i32);
            choose *= (n - i) as f64 / (i + 1) as f64;
        }
        out
    };
    let slope = |of: &[f64]| -> Vec<f64> { of.windows(2).map(|w| (of.len() - 1) as f64 * (w[1] - w[0])).collect() };
    let weight = [sum(weights), sum(&slope(weights)), sum(&slope(&slope(weights)))];
    let mut out: [[Expr; 3]; 3] = std::array::from_fn(|_| std::array::from_fn(|_| Expr::from(0.0)));
    for axis in 0..3 {
        let of: Vec<f64> = (0..=last).map(|i| poles[i][axis] * weights[i]).collect();
        let at = sum(&of) / weight[0].clone();
        let first = (sum(&slope(&of)) - at.clone() * weight[1].clone()) / weight[0].clone();
        let second = (sum(&slope(&slope(&of))) - 2.0 * first.clone() * weight[1].clone() - at.clone() * weight[2].clone())
            / weight[0].clone();
        (out[0][axis], out[1][axis], out[2][axis]) = (at, first, second);
    }
    out
}

/// Where a patch of a NURBS surface is at the parameters `u`, down its rows of poles, and `v`, and the ways it runs there,
/// written out. gcs can put a point on a surface, and has not the plane that touches it there.
pub fn patch(rows: &[[[f64; 3]; 3]; 3], weights: [[f64; 3]; 3], u: &Expr, v: &Expr) -> [[Expr; 3]; 3] {
    let along = |t: &Expr| {
        let rest = 1.0 - t.clone();
        [[rest.clone().powi(2), 2.0 * t.clone() * rest.clone(), t.clone().powi(2)],
            [-2.0 * rest.clone(), 2.0 * rest - 2.0 * t.clone(), 2.0 * t.clone()]]
    };
    let (across, up) = (along(u), along(v));
    let sum = |of: &dyn Fn(usize, usize) -> f64, i: usize, j: usize| {
        let mut out = Expr::from(0.0);
        for a in 0..3 {
            for b in 0..3 {
                out = out + weights[a][b] * of(a, b) * across[i][a].clone() * up[j][b].clone();
            }
        }
        out
    };
    let whole = [(0, 0), (1, 0), (0, 1)].map(|(i, j)| sum(&|_, _| 1.0, i, j));
    let each: [[Expr; 3]; 3] = [0, 1, 2].map(|axis| {
        let of = |a: usize, b: usize| rows[a][b][axis];
        let at = sum(&of, 0, 0) / whole[0].clone();
        let [by_u, by_v] = [(1, 0, 1), (0, 1, 2)].map(|(i, j, k)| {
            (sum(&of, i, j) - at.clone() * whole[k].clone()) / whole[0].clone()
        });
        [at, by_u, by_v]
    });
    [0, 1, 2].map(|k| [0, 1, 2].map(|axis| each[axis][k].clone()))
}

/// The parameter of a Bezier curve near which a point is drawn, to a hundredth.
pub fn drawn_at(poles: &[[f64; 3]], weights: &[f64], near: [f64; 3]) -> f64 {
    let far = |t: f64| -> f64 {
        let at = bezier(poles, weights, &Expr::from(t));
        (0..3).map(|k| (at[0][k].value(&|_| f64::NAN) - near[k]).powi(2)).sum()
    };
    (0..=100).map(|i| i as f64 / 100.0).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap()
}

pub fn dot(a: &[Expr; 3], b: &[Expr; 3]) -> Expr {
    a[0].clone() * b[0].clone() + a[1].clone() * b[1].clone() + a[2].clone() * b[2].clone()
}

pub fn cross(a: &[Expr; 3], b: &[Expr; 3]) -> [Expr; 3] {
    [(1, 2), (2, 0), (0, 1)].map(|(i, j)| a[i].clone() * b[j].clone() - a[j].clone() * b[i].clone())
}

/// The way from one point to another.
pub fn way(a: &[Expr; 3], b: &[Expr; 3]) -> [Expr; 3] {
    [0, 1, 2].map(|k| b[k].clone() - a[k].clone())
}

pub struct Part {
    /// Its own origin, and a point on each of its own axes.
    pub marks: [SpacePointRef; 4],
    at: [[Expr; 3]; 4],
}

impl Part {
    const SIZE: f64 = 10.0;

    /// Where a named point is drawn, in the part's own frame.
    pub fn own(&self, s: &Space, name: &str) -> [f64; 3] {
        let [o, x, y, z] = self.marks.map(|p| glam::DVec3::from(s.sk.point_position(p).expect("a point")));
        [x, y, z].map(|mark| (glam::DVec3::from(s.at(name)) - o).dot((mark - o).normalize()))
    }

    /// Where a direction of the part's own points.
    pub fn along(&self, of: &[Expr; 3]) -> [Expr; 3] {
        [0, 1, 2].map(|k| {
            let own = [1, 2, 3].map(|axis| (self.at[axis][k].clone() - self.at[0][k].clone()) / Part::SIZE);
            dot(of, &own)
        })
    }

    /// Where a place in the part is.
    pub fn place(&self, of: &[Expr; 3]) -> [Expr; 3] {
        let way = self.along(of);
        [0, 1, 2].map(|k| self.at[0][k].clone() + way[k].clone())
    }
}
