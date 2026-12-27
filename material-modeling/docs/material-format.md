# Material format design

Decision (2026-12-27): materials are semi-structured JSON documents, one
file per material in `materials/`. Not a CSV table, and not fully
unstructured. The CSV catalog is now a seed and a generated export view.
The JSON documents are the source of truth.

## Why

A table forces every material into the same columns. Fluids have no yield
strength. Gels have no UTS. Powders have neither. And no table column
exists for viscosity, density, melting point, colour, or anything else we
find later. We should not miss any property we can find for a material.

Fully unstructured JSON fails the other way: `viscosity: 10`,
`viscosity_cP: 10000`, and `thick: true` cannot be trusted or compared.
Units get mixed silently.

Semi-structured keeps both: a typed core, an extensible property bag, and
a registry that controls names and units.

## Shape

```json
{
  "schema_version": "0.1.0",
  "material_id": "mat_honey",
  "name": "Honey",
  "kind": "fluid",
  "category": "food",
  "properties": {
    "density": {
      "value": 1420, "unit": "kg/m3", "status": "range_estimate",
      "conditions": { "temperature_c": 20 }
    },
    "viscosity_dynamic": {
      "value": 10, "unit": "Pa*s", "range": [2, 20],
      "status": "range_estimate",
      "conditions": { "temperature_c": 20 },
      "source": "..."
    }
  },
  "notes": "..."
}
```

Rules:

- `kind` is the behaviour class: solid, elastomer, fluid, gel, paste,
  powder, granular. It decides which properties make sense.
- Every property carries `value`, canonical `unit`, and `status`.
  Optional: `range` [low, high], `conditions`, `source`, `notes`.
- `status` is per property, not per material: `verified_prior`,
  `range_estimate`, or `proxy_estimate` (borrowed from a similar
  material, approximate only).
- An absent property is unknown. Never zero, never invented. A present
  property is never `null_missing`.
- Hardness: the unit is the scale (HV, HB, HRC, Shore_A, Shore_D).
  Shore is never converted to a metal scale.
- Canonical units are SI, except GPa and MPa for solid mechanics.

## Property registry

`PROPERTY_REGISTRY` in `crates/wmo-core/src/material_doc.rs` lists every
known property with its canonical unit: density, Young's modulus, yield,
UTS, ductility, fracture toughness, hardness, viscosity, surface tension,
rheology moduli, yield stress, angle of repose, particle size, melting
and boiling points, thermal conductivity, specific heat, expansion,
resistivity, refractive index, colour, flammability, and more.

To add a property: register it first (one name, one canonical unit),
then use it in material files. The validator rejects unregistered
properties and non-canonical units.

## Storage

One JSON file per material plus `materials/index.json` (catalog order).
This is the database for now: it diffs and reviews well in Git, and Rust
reads it directly. A real database earns its place later, when queries
over thousands of materials need it. The files import into one cleanly.

## Commands

```bash
cargo run -p wmo-cli -- migrate             # CSV seed -> materials/*.json
cargo run -p wmo-cli -- validate-materials  # validate all documents + coverage report
cargo run -p wmo-cli -- export-csv          # materials/*.json -> data/materials_export.csv
cargo run -p wmo-cli                        # legacy CSV validation + sample object
```

## Known gaps after migration

Migration invents nothing, so the gaps are visible in the coverage report:

- Density is missing for all 200 materials. Without it, weight, falling,
  floating and impact cannot be determined for any object.
- 18 household/food/fluid materials have no properties yet. Their right
  properties are viscosity, density, rheology and bulk properties, to be
  researched and added per property with source and status.
