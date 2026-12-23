# What a dream solver can do

gcsbench is a list of things to ask of a constraint solver, whether or not any solver can do them yet.
A case nobody passes is a target, not a mistake. This page is the list: what is asked, who says
their solver does it, and which cases ask it here.

The first part is what the makers of commercial solvers say theirs do. The benchmark aims there first.
The second goes past what they say.

**A caution on the "says so" column.** It is read from public datasheets, product pages and release
notes. It is not tested here, since none of these solvers is on the board, and a maker may do more than
it publishes. *D-Cubed* is Siemens' 2D and 3D DCM, *C3D* is C3D Labs' solver, and *LGS* is LEDAS'. A
dash means that none of the sources says it in so many words.

## What commercial solvers say they do

### In a plane

| asked | says so | cases |
|---|---|---|
| points, lines, circles; distance, angle, radius, parallel, perpendicular, tangent, concentric | D-Cubed [1], C3D [2] | [triangle-from-sides](../cases/plane/triangle-from-sides.md), [incircle](../cases/plane/incircle.md), [malfatti](../cases/plane/malfatti.md), [coin-between-three](../cases/plane/coin-between-three.md), [truss-edited](../cases/plane/truss-edited.md), [rounded-rectangle-dragged](../cases/plane/rounded-rectangle-dragged.md) |
| ellipses and conics | D-Cubed [1] | [ellipse-in-a-corner](../cases/plane/ellipse-in-a-corner.md), [line-touching-two-conics](../cases/plane/line-touching-two-conics.md), [ellipse-in-a-pentagon](../cases/plane/ellipse-in-a-pentagon.md) |
| splines, tangent to other curves | D-Cubed [1] | [coin-between-curves](../cases/plane/coin-between-curves.md), [cam-with-a-drawn-profile](../cases/plane/cam-with-a-drawn-profile.md) |
| the length of a curve | D-Cubed [1], C3D [2] | [cable-lengthened](../cases/plane/cable-lengthened.md), [belt-edited](../cases/plane/belt-edited.md) |
| G2 where curves join | C3D [2] | [road-blend](../cases/plane/road-blend.md) |
| G3 where curves join | D-Cubed [3] | [blend-without-a-jerk](../cases/plane/blend-without-a-jerk.md) |
| splines through given points, with given directions and derivatives | D-Cubed [4], C3D [2] | [curve-through-points-edited](../cases/plane/curve-through-points-edited.md) |
| offset curves, and equal distances between them | D-Cubed [5], C3D [2] | [wall-of-one-thickness](../cases/plane/wall-of-one-thickness.md) |
| equal lengths, radii and distances, and lengths of different kinds made equal | D-Cubed [1], [6] | [strip-bent-halfway](../cases/plane/strip-bent-halfway.md) |
| symmetry, midpoint and patterns | D-Cubed [1], [5] | [saw-blade-dragged](../cases/plane/saw-blade-dragged.md), [butterfly-dragged](../cases/plane/butterfly-dragged.md) |
| equations between dimensions | D-Cubed [1], C3D [2], LGS [7] | [triangle-by-equations](../cases/plane/triangle-by-equations.md) |
| dimensions with limits | C3D [2] (interval dimensions) | [rod-against-a-stop-dragged](../cases/plane/rod-against-a-stop-dragged.md) |
| the area inside a profile, and its perimeter | D-Cubed's PGM [1] | [profile-of-a-given-area](../cases/plane/profile-of-a-given-area.md) |
| rigid and scalable sets | D-Cubed [8] | [shape-scaled-between-walls](../cases/plane/shape-scaled-between-walls.md) |
| what is free, said twice or in conflict | C3D [2], LGS [7] | [four-bar-counted](../cases/plane/four-bar-counted.md), [steiner-chain-counted](../cases/plane/steiner-chain-counted.md), [rods-straight-counted](../cases/plane/rods-straight-counted.md), [double-banana-counted](../cases/space/double-banana-counted.md), [right-triangle-agrees](../cases/plane/right-triangle-agrees.md), [right-triangle-conflicts](../cases/plane/right-triangle-conflicts.md) |
| large sketches, solved where they change | D-Cubed [9] | [girder-curled](../cases/plane/girder-curled.md), [chain-curled-edited](../cases/plane/chain-curled-edited.md), [turning-squares](../cases/plane/turning-squares.md) |
| linkages, driven by an angle | – | [four-bar](../cases/plane/four-bar.md), [peaucellier](../cases/plane/peaucellier.md), [jansen-leg](../cases/plane/jansen-leg.md), [steiner-chain](../cases/plane/steiner-chain.md) |
| dragging | D-Cubed [1], [6], [8] | [two-bar-arm-dragged](../cases/plane/two-bar-arm-dragged.md), [arm-stretched-dragged](../cases/plane/arm-stretched-dragged.md), [trammel-dragged](../cases/plane/trammel-dragged.md) |

