# Material Modeling

The modeling of materials only. Real objects will be created from these
materials later. This is the foundation for the renderer, not the renderer
itself. Written in Rust. No Python.

Seed priors for world modelling. Not design allowables. Do not use the
materials data for real engineering decisions without checking a primary
source for the exact grade, temper, process, direction and temperature.

## Source of truth: JSON material documents

Materials are semi-structured JSON documents, one file per material in
`materials/`, plus `materials/index.json`. Design and rules are in
[`docs/material-format.md`](docs/material-format.md); the JSON Schema is
`schemas/material.schema.json`.

- Typed core: `material_id`, `name`, `kind` (solid, elastomer, fluid, gel,
  paste, powder, granular), `category`.
- Extensible property bag: every property we can find for a material goes
  in, with value, canonical unit, per-property status
  (`verified_prior`, `range_estimate`, `proxy_estimate`), and optionally
  range, conditions, source and notes.
- An absent property is unknown. Never zero, never invented.
- New properties enter the registry in
  `crates/wmo-core/src/material_doc.rs` first: one canonical name, one
  canonical unit. The validator rejects unregistered properties and
  non-canonical units.
- Hardness: the unit is the scale (HV, HB, HRC, Shore_A, Shore_D).
  Shore is never converted to a metal scale.

The CSV catalog (`data/materials_seed_catalog.csv`) is the original seed.
`data/materials_export.csv` is a generated export view of the JSON
documents. Neither is the source of truth anymore.

## Layout

- `materials/`: 200 material documents plus index. Source of truth.
- `crates/wmo-core`: material types, property registry, validation,
  CSV catalog parsing, migration and export.
- `crates/wmo-cli`: migrate, validate, export, sample object.
- `schemas/material.schema.json`: schema for material documents.
- `schemas/wmo_object.schema.json`: schema for `.wmo.json` object files
  referencing a material by `material_id`.
- `examples/object.wmo.json`: sample reference only, not a modeled object.
- `docs/material-format.md`: format design and known gaps.

Coverage: steels/cast irons 35, aluminum 20, copper/brass/bronze 20,
titanium 10, nickel/other metals 20, polymers/elastomers 35,
ceramics/glass 20, woods/composites 20, household/food/fluid 20.

Known gaps: density is missing for all 200 materials, and 18
household/food/fluid materials have no properties yet. Their right
properties (viscosity, density, rheology, bulk properties) are to be
researched and added per property, with source and status.

## Run

```bash
cargo test --workspace
cargo run -p wmo-cli -- validate-materials
cargo run -p wmo-cli -- migrate      # CSV seed -> materials/*.json
cargo run -p wmo-cli -- export-csv   # materials/*.json -> CSV view
cargo run -p wmo-cli                 # legacy CSV validation + sample
```
