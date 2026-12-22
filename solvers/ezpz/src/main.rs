//! The gcsbench runner for ezpz, the 2D solver of Zoo's KCL.
//!
//!     solvers/ezpz/target/release/gcsbench-ezpz CASE        a session (SPEC.md)
//!     solvers/ezpz/target/release/gcsbench-ezpz --version
//!
//! ezpz keeps nothing between solves: each frame states the constraints again, and guesses that
//! everything is where the last frame left it.
mod plane;
mod sketch;

use serde_json::{Value, json};
use sketch::Sketch;
use std::io::BufRead;
use std::time::Instant;

/// What a case is: the constraints of one frame, or what is asked of the sketch besides.
pub enum Case {
    Solve(fn(&mut Sketch)),
    Diagnose(fn(&mut Sketch)),
}

fn main() {
    let asked = std::env::args().nth(1).unwrap_or_default();
    if asked == "--version" {
        return println!("ezpz 0.2.29");
    }
    let Some(case) = plane::case(&asked) else {
        eprintln!("no implementation of {asked}");
        std::process::exit(2);
    };
    println!("{}", json!({"status": "ready"}));
    let mut lines = std::io::stdin().lock().lines().map(|line| {
        serde_json::from_str::<Value>(&line.expect("a line")).expect("a message")
    });
    let start = lines.next().expect("the start");
    let mut sketch = Sketch::new(&start["start"]);
    for asks in lines {
        let began = Instant::now();
        sketch.sent = asks["numbers"].clone();
        let mut answer = match case {
            Case::Solve(state) => {
                state(&mut sketch);
                sketch.solve()
            }
            Case::Diagnose(state) => {
                state(&mut sketch);
                sketch.diagnose()
            }
        };
        answer["seconds"] = json!(began.elapsed().as_secs_f64());
        println!("{answer}");
    }
}
