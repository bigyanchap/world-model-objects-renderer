# World Model Objects Renderer

A piece of software to render world model objects and demonstrate world
models. Written in Rust.

## Current state

We are very far from that goal. There is no renderer yet.

- [`material-modeling/`](material-modeling/): materials modeled as
  semi-structured JSON documents, one per material, source of truth.
  Real objects are created from these materials.
- [`real-life-objects/`](real-life-objects/): 506 real-life objects
  forged from those materials, one `.wmo` file per object, seeded by
  the YCB robotics manipulation benchmark set. All objects are empty
  and elemental; filling and combining come with emulators, later.

- [`ui/`](ui/): Forge Studio. Open `ui/index.html` in a browser.
  Select materials, lock; select objects, lock; choose ground and its
  exact color, lock; forge objects onto a white CAD canvas with
  gravity, mouse drag, and typed actions. Browse buttons open modal
  dialog boxes listing everything available.

Behaviour is realistic and mostly irreversible: a glass dropped on rock
shatters into pieces and never reassembles.

## Run what exists

```bash
cd material-modeling
cargo test --workspace
cargo run -p wmo-cli -- validate-materials
```
