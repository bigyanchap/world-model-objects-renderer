# Real-Life Objects

Real-life objects forged from the materials in `../material-modeling/`.
One `.wmo` file per object in `objects/`, plus `objects/index.json`.
Format design is in [`docs/object-format.md`](docs/object-format.md);
the schema is `schemas/wmo.schema.json`. Forge catalog parts are kept in
`forge-data/` as the source lists the objects were generated from.

Current state: **506 objects forged**, seeded by the YCB robotics
manipulation benchmark set (69 objects carry a `benchmark_ref`).
All objects are empty and elemental. They are filled or combined with
other objects only when emulators run, later.

Behaviour is realistic and mostly irreversible: a glass dropped on rock
shatters into pieces and never reassembles.

Validate from `../material-modeling/`:

```bash
cargo run -p wmo-cli -- validate-objects
```
