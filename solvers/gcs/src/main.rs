//! The gcsbench runner for gcs, cad-rs's solver of sketches, geometry in space and assemblies.
//!
//!     solvers/gcs/target/release/gcsbench-gcs CASE        a session (SPEC.md)
//!     solvers/gcs/target/release/gcsbench-gcs --version
//!
//! A case states its model once. Each frame then gives some constraints their values, or takes a point to
//! the pointer, and gcs goes on from where it was.
mod assembly;
mod plane;
mod space;

use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::BufRead;
use std::time::Instant;

pub enum Case {
    Plane(fn(&mut plane::Plane)),
    Space(fn(&mut space::Space)),
    Assembly(fn(&mut assembly::Assembly)),
}

/// Where each thing the case names starts, and a frame's numbers.
pub type Start = BTreeMap<String, Vec<f64>>;
pub struct Numbers(BTreeMap<String, f64>);

impl std::ops::Index<&str> for Numbers {
    type Output = f64;
    fn index(&self, name: &str) -> &f64 {
        &self.0[name]
    }
}

/// What a frame's numbers make a constraint's value.
pub type Law = Box<dyn Fn(&Numbers) -> f64>;

/// What is asked of a model, frame by frame.
pub trait Model {
    fn answer(&mut self, numbers: &Numbers) -> Value;
}

/// What a diagnosis says.
pub fn counted(dof: i64, redundant: &[usize], conflicting: &[usize], conflict: bool) -> Value {
    json!({"status": "ok", "freedoms": dof, "redundant": !redundant.is_empty(),
        "conflict": conflict || !conflicting.is_empty()})
}

fn main() {
    let asked = std::env::args().nth(1).unwrap_or_default();
    if asked == "--version" {
        return println!("gcs 0.7.0 at c7c89cff1867");
    }
    let Some(case) = case(&asked) else {
        eprintln!("no implementation of {asked}");
        std::process::exit(2);
    };
    println!("{}", json!({"status": "ready"}));
    let mut lines = std::io::stdin().lock().lines().map(|line| {
        serde_json::from_str::<Value>(&line.expect("a line")).expect("a message")
    });
    let start: Start = lines.next().expect("the start")["start"].as_object().expect("the start").iter()
        .map(|(name, at)| (name.clone(), at.as_array().expect("numbers").iter()
            .map(|v| v.as_f64().expect("a number")).collect()))
        .collect();
    let mut model: Option<Box<dyn Model>> = None;
    for asks in lines {
        let numbers = Numbers(asks["numbers"].as_object().expect("the numbers").iter()
            .map(|(name, v)| (name.clone(), v.as_f64().expect("a number"))).collect());
        let began = Instant::now();
        let model = model.get_or_insert_with(|| match case {
            Case::Plane(state) => plane::stated(start.clone(), state),
            Case::Space(state) => space::stated(start.clone(), state),
            Case::Assembly(state) => assembly::stated(start.clone(), state),
        });
        let mut answer = model.answer(&numbers);
        answer["seconds"] = json!(began.elapsed().as_secs_f64());
        println!("{answer}");
    }
}

include!(concat!(env!("OUT_DIR"), "/cases.rs"));
