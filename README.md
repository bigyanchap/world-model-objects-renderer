# World Model Objects Renderer

A piece of software to render world model objects and demonstrate world
models. Written in Rust.

## Current state

We are very far from that goal. What exists today is only the modeling of
materials. Real objects will be created from these materials later. There
is no renderer yet, and no real object has been modeled yet.

That work lives in [`material-modeling/`](material-modeling/):

- `material-modeling/crates/wmo-core`: material types and catalog validation
- `material-modeling/crates/wmo-cli`: catalog validator and sample generator
- `material-modeling/data/materials_seed_catalog.csv`: 200-material seed catalog
- `material-modeling/schemas/wmo_object.schema.json`: schema for `.wmo.json`
  files that reference a material by `material_id`
- `material-modeling/examples/object.wmo.json`: sample reference only,
  not a modeled real object

## Run what exists

```bash
cd material-modeling
cargo test --workspace
cargo run -p wmo-cli
```
