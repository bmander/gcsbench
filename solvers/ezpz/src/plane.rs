//! The plane cases, one file each.
mod arm_stretched_dragged;
mod belt_edited;
mod butterfly_dragged;
mod chain_curled_edited;
mod circles_in_the_gaps;
mod coin_between_three;
mod ellipse_in_a_corner;
mod ellipse_in_a_pentagon;
mod elliptical_gears;
mod four_bar;
mod four_bar_counted;
mod four_bar_nearly_folding;
mod girder_curled;
mod hanging_chain;
mod incircle;
mod jansen_leg;
mod line_touching_two_conics;
mod longest_ladder_round_a_corner;
mod malfatti;
mod malfatti_from_the_wrong_corners;
mod pappus_counted;
mod peaucellier;
mod right_triangle_agrees;
mod right_triangle_conflicts;
mod rods_straight_counted;
mod rounded_rectangle_dragged;
mod saw_blade_dragged;
mod shape_scaled_between_walls;
mod sixteen_bars_moving;
mod square_braced_counted;
mod steiner_chain;
mod steiner_chain_counted;
mod trammel_dragged;
mod triangle_by_equations;
mod triangle_from_sides;
mod triangle_that_cannot_be;
mod truss_edited;
mod turning_squares;
mod two_bar_arm_dragged;
mod wall_of_one_thickness;

use crate::Case;

pub fn case(id: &str) -> Option<Case> {
    Some(match id {
        "plane/arm-stretched-dragged" => Case::Solve(arm_stretched_dragged::state),
        "plane/belt-edited" => Case::Solve(belt_edited::state),
        "plane/butterfly-dragged" => Case::Solve(butterfly_dragged::state),
        "plane/chain-curled-edited" => Case::Solve(chain_curled_edited::state),
        "plane/circles-in-the-gaps" => Case::Solve(circles_in_the_gaps::state),
        "plane/coin-between-three" => Case::Solve(coin_between_three::state),
        "plane/ellipse-in-a-corner" => Case::Solve(ellipse_in_a_corner::state),
        "plane/ellipse-in-a-pentagon" => Case::Solve(ellipse_in_a_pentagon::state),
        "plane/elliptical-gears" => Case::Solve(elliptical_gears::state),
        "plane/four-bar" => Case::Solve(four_bar::state),
        "plane/four-bar-counted" => Case::Diagnose(four_bar_counted::state),
        "plane/four-bar-nearly-folding" => Case::Solve(four_bar_nearly_folding::state),
        "plane/girder-curled" => Case::Solve(girder_curled::state),
        "plane/hanging-chain" => Case::Solve(hanging_chain::state),
        "plane/incircle" => Case::Solve(incircle::state),
        "plane/jansen-leg" => Case::Solve(jansen_leg::state),
        "plane/line-touching-two-conics" => Case::Solve(line_touching_two_conics::state),
        "plane/longest-ladder-round-a-corner" => Case::Solve(longest_ladder_round_a_corner::state),
        "plane/malfatti" => Case::Solve(malfatti::state),
        "plane/malfatti-from-the-wrong-corners" => Case::Solve(malfatti_from_the_wrong_corners::state),
        "plane/pappus-counted" => Case::Diagnose(pappus_counted::state),
        "plane/peaucellier" => Case::Solve(peaucellier::state),
        "plane/right-triangle-agrees" => Case::Diagnose(right_triangle_agrees::state),
        "plane/right-triangle-conflicts" => Case::Diagnose(right_triangle_conflicts::state),
        "plane/rods-straight-counted" => Case::Diagnose(rods_straight_counted::state),
        "plane/rounded-rectangle-dragged" => Case::Solve(rounded_rectangle_dragged::state),
        "plane/saw-blade-dragged" => Case::Solve(saw_blade_dragged::state),
        "plane/shape-scaled-between-walls" => Case::Solve(shape_scaled_between_walls::state),
        "plane/sixteen-bars-moving" => Case::Solve(sixteen_bars_moving::state),
        "plane/square-braced-counted" => Case::Diagnose(square_braced_counted::state),
        "plane/steiner-chain" => Case::Solve(steiner_chain::state),
        "plane/steiner-chain-counted" => Case::Diagnose(steiner_chain_counted::state),
        "plane/trammel-dragged" => Case::Solve(trammel_dragged::state),
        "plane/triangle-by-equations" => Case::Solve(triangle_by_equations::state),
        "plane/triangle-from-sides" => Case::Solve(triangle_from_sides::state),
        "plane/triangle-that-cannot-be" => Case::Diagnose(triangle_that_cannot_be::state),
        "plane/truss-edited" => Case::Solve(truss_edited::state),
        "plane/turning-squares" => Case::Solve(turning_squares::state),
        "plane/two-bar-arm-dragged" => Case::Solve(two_bar_arm_dragged::state),
        "plane/wall-of-one-thickness" => Case::Solve(wall_of_one_thickness::state),
        _ => return None,
    })
}
