# World Model Objects Renderer

A piece of software to render world model objects and demonstrate world
models. Written in Rust.

## Current state

We are very far from that goal. What exists today is only the modeling of
the world model objects: their types, their materials, and the file format
that references them. There is no renderer yet.

That work lives in [`object-modeling/`](object-modeling/):

- `object-modeling/crates/wmo-core`: object and material types, catalog validation
- `object-modeling/crates/wmo-cli`: catalog validator and sample object generator
- `object-modeling/data/materials_seed_catalog.csv`: 200-material seed catalog
- `object-modeling/schemas/wmo_object.schema.json`: schema for `.wmo.json` objects
- `object-modeling/examples/object.wmo.json`: sample object

## Run what exists

```bash
cd object-modeling
cargo test --workspace
cargo run -p wmo-cli
```
