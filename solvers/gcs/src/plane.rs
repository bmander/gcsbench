//! What the cases in a plane share: a gcs sketch, and what of it is asked for.
use crate::{Law, Model, Numbers, Start, counted};
pub use gcs::{Constraint, Constraint::*, EntityId, Expr, PointRef, Sketch, Spline};
use serde_json::{Map, Value, json};

/// The entity a point is.
pub fn id(p: PointRef) -> EntityId {
    let PointRef::Point(id) = p else { panic!("not a point of its own") };
    id
}

type Reading = Box<dyn Fn(&Sketch) -> Vec<f64>>;

pub struct Plane {
    pub sk: Sketch,
    pub start: Start,
    named: Vec<(String, Reading)>,
    given: Vec<(usize, Law)>,
    pointer: Option<(PointRef, Option<gcs::Drag>)>,
    counted: bool,
    begun: bool,
    solutions: bool,
    origin: Option<PointRef>,
}

impl Plane {
    pub fn at(&self, name: &str) -> (f64, f64) {
        (self.start[name][0], self.start[name][1])
    }

    /// What the case asks for by this name.
    pub fn named(&mut self, name: &str, read: impl Fn(&Sketch) -> Vec<f64> + 'static) {
        self.named.push((name.into(), Box::new(read)));
    }

    /// A point the case names, by a point of something else.
    pub fn named_point(&mut self, name: &str, p: PointRef) {
        self.named(name, move |sk| sk.point_coords(p).to_array().to_vec());
    }

    /// A point the case names, to be found.
    pub fn point(&mut self, name: &str) -> PointRef {
        let (x, y) = self.at(name);
        let p = PointRef::Point(self.sk.add_point(x, y));
        self.named_point(name, p);
        p
    }

    /// One it names, held where it starts.
    pub fn fixed(&mut self, name: &str) -> PointRef {
        let p = self.point(name);
        self.hold(p);
        p
    }

    /// A point held at (x, y), of no name.
    pub fn held(&mut self, x: f64, y: f64) -> PointRef {
        let p = PointRef::Point(self.sk.add_point(x, y));
        self.hold(p);
        p
    }

    fn hold(&mut self, p: PointRef) {
        self.sk.fix_entity(id(p));
    }

    pub fn origin(&mut self) -> PointRef {
        if self.origin.is_none() {
            self.origin = Some(self.held(0.0, 0.0));
        }
        self.origin.unwrap()
    }

    /// A point to be found that the case has no name for, which starts at (x, y).
    pub fn helper(&mut self, x: f64, y: f64) -> PointRef {
        PointRef::Point(self.sk.add_point(x, y))
    }

    /// The line between two points.
    pub fn line(&mut self, a: PointRef, b: PointRef) -> EntityId {
        let (p, q) = (self.sk.point_coords(a), self.sk.point_coords(b));
        let line = self.sk.add_line(p.x, p.y, q.x, q.y);
        self.say(Coincident(PointRef::LineStart(line), a));
        self.say(Coincident(PointRef::LineEnd(line), b));
        line
    }

    /// A line that is held.
    pub fn held_line(&mut self, a: (f64, f64), b: (f64, f64)) -> EntityId {
        let line = self.sk.add_line(a.0, a.1, b.0, b.1);
        self.sk.fix_entity(line);
        line
    }

    /// A circle that is held.
    pub fn held_circle(&mut self, center: (f64, f64), radius: f64) -> EntityId {
        let circle = self.sk.add_circle(center.0, center.1, radius);
        self.sk.fix_entity(circle);
        circle
    }

    /// A NURBS curve that is held.
    pub fn held_curve(&mut self, spline: Spline, poles: &[(f64, f64)]) -> EntityId {
        let curve = self.sk.add_nurbs(spline, poles);
        self.sk.fix_entity(curve);
        curve
    }

    /// The place on a curve nearest to (x, y), free to slide along it.
    pub fn on(&mut self, curve: EntityId, near: (f64, f64)) -> PointRef {
        PointRef::OnCurve(self.sk.add_contact(curve, near))
    }

    /// The circle about a point, of radius `r` at the start.
    pub fn circle(&mut self, center: PointRef, r: f64) -> EntityId {
        let c = self.sk.point_coords(center);
        let circle = self.sk.add_circle(c.x, c.y, r);
        self.say(Coincident(PointRef::Center(circle), center));
        circle
    }

    /// One whose radius is given.
    pub fn sized(&mut self, center: PointRef, radius: f64) -> EntityId {
        let circle = self.circle(center, radius);
        self.say(Radius { circle, radius });
        circle
    }

    /// One whose radius the case asks for by name.
    pub fn found(&mut self, center: PointRef, radius: &str) -> EntityId {
        let circle = self.circle(center, self.start[radius][0]);
        self.named(radius, move |sk| vec![sk.entity_params(circle)[2]]);
        circle
    }

    pub fn say(&mut self, c: Constraint) -> usize {
        self.sk.add_constraint(c)
    }

    pub fn distance(&mut self, p1: PointRef, p2: PointRef, distance: f64) -> usize {
        self.say(PointDistance { p1, p2, distance })
    }

    /// How far `p` is to the right of the origin.
    pub fn x(&mut self, p1: PointRef, distance: f64) -> usize {
        let p2 = self.origin();
        self.say(DistanceX { p1, p2, distance })
    }

    /// How far it is above it.
    pub fn y(&mut self, p1: PointRef, distance: f64) -> usize {
        let p2 = self.origin();
        self.say(DistanceY { p1, p2, distance })
    }

    /// Two circles that touch from outside.
    pub fn touch(&mut self, c1: EntityId, c2: EntityId) -> usize {
        self.say(CircleCircleTangent { c1, c2, external: true })
    }

    /// A constraint whose value is an expression of variables.
    pub fn equation(&mut self, c: Constraint, value: Expr) -> usize {
        let index = self.say(c);
        assert!(self.sk.set_constraint_expression(index, Some(value)), "no value to give it");
        index
    }

    /// A variable that is whatever the constraint measures.
    pub fn measured(&mut self, c: Constraint) -> Expr {
        let now = self.sk.measure_constraint(&c).expect("something to measure");
        let variable = Expr::var(self.sk.add_variable(now));
        self.equation(c, variable.clone());
        variable
    }

    /// A constraint whose value each frame's numbers give. Until then it is what it measures.
    pub fn given(&mut self, c: Constraint, law: impl Fn(&Numbers) -> f64 + 'static) -> usize {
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

    /// A point put where each frame's numbers say.
    pub fn put(&mut self, p: PointRef, x: impl Fn(&Numbers) -> f64 + 'static, y: impl Fn(&Numbers) -> f64 + 'static) {
        let o = self.origin();
        self.given(DistanceX { p1: p, p2: o, distance: 0.0 }, x);
        self.given(DistanceY { p1: p, p2: o, distance: 0.0 }, y);
    }

    /// The point the pointer drags, to (px, py).
    pub fn drag(&mut self, p: PointRef) {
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

pub fn stated(start: Start, state: fn(&mut Plane)) -> Box<dyn Model> {
    let mut plane = Plane { sk: Sketch::new(), start, named: vec![], given: vec![], pointer: None, counted: false, begun: false,
        solutions: false, origin: None };
    state(&mut plane);
    Box::new(plane)
}

impl Model for Plane {
    fn answer(&mut self, numbers: &Numbers) -> Value {
        if self.solutions {
            // one is where it stands, once it is solved; two that differ only in how a place on a curve is stored are one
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
            let frame = self.sk.drag_to(drag.as_ref().unwrap(), &[(numbers["px"], numbers["py"])]);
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
