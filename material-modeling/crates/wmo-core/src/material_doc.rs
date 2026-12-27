//! Semi-structured JSON material documents: the source of truth.
//!
//! One JSON file per material (`materials/mat_honey.json`). A typed core
//! (id, name, kind, category) plus an extensible property bag. Every
//! property carries its own value, unit, status, conditions and source,
//! so a verified density and a guessed viscosity never look equally
//! trustworthy. A property that is absent is unknown, never zero.
//!
//! New properties are welcome, but they enter the registry first: one
//! canonical name, one canonical unit. That is what keeps extensible
//! from becoming chaotic.

use crate::{DataStatus, HardnessScale, Material, Toughness};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

pub const MATERIAL_SCHEMA_VERSION: &str = "0.1.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialKind {
    Solid,
    Elastomer,
    Fluid,
    Gel,
    Paste,
    Powder,
    Granular,
}

impl std::fmt::Display for MaterialKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            MaterialKind::Solid => "solid",
            MaterialKind::Elastomer => "elastomer",
            MaterialKind::Fluid => "fluid",
            MaterialKind::Gel => "gel",
            MaterialKind::Paste => "paste",
            MaterialKind::Powder => "powder",
            MaterialKind::Granular => "granular",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PropertyValue {
    Number(f64),
    Text(String),
    Bool(bool),
}

