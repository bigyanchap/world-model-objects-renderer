//! World Model Objects core.
//!
//! Design rules enforced by the types in this crate:
//! - An empty catalog field is `None` (unknown), never zero.
//! - Toughness always carries its mode; hardness always carries its scale.
//! - Units are newtypes, so GPa and MPa cannot be mixed by accident.

pub mod material_doc;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::fmt;

pub const EXPECTED_HEADER: [&str; 13] = [
    "material_id",
    "name",
    "category",
    "youngs_modulus_gpa",
    "yield_strength_mpa",
    "uts_mpa",
    "ductility_pct",
    "toughness_mode",
    "toughness_val",
    "hardness_scale",
    "hardness_val",
    "data_status",
    "notes",
];

macro_rules! unit {
    ($name:ident, $doc:expr) => {
        #[doc = $doc]
        #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub f64);
        impl $name {
            pub fn get(self) -> f64 {
                self.0
            }
        }
    };
}
unit!(Gpa, "Gigapascals. Used for Young's modulus.");
unit!(Mpa, "Megapascals. Used for yield strength and UTS.");
unit!(Percent, "Percent elongation at break.");
unit!(MpaSqrtM, "MPa*sqrt(m). Fracture toughness K_IC.");
unit!(MjPerM3, "MJ/m^3. Modulus of toughness.");

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Toughness {
    /// Fracture toughness, MPa*sqrt(m).
    Kic(MpaSqrtM),
    /// Modulus of toughness, MJ/m^3.
    ModulusOfToughness(MjPerM3),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HardnessScale {
    #[serde(rename = "HV")]
    Vickers,
    #[serde(rename = "HB")]
    Brinell,
    #[serde(rename = "HRC")]
    RockwellC,
    #[serde(rename = "Shore_A")]
    ShoreA,
    #[serde(rename = "Shore_D")]
    ShoreD,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Hardness {
    pub scale: HardnessScale,
    pub value: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataStatus {
    VerifiedPrior,
    RangeEstimate,
    /// Borrowed from a similar material or archetype. Approximate only.
    ProxyEstimate,
    NullMissing,
}

impl fmt::Display for DataStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            DataStatus::VerifiedPrior => "verified_prior",
            DataStatus::RangeEstimate => "range_estimate",
            DataStatus::ProxyEstimate => "proxy_estimate",
            DataStatus::NullMissing => "null_missing",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Material {
    pub material_id: String,
    pub name: String,
    pub category: String,
    pub youngs_modulus: Option<Gpa>,
    pub yield_strength: Option<Mpa>,
    pub uts: Option<Mpa>,
    pub ductility: Option<Percent>,
    pub toughness: Option<Toughness>,
    pub hardness: Option<Hardness>,
    pub data_status: DataStatus,
    pub notes: String,
    /// SHA-256 of the canonical JSON of the raw catalog row
    /// (sorted keys, empty fields as null, values as written).
    pub row_sha256: String,
}

#[derive(Debug, Clone)]
pub struct Catalog {
    pub materials: Vec<Material>,
    pub sha256: String,
}

impl Catalog {
    pub fn get(&self, material_id: &str) -> Option<&Material> {
        self.materials.iter().find(|m| m.material_id == material_id)
    }
    pub fn category_counts(&self) -> BTreeMap<&str, usize> {
        let mut counts = BTreeMap::new();
        for m in &self.materials {
            *counts.entry(m.category.as_str()).or_insert(0) += 1;
        }
        counts
    }
    pub fn status_counts(&self) -> BTreeMap<String, usize> {
        let mut counts = BTreeMap::new();
        for m in &self.materials {
            *counts.entry(m.data_status.to_string()).or_insert(0) += 1;
        }
        counts
    }
}

#[derive(Debug, Deserialize)]
struct RawRow {
    material_id: String,
    name: String,
    category: String,
    youngs_modulus_gpa: Option<Gpa>,
    yield_strength_mpa: Option<Mpa>,
    uts_mpa: Option<Mpa>,
    ductility_pct: Option<Percent>,
    toughness_mode: Option<String>,
    toughness_val: Option<f64>,
    hardness_scale: Option<HardnessScale>,
    hardness_val: Option<f64>,
    data_status: DataStatus,
    notes: String,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

fn valid_material_id(id: &str) -> bool {
    id.starts_with("mat_")
        && id.len() > 4
        && id[4..]
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn check_non_negative(errors: &mut Vec<String>, id: &str, field: &str, value: Option<f64>) {
    if let Some(v) = value {
        if !v.is_finite() || v < 0.0 {
            errors.push(format!("{id}: {field} must be a non-negative number, got {v}"));
        }
    }
}

/// Parse and validate a materials catalog.
///
/// `expected_rows` is `Some(200)` for the seed catalog; pass `None` for
/// small test catalogs. On failure every problem found is returned, not
/// just the first.
pub fn parse_catalog(bytes: &[u8], expected_rows: Option<usize>) -> Result<Catalog, Vec<String>> {
    let sha256 = sha256_hex(bytes);
    let mut errors: Vec<String> = Vec::new();

    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(false)
        .from_reader(bytes);

    match reader.headers() {
        Ok(headers) => {
            let got: Vec<&str> = headers.iter().collect();
            if got != EXPECTED_HEADER {
                errors.push(format!(
                    "header mismatch:\n  got      {got:?}\n  expected {EXPECTED_HEADER:?}"
                ));
            }
        }
        Err(e) => errors.push(format!("cannot read header: {e}")),
    }

    // Raw records first, so row hashes use the values exactly as written.
    let mut raw_records: Vec<csv::StringRecord> = Vec::new();
    for (i, record) in reader.records().enumerate() {
        match record {
            Ok(r) => raw_records.push(r),
            Err(e) => errors.push(format!("row {}: {e}", i + 2)),
        }
    }

    if let Some(expected) = expected_rows {
        if raw_records.len() != expected {
            errors.push(format!("row count {} != {expected}", raw_records.len()));
        }
    }

    let mut materials: Vec<Material> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for (i, record) in raw_records.iter().enumerate() {
        let row: RawRow = match record.deserialize(None) {
            Ok(r) => r,
            Err(e) => {
                errors.push(format!("row {}: {e}", i + 2));
                continue;
            }
        };
        let id = row.material_id.clone();

        if !valid_material_id(&id) {
            errors.push(format!("bad material_id: {id:?}"));
        }
        if !seen.insert(id.clone()) {
            errors.push(format!("duplicate material_id: {id}"));
        }
        if row.name.trim().is_empty() || row.category.trim().is_empty() {
            errors.push(format!("{id}: empty name or category"));
        }

        check_non_negative(&mut errors, &id, "youngs_modulus_gpa", row.youngs_modulus_gpa.map(|v| v.get()));
        check_non_negative(&mut errors, &id, "yield_strength_mpa", row.yield_strength_mpa.map(|v| v.get()));
        check_non_negative(&mut errors, &id, "uts_mpa", row.uts_mpa.map(|v| v.get()));
        check_non_negative(&mut errors, &id, "ductility_pct", row.ductility_pct.map(|v| v.get()));
        check_non_negative(&mut errors, &id, "toughness_val", row.toughness_val);
        check_non_negative(&mut errors, &id, "hardness_val", row.hardness_val);

        let toughness = match (row.toughness_mode.as_deref(), row.toughness_val) {
            (None, None) => None,
            (Some("K_IC"), Some(v)) => Some(Toughness::Kic(MpaSqrtM(v))),
            (Some("modulus_of_toughness"), Some(v)) => {
                Some(Toughness::ModulusOfToughness(MjPerM3(v)))
            }
            (Some(mode), None) => {
                errors.push(format!("{id}: toughness_mode {mode} without toughness_val"));
                None
            }
            (None, Some(_)) => {
                errors.push(format!("{id}: toughness_val without toughness_mode"));
                None
            }
            (Some(mode), Some(_)) => {
                errors.push(format!("{id}: bad toughness_mode {mode:?}"));
                None
            }
        };

        let hardness = match (row.hardness_scale, row.hardness_val) {
            (None, None) => None,
            (Some(scale), Some(value)) => Some(Hardness { scale, value }),
            (Some(_), None) => {
                errors.push(format!("{id}: hardness_scale without hardness_val"));
                None
            }
            (None, Some(_)) => {
                errors.push(format!("{id}: hardness_val without hardness_scale"));
                None
            }
        };

        // Canonical row: sorted keys, empty fields as null, values as written.
        let canonical: BTreeMap<&str, Option<&str>> = EXPECTED_HEADER
            .iter()
            .zip(record.iter())
            .map(|(k, v)| (*k, if v.is_empty() || v == "null" { None } else { Some(v) }))
            .collect();
        let row_sha256 = sha256_hex(
            serde_json::to_string(&canonical)
                .expect("canonical row serializes")
                .as_bytes(),
        );

        materials.push(Material {
            material_id: row.material_id,
            name: row.name,
            category: row.category,
            youngs_modulus: row.youngs_modulus_gpa,
            yield_strength: row.yield_strength_mpa,
            uts: row.uts_mpa,
            ductility: row.ductility_pct,
            toughness,
            hardness,
            data_status: row.data_status,
            notes: row.notes,
            row_sha256,
        });
    }

    if errors.is_empty() {
        Ok(Catalog { materials, sha256 })
    } else {
        Err(errors)
    }
}

/// A World Model Object file (`.wmo.json`), referencing one catalog row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WmoObject {
    pub wmo_version: String,
    pub object_id: String,
    pub name: String,
    pub material_ref: MaterialRef,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geometry: Option<Geometry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaterialRef {
    pub material_id: String,
    pub catalog_file: String,
    pub catalog_sha256: String,
    pub row_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Geometry {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimensions_m: Option<Vec<f64>>,
}

pub fn sample_object(catalog: &Catalog, catalog_file: &str, material_id: &str) -> Option<WmoObject> {
    let material = catalog.get(material_id)?;
    Some(WmoObject {
        wmo_version: "0.1.0".to_string(),
        object_id: "obj_sample_steel_block".to_string(),
        name: "Sample steel block".to_string(),
        material_ref: MaterialRef {
            material_id: material.material_id.clone(),
            catalog_file: catalog_file.to_string(),
            catalog_sha256: catalog.sha256.clone(),
            row_sha256: material.row_sha256.clone(),
        },
        geometry: Some(Geometry {
            kind: "box".to_string(),
            dimensions_m: Some(vec![0.1, 0.05, 0.02]),
        }),
        notes: Some("Sample generated by wmo-cli.".to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER_LINE: &str = "material_id,name,category,youngs_modulus_gpa,yield_strength_mpa,uts_mpa,ductility_pct,toughness_mode,toughness_val,hardness_scale,hardness_val,data_status,notes";

    fn catalog(rows: &str) -> Result<Catalog, Vec<String>> {
        parse_catalog(format!("{HEADER_LINE}\n{rows}").as_bytes(), None)
    }

    #[test]
    fn empty_field_is_none_not_zero() {
        let c = catalog("mat_water,Water,fluid,,,,,,,,,null_missing,prior\n").unwrap();
        let m = &c.materials[0];
        assert_eq!(m.youngs_modulus, None);
        assert_eq!(m.toughness, None);
        assert_eq!(m.hardness, None);
    }

    #[test]
    fn toughness_value_without_mode_is_rejected() {
        let err = catalog("mat_x,X,steel,200,250,400,20,,50,,,range_estimate,n\n").unwrap_err();
        assert!(err.iter().any(|e| e.contains("without toughness_mode")), "{err:?}");
    }

    #[test]
    fn hardness_value_without_scale_is_rejected() {
        let err = catalog("mat_x,X,steel,200,250,400,20,,,,120,range_estimate,n\n").unwrap_err();
        assert!(err.iter().any(|e| e.contains("without hardness_scale")), "{err:?}");
    }

    #[test]
    fn negative_number_is_rejected() {
        let err = catalog("mat_x,X,steel,-200,250,400,20,,,,,range_estimate,n\n").unwrap_err();
        assert!(err.iter().any(|e| e.contains("non-negative")), "{err:?}");
    }

    #[test]
    fn duplicate_material_id_is_rejected() {
        let rows = "mat_x,X,steel,200,250,400,20,,,,,range_estimate,n\n\
                    mat_x,Y,steel,200,250,400,20,,,,,range_estimate,n\n";
        let err = catalog(rows).unwrap_err();
        assert!(err.iter().any(|e| e.contains("duplicate")), "{err:?}");
    }

    #[test]
    fn wrong_header_order_is_rejected() {
        let bad = "name,material_id,category,youngs_modulus_gpa,yield_strength_mpa,uts_mpa,ductility_pct,toughness_mode,toughness_val,hardness_scale,hardness_val,data_status,notes\n";
        let err = parse_catalog(bad.as_bytes(), None).unwrap_err();
        assert!(err.iter().any(|e| e.contains("header mismatch")), "{err:?}");
    }

    #[test]
    fn toughness_and_hardness_carry_their_mode_and_scale() {
        let c = catalog("mat_x,X,steel,200,250,400,20,K_IC,50,HB,120,range_estimate,n\n").unwrap();
        let m = &c.materials[0];
        assert_eq!(m.toughness, Some(Toughness::Kic(MpaSqrtM(50.0))));
        assert_eq!(m.hardness, Some(Hardness { scale: HardnessScale::Brinell, value: 120.0 }));
        assert_eq!(m.youngs_modulus, Some(Gpa(200.0)));
    }

    #[test]
    fn seed_catalog_has_200_rows_and_known_hash() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/materials_seed_catalog.csv");
        let bytes = std::fs::read(path).expect("seed catalog exists");
        let c = parse_catalog(&bytes, Some(200)).expect("seed catalog is valid");
        assert_eq!(c.materials.len(), 200);
        assert_eq!(
            c.sha256,
            "fa3b6a0e6eaf31b6d201d7501966d4af00d10064f605fb2ed34c01b37e91a8b7"
        );
        let sample = sample_object(&c, "materials_seed_catalog.csv", "mat_steel_a36").unwrap();
        assert_eq!(
            sample.material_ref.row_sha256,
            "93b2e8ff1ea891ebcb58f46d321b91de8e0b75cdf93bf2322359d822d3c952d8"
        );
    }
}
