//! The plane cases, one file each.
mod four_bar;
mod four_bar_counted;
mod incircle;
mod peaucellier;
mod right_triangle_agrees;
mod right_triangle_conflicts;
mod triangle_from_sides;
mod truss_edited;
mod two_bar_arm_dragged;

use crate::Case;

pub fn case(id: &str) -> Option<Case> {
    Some(match id {
        "plane/four-bar" => Case::Solve(four_bar::state),
        "plane/four-bar-counted" => Case::Diagnose(four_bar_counted::state),
        "plane/incircle" => Case::Solve(incircle::state),
        "plane/peaucellier" => Case::Solve(peaucellier::state),
        "plane/right-triangle-agrees" => Case::Diagnose(right_triangle_agrees::state),
        "plane/right-triangle-conflicts" => Case::Diagnose(right_triangle_conflicts::state),
        "plane/triangle-from-sides" => Case::Solve(triangle_from_sides::state),
        "plane/truss-edited" => Case::Solve(truss_edited::state),
        "plane/two-bar-arm-dragged" => Case::Solve(two_bar_arm_dragged::state),
        _ => return None,
    })
}
