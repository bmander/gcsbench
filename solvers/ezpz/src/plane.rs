//! The plane cases, one file each.
mod arm_stretched_dragged;
mod belt_edited;
mod four_bar;
mod four_bar_counted;
mod four_bar_nearly_folding;
mod girder_curled;
mod incircle;
mod peaucellier;
mod right_triangle_agrees;
mod right_triangle_conflicts;
mod rounded_rectangle_dragged;
mod steiner_chain;
mod steiner_chain_counted;
mod triangle_from_sides;
mod truss_edited;
mod two_bar_arm_dragged;

use crate::Case;

pub fn case(id: &str) -> Option<Case> {
    Some(match id {
        "plane/arm-stretched-dragged" => Case::Solve(arm_stretched_dragged::state),
        "plane/belt-edited" => Case::Solve(belt_edited::state),
        "plane/four-bar" => Case::Solve(four_bar::state),
        "plane/four-bar-counted" => Case::Diagnose(four_bar_counted::state),
        "plane/four-bar-nearly-folding" => Case::Solve(four_bar_nearly_folding::state),
        "plane/girder-curled" => Case::Solve(girder_curled::state),
        "plane/incircle" => Case::Solve(incircle::state),
        "plane/peaucellier" => Case::Solve(peaucellier::state),
        "plane/right-triangle-agrees" => Case::Diagnose(right_triangle_agrees::state),
        "plane/right-triangle-conflicts" => Case::Diagnose(right_triangle_conflicts::state),
        "plane/rounded-rectangle-dragged" => Case::Solve(rounded_rectangle_dragged::state),
        "plane/steiner-chain" => Case::Solve(steiner_chain::state),
        "plane/steiner-chain-counted" => Case::Diagnose(steiner_chain_counted::state),
        "plane/triangle-from-sides" => Case::Solve(triangle_from_sides::state),
        "plane/truss-edited" => Case::Solve(truss_edited::state),
        "plane/two-bar-arm-dragged" => Case::Solve(two_bar_arm_dragged::state),
        _ => return None,
    })
}
