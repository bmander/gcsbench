//! What the assemblies share: a gcs assembly, its bodies by name, and the motion that carries it on.
use crate::{Law, Model, Numbers, Start, counted};
pub use gcs::rigid3d::{ComponentId, Constraint, ConstraintKind, ConstraintSystem, Coordinate, Face, Frame, Joint, Relation};
use gcs::rigid3d::{ConstraintSolver, Cursor, Grip, Motion, assembly_conflicts, diagnose_assembly};
pub use glam::{DQuat, DVec3};
use serde_json::{Map, Value, json};

pub const GROUND: ComponentId = 0;

pub struct Assembly {
    pub system: ConstraintSystem,
    pub start: Start,
    positions: Vec<DVec3>,
    rotations: Vec<DQuat>,
    named: Vec<(String, ComponentId)>,
    given: Vec<(usize, Law)>,
    grip: Option<Grip>,
    motion: Option<Motion>,
    counted: bool,
}

/// The frame at `origin` with its z axis along `z` and its x axis toward `x`.
pub fn frame(origin: [f64; 3], z: [f64; 3], x: [f64; 3]) -> Frame {
    Frame::from_axes(origin.into(), z.into(), x.into())
}

/// The frame at a point with its z axis along a direction, turned about that in no particular way.
pub fn axis(origin: [f64; 3], along: [f64; 3]) -> Frame {
    frame(origin, along, [0.0; 3])
}

pub const X: [f64; 3] = [1.0, 0.0, 0.0];
pub const Y: [f64; 3] = [0.0, 1.0, 0.0];
pub const Z: [f64; 3] = [0.0, 0.0, 1.0];
pub const O: [f64; 3] = [0.0; 3];

impl Assembly {
    /// A part the case names.
    pub fn part(&mut self, name: &str) -> ComponentId {
        let q = &self.start[name];
        let id = self.body([q[0], q[1], q[2]], [q[3], q[4], q[5], q[6]]);
        self.named.push((name.into(), id));
        id
    }

    /// A body the case has no name for, which starts at `at` with the quaternion `turn`, its real part first.
    pub fn body(&mut self, at: [f64; 3], turn: [f64; 4]) -> ComponentId {
        let id = self.system.add_component();
        self.positions.push(at.into());
        self.rotations.push(DQuat::from_xyzw(turn[1], turn[2], turn[3], turn[0]));
        id
    }

    pub fn say(&mut self, c: Constraint) -> usize {
        self.system.add_constraint(c)
    }

    /// A joint between a frame of one part and a frame of another.
    pub fn joint(&mut self, joint: Joint, a: ComponentId, on_a: Frame, b: ComponentId, on_b: Frame) -> usize {
        self.say(Constraint::joint(a, on_a, b, on_b, joint))
    }

    /// A hinge about an axis of each, given by a point of it and its direction.
    pub fn hinge(&mut self, a: ComponentId, on_a: [f64; 3], along_a: [f64; 3], b: ComponentId, on_b: [f64; 3], along_b: [f64; 3])
        -> usize {
        self.joint(Joint::Revolute, a, axis(on_a, along_a), b, axis(on_b, along_b))
    }

    /// A joint's coordinate, as each frame's numbers give it.
    pub fn drive(&mut self, joint: usize, coordinate: Coordinate, law: impl Fn(&Numbers) -> f64 + 'static) -> usize {
        self.given(Constraint::drive(joint, coordinate, 0.0), law)
    }

    /// A constraint whose value each frame's numbers give. Until then it is what it measures.
    pub fn given(&mut self, c: Constraint, law: impl Fn(&Numbers) -> f64 + 'static) -> usize {
        let index = self.say(c);
        let now = self.system.measure(index, &self.positions, &self.rotations).expect("a constraint with a value");
        self.system.set_constraint_value(index, now);
        self.given.push((index, Box::new(law)));
        index
    }

    /// The point of a part the pointer drags, to (px, py, pz).
    pub fn drag(&mut self, body: ComponentId, point: [f64; 3]) {
        self.grip = Some(Grip { body, point: point.into() });
    }

    /// The case asks what is free, said twice or in conflict.
    pub fn count(&mut self) {
        self.counted = true;
    }
}

pub fn stated(start: Start, state: fn(&mut Assembly)) -> Box<dyn Model> {
    let mut assembly = Assembly { system: ConstraintSystem::with_components(1), start, positions: vec![DVec3::ZERO],
        rotations: vec![DQuat::IDENTITY], named: vec![], given: vec![], grip: None, motion: None, counted: false };
    assembly.say(Constraint::fixed_with_orientation(GROUND, DVec3::ZERO, DQuat::IDENTITY));
    state(&mut assembly);
    Box::new(assembly)
}

impl Model for Assembly {
    fn answer(&mut self, numbers: &Numbers) -> Value {
        if self.counted {
            let said = diagnose_assembly(&self.system, &self.positions, &self.rotations);
            let conflicts = assembly_conflicts(&self.system, &self.positions, &self.rotations);
            return counted(said.dof, &said.redundant, &said.conflicting, !conflicts.is_empty());
        }
        // put together from the start, with what is driven where it stands, and carried on from there
        if self.motion.is_none() {
            let put = ConstraintSolver::new().solve_from(&self.system, self.positions.clone(), self.rotations.clone());
            if !put.converged {
                return json!({"status": "unsolved", "reason": format!("{:?}", put.status)});
            }
            self.motion = Some(Motion::new(&self.system, put.positions, put.rotations));
        }
        let motion = self.motion.as_mut().unwrap();
        if let Some(grip) = &self.grip {
            let to = DVec3::new(numbers["px"], numbers["py"], numbers["pz"]);
            let frame = motion.drag_to(&[(*grip, Cursor::At(to))]);
            if !matches!(frame.status, gcs::SolveStatus::Converged | gcs::SolveStatus::BranchFlip) {
                return json!({"status": "unsolved", "reason": format!("{:?}", frame.status)});
            }
        } else if !self.given.is_empty() {
            let to: Vec<_> = self.given.iter().map(|(index, law)| (*index, law(numbers))).collect();
            let frame = motion.drive_to(&to);
            if !frame.reached {
                return json!({"status": "unsolved", "reason": format!("it goes no further: {:?}", frame.status)});
            }
        }
        let (positions, rotations) = motion.poses();
        let at: Map<_, _> = self.named.iter().map(|(name, id)| {
            let (p, q) = (positions[*id], rotations[*id]);
            (name.clone(), json!([p.x, p.y, p.z, q.w, q.x, q.y, q.z]))
        }).collect();
        json!({"status": "ok", "at": at})
    }
}