impl PropertyValue {
    pub fn as_number(&self) -> Option<f64> {
        match self {
            PropertyValue::Number(v) => Some(*v),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Property {
    pub value: PropertyValue,
    /// Canonical unit from the registry, e.g. "kg/m3", "Pa*s", "GPa".
    /// For hardness the unit is the scale itself: "HV", "HB", "HRC",
    /// "Shore_A", "Shore_D". Shore is never converted to a metal scale.
    pub unit: String,
    /// Optional [low, high] range the value sits inside.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<[f64; 2]>,
    pub status: DataStatus,
    /// Conditions the value was measured or estimated at,
    /// e.g. {"temperature_c": 20, "direction": "along_grain"}.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub conditions: BTreeMap<String, serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

impl Property {
    pub fn number(value: f64, unit: &str, status: DataStatus) -> Self {
        Property {
            value: PropertyValue::Number(value),
            unit: unit.to_string(),
            range: None,
            status,
            conditions: BTreeMap::new(),
            source: None,
            notes: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaterialDocument {
    pub schema_version: String,
    pub material_id: String,
    pub name: String,
    pub kind: MaterialKind,
    pub category: String,
    /// Absent property = unknown. Never zero, never invented.
    #[serde(default)]
    pub properties: BTreeMap<String, Property>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

impl MaterialDocument {
    pub fn property(&self, name: &str) -> Option<&Property> {
        self.properties.get(name)
    }
    pub fn number(&self, name: &str) -> Option<f64> {
        self.properties.get(name).and_then(|p| p.value.as_number())
    }
}

/// One registered property: canonical name, canonical unit, value type.
pub struct PropertyDef {
    pub name: &'static str,
    pub unit: &'static str,
    /// Extra units allowed besides the canonical one (hardness scales).
    pub also_units: &'static [&'static str],
    pub numeric: bool,
    pub description: &'static str,
}

const fn def(name: &'static str, unit: &'static str, description: &'static str) -> PropertyDef {
    PropertyDef { name, unit, also_units: &[], numeric: true, description }
}

/// The property registry. Add a property here before using it in a
/// material file. Canonical units are SI, except the established
/// engineering units GPa and MPa for solid mechanics.
pub const PROPERTY_REGISTRY: &[PropertyDef] = &[
    // Identity / general
    def("density", "kg/m3", "Mass density"),
    def("bulk_density", "kg/m3", "Bulk density of a powder or granular material"),
    def("porosity_pct", "%", "Void fraction by volume"),
    def("water_content_pct", "%", "Water content by mass"),
    // Solid mechanics
    def("youngs_modulus", "GPa", "Young's modulus"),
    def("shear_modulus", "GPa", "Shear modulus"),
    def("bulk_modulus", "GPa", "Bulk modulus"),
    def("poisson_ratio", "1", "Poisson's ratio, dimensionless"),
    def("yield_strength", "MPa", "Tensile yield strength"),
    def("uts", "MPa", "Ultimate tensile strength"),
    def("compressive_strength", "MPa", "Compressive strength"),
    def("flexural_strength", "MPa", "Flexural strength; never entered as UTS"),
    def("ductility_pct", "%", "Elongation at break"),
    def("fracture_toughness_kic", "MPa*m^0.5", "Fracture toughness K_IC"),
    def("modulus_of_toughness", "MJ/m3", "Modulus of toughness, area under stress-strain curve"),
    PropertyDef {
        name: "hardness",
        unit: "HV",
        also_units: &["HB", "HRC", "Shore_A", "Shore_D"],
        numeric: true,
        description: "Hardness; the unit is the scale, never converted between scales",
    },
    def("friction_coefficient", "1", "Dry friction coefficient against a stated counterface"),
    def("restitution_coefficient", "1", "Coefficient of restitution"),
    // Fluids and rheology
    def("viscosity_dynamic", "Pa*s", "Dynamic viscosity"),
    def("viscosity_kinematic", "m2/s", "Kinematic viscosity"),
    def("surface_tension", "N/m", "Surface tension"),
    def("storage_modulus", "Pa", "Rheology storage modulus G'"),
    def("loss_modulus", "Pa", "Rheology loss modulus G''"),
    def("yield_stress", "Pa", "Rheology yield stress of a gel or paste"),
    def("ph", "1", "pH, dimensionless"),
    // Powders and granular
    def("angle_of_repose", "deg", "Angle of repose"),
    def("particle_size", "m", "Characteristic particle size"),
    // Thermal
    def("melting_point", "K", "Melting point"),
    def("boiling_point", "K", "Boiling point at stated pressure"),
    def("glass_transition_temperature", "K", "Glass transition temperature"),
    def("thermal_conductivity", "W/(m*K)", "Thermal conductivity"),
    def("specific_heat_capacity", "J/(kg*K)", "Specific heat capacity at constant pressure"),
    def("thermal_expansion_coefficient", "1/K", "Linear thermal expansion coefficient"),
    def("latent_heat_fusion", "J/kg", "Latent heat of fusion"),
    // Electrical / optical / chemical
    def("electrical_resistivity", "ohm*m", "Electrical resistivity"),
    def("dielectric_constant", "1", "Relative permittivity, dimensionless"),
    def("refractive_index", "1", "Refractive index, dimensionless"),
    PropertyDef {
        name: "color",
        unit: "text",
        also_units: &[],
        numeric: false,
        description: "Typical colour description",
    },
    PropertyDef {
        name: "flammability",
        unit: "text",
        also_units: &[],
        numeric: false,
        description: "Flammability description or rating",
    },
];

pub fn property_def(name: &str) -> Option<&'static PropertyDef> {
    PROPERTY_REGISTRY.iter().find(|d| d.name == name)
}

pub fn validate_document(doc: &MaterialDocument) -> Vec<String> {
    let mut errors = Vec::new();
    let id = &doc.material_id;
    if doc.schema_version != MATERIAL_SCHEMA_VERSION {
        errors.push(format!("{id}: schema_version {:?} != {MATERIAL_SCHEMA_VERSION:?}", doc.schema_version));
    }
    if !id.starts_with("mat_") || id.len() <= 4 {
        errors.push(format!("bad material_id: {id:?}"));
    }
    if doc.name.trim().is_empty() || doc.category.trim().is_empty() {
        errors.push(format!("{id}: empty name or category"));
    }
    for (name, prop) in &doc.properties {
        match property_def(name) {
            None => errors.push(format!(
                "{id}: property {name:?} is not in the registry; register it first"
            )),
            Some(def) => {
                if prop.unit != def.unit && !def.also_units.contains(&prop.unit.as_str()) {
                    errors.push(format!(
                        "{id}: property {name} unit {:?} is not canonical {:?}",
                        prop.unit, def.unit
                    ));
                }
                if def.numeric {
                    match prop.value.as_number() {
                        None => errors.push(format!("{id}: property {name} must be numeric")),
                        Some(v) if !v.is_finite() => {
                            errors.push(format!("{id}: property {name} is not finite"))
                        }
                        _ => {}
                    }
                }
            }
        }
        if prop.status == DataStatus::NullMissing {
            errors.push(format!(
                "{id}: property {name} is present but status is null_missing; absent means unknown"
            ));
        }
        if let Some([low, high]) = prop.range {
            if low > high {
                errors.push(format!("{id}: property {name} range low {low} > high {high}"));
            }
            if let Some(v) = prop.value.as_number() {
                if v < low || v > high {
                    errors.push(format!("{id}: property {name} value {v} outside range [{low}, {high}]"));
                }
            }
        }
    }
    errors
}

pub fn validate_documents(docs: &[MaterialDocument], expected: Option<usize>) -> Vec<String> {
    let mut errors = Vec::new();
    if let Some(expected) = expected {
        if docs.len() != expected {
            errors.push(format!("material count {} != {expected}", docs.len()));
        }
    }
    let mut seen: HashSet<&str> = HashSet::new();
    for doc in docs {
        if !seen.insert(doc.material_id.as_str()) {
            errors.push(format!("duplicate material_id: {}", doc.material_id));
        }
        errors.extend(validate_document(doc));
    }
    errors
}

/// Behaviour kind for a catalog row. Fluids, gels, pastes and powders
/// must not be forced into solid-mechanics columns.
pub fn kind_for(material_id: &str, category: &str) -> MaterialKind {
    match material_id {
        "mat_water_liquid" | "mat_seawater" | "mat_milk" | "mat_cooking_oil" | "mat_honey"
        | "mat_shampoo" => MaterialKind::Fluid,
        "mat_gelatin_gel" => MaterialKind::Gel,
        "mat_toothpaste" | "mat_butter" => MaterialKind::Paste,
        "mat_flour_powder" | "mat_table_salt" => MaterialKind::Powder,
        "mat_cooked_rice" => MaterialKind::Granular,
        _ => match category {
            "fluid" => MaterialKind::Fluid,
            "elastomer" => MaterialKind::Elastomer,
            _ => MaterialKind::Solid,
        },
    }
}

/// Migrate one CSV catalog row to a JSON material document.
/// Empty CSV fields become absent properties. Nothing is invented.
pub fn document_from_catalog_row(m: &Material) -> MaterialDocument {
    let status = m.data_status;
    let mut properties: BTreeMap<String, Property> = BTreeMap::new();
    let mut add = |name: &str, value: Option<f64>, unit: &str| {
        if let Some(v) = value {
            properties.insert(name.to_string(), Property::number(v, unit, status));
        }
    };
    add("youngs_modulus", m.youngs_modulus.map(|v| v.get()), "GPa");
    add("yield_strength", m.yield_strength.map(|v| v.get()), "MPa");
    add("uts", m.uts.map(|v| v.get()), "MPa");
    add("ductility_pct", m.ductility.map(|v| v.get()), "%");
    match m.toughness {
        Some(Toughness::Kic(v)) => add("fracture_toughness_kic", Some(v.get()), "MPa*m^0.5"),
        Some(Toughness::ModulusOfToughness(v)) => {
            add("modulus_of_toughness", Some(v.get()), "MJ/m3")
        }
        None => {}
    }
    if let Some(h) = m.hardness {
        let scale = match h.scale {
            HardnessScale::Vickers => "HV",
            HardnessScale::Brinell => "HB",
            HardnessScale::RockwellC => "HRC",
            HardnessScale::ShoreA => "Shore_A",
            HardnessScale::ShoreD => "Shore_D",
        };
        add("hardness", Some(h.value), scale);
    }

    MaterialDocument {
        schema_version: MATERIAL_SCHEMA_VERSION.to_string(),
        material_id: m.material_id.clone(),
        name: m.name.clone(),
        kind: kind_for(&m.material_id, &m.category),
        category: m.category.clone(),
        properties,
        notes: if m.notes.trim().is_empty() { None } else { Some(m.notes.clone()) },
    }
}

fn fmt_number(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        let s = format!("{v:.10}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// One CSV export row, in the original catalog column order.
/// The CSV is a generated view; the JSON documents are the source.
pub fn export_csv_row(doc: &MaterialDocument) -> Vec<String> {
    let num = |name: &str| doc.number(name).map(fmt_number).unwrap_or_default();
    let (toughness_mode, toughness_val) = if doc.property("fracture_toughness_kic").is_some() {
        ("K_IC".to_string(), num("fracture_toughness_kic"))
    } else if doc.property("modulus_of_toughness").is_some() {
        ("modulus_of_toughness".to_string(), num("modulus_of_toughness"))
    } else {
        (String::new(), String::new())
    };
    let (hardness_scale, hardness_val) = match doc.property("hardness") {
        Some(p) => (p.unit.clone(), num("hardness")),
        None => (String::new(), String::new()),
    };
    let data_status = if doc.properties.is_empty() {
        "null_missing"
    } else if doc.properties.values().all(|p| p.status == DataStatus::VerifiedPrior) {
        "verified_prior"
    } else {
        "range_estimate"
    };
    vec![
        doc.material_id.clone(),
        doc.name.clone(),
        doc.category.clone(),
        num("youngs_modulus"),
        num("yield_strength"),
        num("uts"),
        num("ductility_pct"),
        toughness_mode,
        toughness_val,
        hardness_scale,
        hardness_val,
        data_status.to_string(),
        doc.notes.clone().unwrap_or_default(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn honey() -> MaterialDocument {
        let mut properties = BTreeMap::new();
        let mut viscosity = Property::number(10.0, "Pa*s", DataStatus::RangeEstimate);
        viscosity.range = Some([2.0, 20.0]);
        viscosity.conditions.insert("temperature_c".into(), serde_json::json!(20));
        properties.insert("viscosity_dynamic".into(), viscosity);
        properties.insert("density".into(), Property::number(1420.0, "kg/m3", DataStatus::RangeEstimate));
        MaterialDocument {
            schema_version: MATERIAL_SCHEMA_VERSION.into(),
            material_id: "mat_honey".into(),
            name: "Honey".into(),
            kind: MaterialKind::Fluid,
            category: "food".into(),
            properties,
            notes: None,
        }
    }

    #[test]
    fn fluid_properties_validate_and_absent_is_unknown() {
        let doc = honey();
        assert!(validate_document(&doc).is_empty());
        assert_eq!(doc.number("viscosity_dynamic"), Some(10.0));
        assert_eq!(doc.number("youngs_modulus"), None);
    }

    #[test]
    fn unregistered_property_is_rejected() {
        let mut doc = honey();
        doc.properties.insert("thickness_feel".into(), Property::number(9.0, "1", DataStatus::RangeEstimate));
        let errors = validate_document(&doc);
        assert!(errors.iter().any(|e| e.contains("not in the registry")), "{errors:?}");
    }

    #[test]
    fn wrong_unit_is_rejected() {
        let mut doc = honey();
        doc.properties.insert("viscosity_dynamic".into(), Property::number(10000.0, "cP", DataStatus::RangeEstimate));
        let errors = validate_document(&doc);
        assert!(errors.iter().any(|e| e.contains("not canonical")), "{errors:?}");
    }

    #[test]
    fn value_outside_range_is_rejected() {
        let mut doc = honey();
        doc.properties.get_mut("viscosity_dynamic").unwrap().value = PropertyValue::Number(50.0);
        let errors = validate_document(&doc);
        assert!(errors.iter().any(|e| e.contains("outside range")), "{errors:?}");
    }

    #[test]
    fn seed_catalog_migrates_to_200_valid_documents() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/materials_seed_catalog.csv");
        let bytes = std::fs::read(path).expect("seed catalog exists");
        let catalog = crate::parse_catalog(&bytes, Some(200)).expect("catalog valid");
        let docs: Vec<MaterialDocument> =
            catalog.materials.iter().map(document_from_catalog_row).collect();
        assert_eq!(docs.len(), 200);
        assert!(validate_documents(&docs, Some(200)).is_empty());

        let honey = docs.iter().find(|d| d.material_id == "mat_honey").unwrap();
        assert_eq!(honey.kind, MaterialKind::Fluid);
        assert!(honey.properties.is_empty(), "empty CSV fields stay absent, not invented");

        let steel = docs.iter().find(|d| d.material_id == "mat_steel_a36").unwrap();
        assert_eq!(steel.kind, MaterialKind::Solid);
        assert_eq!(steel.number("youngs_modulus"), Some(200.0));
        assert_eq!(steel.number("fracture_toughness_kic"), Some(50.0));
        assert_eq!(steel.property("hardness").unwrap().unit, "HB");

        // Export view reproduces the catalog values row for row.
        for (material, doc) in catalog.materials.iter().zip(&docs) {
            let row = export_csv_row(doc);
            assert_eq!(row[0], material.material_id);
            assert_eq!(row[3], material.youngs_modulus.map(|v| fmt_number(v.get())).unwrap_or_default());
            assert_eq!(row[5], material.uts.map(|v| fmt_number(v.get())).unwrap_or_default());
        }
    }
}