### In space

| asked | says so | cases |
|---|---|---|
| points, lines and planes; distance and angle | D-Cubed [1] | [tetrahedron-from-edges](../cases/space/tetrahedron-from-edges.md), [common-perpendicular](../cases/space/common-perpendicular.md), [line-across-four](../cases/space/line-across-four.md), [stewart-platform](../cases/space/stewart-platform.md), [mast-of-tetrahedra](../cases/space/mast-of-tetrahedra.md) |
| spheres, cylinders, cones and tori, tangent to one another | D-Cubed [1] | [ball-among-four](../cases/space/ball-among-four.md), [string-wound-round-a-pipe](../cases/space/string-wound-round-a-pipe.md) |
| spline curves, and lengths along them | D-Cubed [1] | [bead-along-a-wire](../cases/space/bead-along-a-wire.md) |
| spline surfaces | D-Cubed [1] | [line-touching-a-surface](../cases/space/line-touching-a-surface.md), [plane-touching-a-surface](../cases/space/plane-touching-a-surface.md), [ball-over-hills](../cases/space/ball-over-hills.md), [rod-over-hills-dragged](../cases/space/rod-over-hills-dragged.md) |
| swept and general parametric surfaces | D-Cubed [1] | [plane-on-a-bent-pipe](../cases/space/plane-on-a-bent-pipe.md), [pipe-turned-until-it-touches](../cases/space/pipe-turned-until-it-touches.md) |
| dragging in space | – | [rod-on-two-wires-dragged](../cases/space/rod-on-two-wires-dragged.md) |
| limits | D-Cubed [1] (bounded dimensions) | [crane-trolley-dragged](../cases/assembly/crane-trolley-dragged.md) |
| accuracy far from the origin | D-Cubed [10] | [mast-on-the-survey-grid](../cases/space/mast-on-the-survey-grid.md) |

### Assemblies

| asked | says so | cases |
|---|---|---|
| rigid parts placed by mates and joints | D-Cubed [1], C3D [2] | [block-in-a-corner](../cases/assembly/block-in-a-corner.md), [door-counted](../cases/assembly/door-counted.md), [bennett-counted](../cases/assembly/bennett-counted.md), [kaleidocycle-counted](../cases/assembly/kaleidocycle-counted.md) |
| mechanisms, driven | D-Cubed [1] | [slider-crank](../cases/assembly/slider-crank.md), [universal-joint](../cases/assembly/universal-joint.md), [delta-robot](../cases/assembly/delta-robot.md), [telescope-near-zenith](../cases/assembly/telescope-near-zenith.md) |
| parts dragged | – | [lamp-dragged](../cases/assembly/lamp-dragged.md), [sarrus-dragged](../cases/assembly/sarrus-dragged.md), [scissor-lift-dragged](../cases/assembly/scissor-lift-dragged.md) |
| cams | C3D [2] | [barrel-cam](../cases/assembly/barrel-cam.md), [roller-on-a-tangent-cam](../cases/plane/roller-on-a-tangent-cam.md) |
| gears, rack and pinion, screws | C3D [2] (gears and rack) | [planetary-gears](../cases/assembly/planetary-gears.md), [screw-jack](../cases/assembly/screw-jack.md), [differential](../cases/assembly/differential.md) |
| patterns of parts | C3D [2] | [iris](../cases/assembly/iris.md) |
| parts that touch, slide and part again | D-Cubed's AEM [1] | [blocks-pushed-dragged](../cases/assembly/blocks-pushed-dragged.md) |

