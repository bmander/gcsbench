# The solvers

The seven on the board are there to be measured against [the list of what a dream solver can
do](dream.md). Five came from the applications on [brepbench.org's
list](https://brepbench.org/applications.html), and the rest of this page is where every other solver behind
one of those stands. Two, gcs and Ansatz, were looked for on their own account, as the strongest open solvers
found of sketches and of assemblies.

## On the board

| solver | used by | called through |
|---|---|---|
| geomsolver | geomsolver | its Rust crate, the cases written in Solvent |
| PlaneGCS | FreeCAD's sketcher, SALOME, SindriCAD, FundaCAD, extrudo, Kerno, Loböle, MCL Web Client, Open Poly | `@salusoft89/planegcs`, WebAssembly |
| SolveSpace | SolveSpace, Dune 3D, Pliable | libslvs, C++ |
| OndselSolver | FreeCAD's assemblies | `pyondsel`, Python |
| ezpz | Zoo Design Studio | its Rust crate |
| gcs | no application known | its Rust crate, at a commit of its repository |
| Ansatz | no application known | `ansatz-wasm`, WebAssembly |

## With source to build from, not on the board

- **Libraries used by others:** SketchSolve (Macad|3D); NLopt and CasADi, as CadQuery's sketches and
  assemblies pose their constraints to them; brepkit's (brepjs); next.BREP's (BREPcode, next.BREP.io).
- **An application's own solver, in its repository:** 3DCraft, AnvilCAD, BreezeCAD, CADIO, cadrs, Calibr,
  FluidCAD, Form Studio, FreeShape, geop and Workpiece, InventCraft, JumpStart 3D, Limo-CAD, Materializr,
  MitCad, Open CAD Studio, PartMode, popkern live, QymCAD, ShapeCraft, SolidCraft, superGeometry.app,
  Thrivima, vcad, WerkFab. Whether each can be called without its application is not yet looked into.

- **Not from that list, and not tried yet:** Drake's inverse kinematics (robots: it states a figure as a program
  for an optimizer), Frontier (Geoplexity), NoteCAD.

## Closed

These need a licence, or someone who has one to run the cases. Siemens lends D-Cubed's for 60 days, to
makers of commercial software. They are: D-Cubed's 2D and 3D DCM (NX, SOLIDWORKS,
Solid Edge, Onshape and others), LGS (BricsCAD), CDS (CATIA), C3D Solver (KOMPAS-3D), T-FLEX CAD's,
Fusion's and garlic (Chili3D).

## Solver not known

Crane3D, EzyCad, JupyterCAD, Narwhal 3D, OpenZCAD, ShapeIt, Creo and Inventor.
