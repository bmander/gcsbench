//! What the cases share: the named variables, and the constraints of one frame.
use ezpz::datatypes::AngleKind;
use ezpz::datatypes::inputs::{DatumCircle, DatumCircularArc, DatumDistance, DatumLineSegment, DatumPoint};
use ezpz::{Config, Constraint, ConstraintRequest, Id, IdGenerator, solve, solve_analysis};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub struct Sketch {
    /// This frame's numbers.
    pub sent: Value,
    start: Value,
    ids: BTreeMap<String, Vec<Id>>,
    /// The radii of circles whose size the case gives, which are none of the names it asks about.
    given: BTreeMap<u64, Id>,
    next: IdGenerator,
    guesses: Vec<(Id, f64)>,
    requests: Vec<ConstraintRequest>,
}

impl Sketch {
    pub fn new(start: &Value) -> Self {
        let (mut next, mut ids, mut guesses) = (IdGenerator::default(), BTreeMap::new(), vec![]);
        for (name, at) in start.as_object().expect("the start") {
            for value in at.as_array().expect("numbers") {
                let id = next.next_id();
                ids.entry(name.clone()).or_insert_with(Vec::new).push(id);
                guesses.push((id, value.as_f64().expect("a number")));
            }
        }
        Self { sent: Value::Null, start: start.clone(), ids, given: BTreeMap::new(), next, guesses, requests: vec![] }
    }

    pub fn number(&self, name: &str) -> f64 {
        self.sent[name].as_f64().expect("a number sent")
    }

    pub fn point(&self, name: &str) -> DatumPoint {
        DatumPoint::new_xy(self.ids[name][0], self.ids[name][1])
    }

    /// A point the case does not name, which starts at (x, y).
    pub fn helper(&mut self, name: &str, [x, y]: [f64; 2]) -> DatumPoint {
        if !self.ids.contains_key(name) {
            let ids = [x, y].map(|v| {
                let id = self.next.next_id();
                self.guesses.push((id, v));
                id
            });
            self.ids.insert(name.to_string(), ids.to_vec());
        }
        self.point(name)
    }

    /// The point, held where it started.
    pub fn fixed(&mut self, name: &str) -> DatumPoint {
        let (p, at) = (self.point(name), self.start[name].clone());
        let at = [0, 1].map(|i| at[i].as_f64().expect("a number"));
        self.state(Constraint::Fixed(p.id_x(), at[0]));
        self.state(Constraint::Fixed(p.id_y(), at[1]));
        p
    }

    pub fn circle(&self, center: DatumPoint, radius: &str) -> DatumCircle {
        DatumCircle { center, radius: DatumDistance::new(self.ids[radius][0]) }
    }

    /// A circle of a size the case gives. Two of one size may share the number.
    pub fn given_circle(&mut self, center: DatumPoint, radius: f64) -> DatumCircle {
        let (next, guesses) = (&mut self.next, &mut self.guesses);
        let id = *self.given.entry(radius.to_bits()).or_insert_with(|| {
            let id = next.next_id();
            guesses.push((id, radius));
            id
        });
        self.state(Constraint::Fixed(id, radius));
        DatumCircle { center, radius: DatumDistance::new(id) }
    }

    pub fn state(&mut self, constraint: Constraint) {
        self.requests.push(ConstraintRequest::highest_priority(constraint));
    }

    /// A constraint met only if the others can be with it.
    pub fn wish(&mut self, constraint: Constraint) {
        self.requests.push(ConstraintRequest::new(constraint, 1));
    }

    pub fn distance(&mut self, a: DatumPoint, b: DatumPoint, d: f64) {
        self.state(Constraint::Distance(a, b, d));
    }

    /// An arc from one line's end to the next one's start, anticlockwise, meeting both without a kink.
    /// ezpz has no tangent for an arc: the radius to each of its ends is square to the line there.
    pub fn arc(&mut self, [center, start, end]: [&str; 3], radius: f64, before: DatumLineSegment,
               after: DatumLineSegment) {
        let [center, start, end] = [center, start, end].map(|p| self.point(p));
        let arc = DatumCircularArc { center, start, end };
        self.state(Constraint::Arc(arc));
        self.state(Constraint::ArcRadius(arc, radius));
        self.state(Constraint::LinesAtAngle(before, line(center, start), AngleKind::Perpendicular));
        self.state(Constraint::LinesAtAngle(after, line(center, end), AngleKind::Perpendicular));
    }

    pub fn solve(&mut self) -> Value {
        let requests = std::mem::take(&mut self.requests);
        match solve(&requests, self.guesses.clone(), Config::default()) {
            Ok(found) if found.is_satisfied() && found.converged() => {
                for (guess, value) in self.guesses.iter_mut().zip(found.final_values()) {
                    guess.1 = *value;
                }
                let at: serde_json::Map<_, _> = self.ids.iter().map(|(name, ids)| {
                    let mut values: Vec<f64> = ids.iter().map(|id| self.guesses[*id as usize].1).collect();
                    // ezpz takes a radius by its size alone, and may find it below zero
                    if let [radius] = &mut values[..] {
                        *radius = radius.abs();
                    }
                    (name.clone(), json!(values))
                }).collect();
                json!({"status": "ok", "at": at})
            }
            Ok(found) => json!({"status": "unsolved", "reason":
                format!("converged: {}, unsatisfied: {}", found.converged(), found.unsatisfied().len())}),
            Err(failure) => json!({"status": "unsolved", "reason": failure.error().to_string()}),
        }
    }

    /// ezpz says which variables are free, not how many freedoms they share, and which constraints
    /// are not met, not which say what others do.
    pub fn diagnose(&mut self) -> Value {
        let requests = std::mem::take(&mut self.requests);
        match solve_analysis(&requests, self.guesses.clone(), Config::default()) {
            Ok(found) => {
                let mut said = json!({"status": "ok", "conflict": found.outcome.is_unsatisfied()});
                if !found.analysis.is_underconstrained() {
                    said["freedoms"] = json!(0);
                }
                said
            }
            Err(failure) => json!({"status": "unsolved", "reason": failure.error().to_string()}),
        }
    }
}

pub fn line(a: DatumPoint, b: DatumPoint) -> DatumLineSegment {
    DatumLineSegment::new(a, b)
}