## Past what they say

None of the sources below mentions these. That is not proof that no solver does them.

| asked | why it is hard | cases |
|---|---|---|
| curvature given at a point the solver finds | second derivatives, and the point slides as it solves | [circle-of-curvature](../cases/plane/circle-of-curvature.md) |
| the circle of curvature of a curve in space | the same, and its plane is unknown as well | [circle-of-curvature-in-space](../cases/space/circle-of-curvature-in-space.md) |
| one plane touching several freeform surfaces | six unknown contact parameters, settled together | [plane-on-three-surfaces](../cases/space/plane-on-three-surfaces.md) |
| a part standing on a freeform surface | several contacts on one rigid part | [stool-on-uneven-ground](../cases/assembly/stool-on-uneven-ground.md) |
| a freeform part held square to a tool along a path | five axes that must stay on one branch | [five-axis-mill](../cases/assembly/five-axis-mill.md) |
| a mechanism that moves though counting says it cannot | the constraints depend on one another at every pose | [turning-squares](../cases/plane/turning-squares.md), [bennett-linkage](../cases/assembly/bennett-linkage.md), [kaleidocycle](../cases/assembly/kaleidocycle.md), [sarrus-dragged](../cases/assembly/sarrus-dragged.md), [sixteen-bars-moving](../cases/plane/sixteen-bars-moving.md), [sheet-folded-by-miura](../cases/assembly/sheet-folded-by-miura.md) |
| motion past a near-singular pose | two branches almost meet | [four-bar-nearly-folding](../cases/plane/four-bar-nearly-folding.md), [tripod-nearly-flat](../cases/space/tripod-nearly-flat.md), [kaleidocycle](../cases/assembly/kaleidocycle.md), [arm-past-its-wrist](../cases/assembly/arm-past-its-wrist.md) |
| dragging against a limit | the answer is the nearest place allowed, not a failure | [rod-against-a-stop-dragged](../cases/plane/rod-against-a-stop-dragged.md), [crane-trolley-dragged](../cases/assembly/crane-trolley-dragged.md), [coin-dragged-past-two-posts](../cases/plane/coin-dragged-past-two-posts.md) |
| a theorem seen as redundant, not as conflict | rounding makes the two look alike | [pappus-counted](../cases/plane/pappus-counted.md), [square-braced-counted](../cases/plane/square-braced-counted.md) |
| the least or greatest curvature of a surface given at a point | second derivatives in two directions | [largest-cutter](../cases/space/largest-cutter.md) |
| a developable strip between two curves | one tangent plane along each ruling | [ruling-of-a-developable](../cases/space/ruling-of-a-developable.md) |
| gears that are not round | where they touch does not always say how they turn; only no slip does | [elliptical-gears](../cases/plane/elliptical-gears.md) |
| two freeform surfaces rolling on each other | contact, and no slip | [bump-rolled-on-a-bump](../cases/assembly/bump-rolled-on-a-bump.md) |
| one figure whose parts differ eight thousandfold in size | a tolerance that suits the large says nothing of the small | [circles-in-the-gaps](../cases/plane/circles-in-the-gaps.md) |
| the solution whose sides are given, from a start on the wrong ones | nearness and sides point to different answers | [malfatti-from-the-wrong-corners](../cases/plane/malfatti-from-the-wrong-corners.md) |
| a dimension at the most it can be | two solutions meet there, and the equations are singular | [prism-with-struts-at-their-longest](../cases/space/prism-with-struts-at-their-longest.md) |
| what gives a little told from what moves | counting to first order cannot tell them apart | [shaky-icosahedron-counted](../cases/space/shaky-icosahedron-counted.md) |
| a large frame from a rough start | over a hundred distances, all bound up together | [ball-of-struts](../cases/space/ball-of-struts.md) |
| contact that passes from one face to the next | which face is touched changes as it moves | [roller-on-a-tangent-cam](../cases/plane/roller-on-a-tangent-cam.md), [pencil-rolled-across-a-desk](../cases/assembly/pencil-rolled-across-a-desk.md), [water-in-a-tilted-glass](../cases/plane/water-in-a-tilted-glass.md) |
| a joint that takes hold and lets go | what is constrained changes as it moves | [geneva-wheel](../cases/assembly/geneva-wheel.md), [ratchet](../cases/assembly/ratchet.md) |
| volume or a center of mass as a dimension | an integral over the whole figure | [plate-balanced-on-a-pin](../cases/plane/plate-balanced-on-a-pin.md), [barge-with-a-moving-load](../cases/plane/barge-with-a-moving-load.md), [water-in-a-tilted-glass](../cases/plane/water-in-a-tilted-glass.md), [water-in-a-box-tilted-two-ways](../cases/assembly/water-in-a-box-tilted-two-ways.md) |
| every solution, or proof that there is none | a local solver finds one | [coins-touching-three-counted](../cases/plane/coins-touching-three-counted.md), [triangle-that-cannot-be](../cases/plane/triangle-that-cannot-be.md), [triangles-joined-by-three-rods-counted](../cases/plane/triangles-joined-by-three-rods-counted.md), [lines-touching-four-spheres-counted](../cases/space/lines-touching-four-spheres-counted.md), [platform-on-six-legs-counted](../cases/assembly/platform-on-six-legs-counted.md) |
| the least or the greatest of something | no equation is given: the solver must find where nothing gets better | [hanging-chain](../cases/plane/hanging-chain.md), [longest-ladder-round-a-corner](../cases/plane/longest-ladder-round-a-corner.md), [twelve-points-as-far-apart-as-can-be](../cases/space/twelve-points-as-far-apart-as-can-be.md) |
| where a part stands because of where it has been | the same numbers have many answers, and only the way there tells which | [ratchet](../cases/assembly/ratchet.md), [ball-rolled-round-a-square](../cases/assembly/ball-rolled-round-a-square.md), [string-wound-round-a-pipe](../cases/space/string-wound-round-a-pipe.md) |
| a closed body folded up from flat | thirty edges must meet, and a dozen parts turn a long way at once | [dodecahedron-folded-from-its-net](../cases/assembly/dodecahedron-folded-from-its-net.md) |

