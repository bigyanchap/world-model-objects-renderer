# Real-life objects: .wmo format and the 500-object forge plan

Real-life objects live in their own folder, `real-life-objects/`, separate
from `material-modeling/`. Materials are modeled first. Real objects are
forged from those materials. If an object needs a material that does not
exist yet, the material is added to `material-modeling/materials/` first,
for example paper for a paper cup.

## The .wmo extension

No invention is needed to make the extension. A file extension is a name
plus a format specification. `.wmo` files contain JSON, start with
`"format": "wmo"` and a version, and are validated against
`schemas/wmo.schema.json`. Anyone can read them with a JSON parser. What
we must invent, and own, is the meaning of the fields: parts, geometry,
mass, grasp, and behaviour.

## What one object holds

- `object_id`, `name`, `category`, optional `benchmark_ref`
  (for example a YCB robotics benchmark object).
- `parts`: each part references a material by `material_id`, with role
  and mass fraction. A hammer is a steel head and a wooden handle, not
  one averaged material.
- `geometry`: shape, bounding dimensions in metres, wall thickness and
  hollowness for containers.
- `mass_kg`, `center_of_mass_m`, `grasp` hints for a robot hand.
- `behavior`: failure mode, reversibility, fragmenting, deformable,
  spillable contents, and explicit state transitions.
- `data_status`: dimensions and mass are typical values, marked
  `range_estimate` unless measured.

## Realistic behaviour rule

Damage is irreversible unless physics says otherwise. A glass tumbler
dropped on rock goes `intact -> shattered_fragments`, `reversible: false`,
`fragmenting: true`. The pieces never come back together. A tennis ball
compresses and recovers, `reversible: true`, until it is punctured. A
paper cup crushes and weakens when wet. Behaviour comes from the material
of the part that fails, not from the object name.

## The 500-object forge plan

Seeded by the robotics manipulation benchmarks, starting with the YCB
object set (77 standardized household objects used for grasping and
manipulation research), then widened to the objects robots actually meet:

- Kitchenware and tableware: 80
- Food and drink items: 70
- Tools and hardware: 70
- Household and cleaning: 60
- Office and school: 50
- Toys, sports and shapes: 60
- Containers and packaging: 50
- Personal care and medical: 30
- Garden and outdoor: 30

Total: 500 distinct objects, one `.wmo` file each in `objects/`, plus an
index. Missing materials are added as they are found. Every object is
validated: schema, material references exist, mass fractions sum to 1,
dimensions and mass positive, behaviour consistent with its materials.

## Decisions by Bigyan, 2026-12-27

1. Dimensions and mass: exact measured values where YCB publishes them.
   If not found, typical values. If no typical value is found, a
   proportionate guessed value, marked `proxy_estimate`.
2. All objects empty for now. Objects in this folder are elemental.
   They are filled or combined with other objects only when emulators
   run, later. Sound when two objects bump is wanted later, not now.
3. Behaviour: failure mode and state transitions as designed here.
   No numeric drop thresholds for now.
