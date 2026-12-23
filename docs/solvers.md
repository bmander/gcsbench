# The solvers

The five on the board are there to be measured against [the list of what a dream solver can
do](dream.md), and more cases matter more now than more solvers. The rest of this page is every
constraint solver behind an application on [brepbench.org's
list](https://brepbench.org/applications.html), and where each stands.

## On the board

| solver | used by | called through |
|---|---|---|
| geomsolver | geomsolver | its Rust crate, the cases written in Solvent |
| PlaneGCS | FreeCAD's sketcher, SALOME, SindriCAD, FundaCAD, extrudo, Kerno, Loböle, MCL Web Client, Open Poly | `@salusoft89/planegcs`, WebAssembly |
| SolveSpace | SolveSpace, Dune 3D, Pliable | libslvs, C++ |
| OndselSolver | FreeCAD's assemblies | `pyondsel`, Python |
| ezpz | Zoo Design Studio | its Rust crate |

## With source to build from, not on the board

- **Libraries used by others:** SketchSolve (Macad|3D); NLopt and CasADi, as CadQuery's sketches and
  assemblies pose their constraints to them; brepkit's (brepjs); next.BREP's (BREPcode, next.BREP.io).
- **An application's own solver, in its repository:** 3DCraft, AnvilCAD, BreezeCAD, CADIO, cadrs, Calibr,
  FluidCAD, Form Studio, FreeShape, geop and Workpiece, InventCraft, JumpStart 3D, Limo-CAD, Materializr,
  MitCad, Open CAD Studio, PartMode, popkern live, QymCAD, ShapeCraft, SolidCraft, superGeometry.app,
  Thrivima, vcad, WerkFab. Whether each can be called without its application is not yet looked into.

## Closed

These need a licence, or someone who has one to run the cases: D-Cubed's 2D and 3D DCM (NX, SOLIDWORKS,
Solid Edge, Onshape and others), LGS (BricsCAD), CDS (CATIA), C3D Solver (KOMPAS-3D), T-FLEX CAD's,
Fusion's and garlic (Chili3D).

## Solver not known

Crane3D, EzyCad, JupyterCAD, Narwhal 3D, OpenZCAD, ShapeIt, Creo and Inventor.