## Sources

1. Siemens, [D-Cubed components datasheet](https://www.plm.automation.siemens.com/media/global/de/Siemens-PLM-D-Cubed-components-fs-4834-A3_tcm53-60564.pdf), 2018.
2. C3D Labs, [C3D Solver](https://c3dlabs.com/en/products/c3d-toolkit/solver/).
3. Siemens, [2D DCM version 71](https://blogs.sw.siemens.com/plm-components/d-cubed-2d-dcm-version-71-0/).
4. Siemens, flexible splines in the DCM, [part 1](https://blogs.sw.siemens.com/plm-components/flexible-spline-curve-control-in-the-d-cubed-dimensional-constraint-manager-dcm-part-1/) and [part 2](https://blogs.sw.siemens.com/plm-components/flexible-spline-curve-control-in-the-d-cubed-dimensional-constraint-manager-dcm-part-2/).
5. Siemens, [D-Cubed 2D components, version 76](https://blogs.sw.siemens.com/plm-components/d-cubed-2d-components-version-76-release/).
6. Siemens, D-Cubed 2D components, [version 79](https://blogs.sw.siemens.com/plm-components/d-cubed-2d-components-version-79-release/) and [version 80](https://blogs.sw.siemens.com/plm-components/whats-new-in-d-cubed-2d-dcm-and-pgm-version-80-0/).
7. LEDAS, [the LGS solver](https://graphicon.ru/html/2005/proceedings/papers/preis_kazakov.pdf), GraphiCon 2005.
8. Siemens, [2D DCM version 70](https://blogs.sw.siemens.com/plm-components/d-cubed-2d-dcm-version-70-0/).
9. Siemens, [2D DCM version 72](https://blogs.sw.siemens.com/plm-components/d-cubed-2d-dcm-version-72-0/).
10. Siemens, [D-Cubed 3D components, version 58](https://blogs.sw.siemens.com/plm-components/d-cubed-3d-components-v58/).
