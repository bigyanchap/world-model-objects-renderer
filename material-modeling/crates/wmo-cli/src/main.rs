//! wmo-cli: validate the materials catalog and emit a sample object.wmo.json.
//!
//! Usage:
//!   cargo run -p wmo-cli -- [--catalog PATH] [--material-id ID]
//!                           [--out PATH] [--expected-rows N]

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn workspace_root() -> PathBuf {
    // crates/wmo-cli -> workspace root, so defaults work from anywhere.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from("."))
}

fn main() -> ExitCode {
    let root = workspace_root();
    let mut catalog_path = root.join("data/materials_seed_catalog.csv");
    let mut out_path = root.join("examples/object.wmo.json");
    let mut material_id = "mat_steel_a36".to_string();
    let mut expected_rows: Option<usize> = Some(200);

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| -> String {
            args.next().unwrap_or_else(|| {
                eprintln!("missing value for {name}");
                std::process::exit(2);
            })
        };
        match arg.as_str() {
            "--catalog" => catalog_path = PathBuf::from(value("--catalog")),
            "--out" => out_path = PathBuf::from(value("--out")),
            "--material-id" => material_id = value("--material-id"),
            "--expected-rows" => {
                expected_rows = value("--expected-rows").parse().ok();
            }
            "-h" | "--help" => {
                println!("Usage: wmo-cli [--catalog PATH] [--material-id ID] [--out PATH] [--expected-rows N]");
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("unknown argument: {other}");
                return ExitCode::from(2);
            }
        }
    }

    let bytes = match std::fs::read(&catalog_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("cannot read {}: {e}", catalog_path.display());
            return ExitCode::FAILURE;
        }
    };

    let catalog = match wmo_core::parse_catalog(&bytes, expected_rows) {
        Ok(c) => c,
        Err(errors) => {
            eprintln!("INVALID catalog:");
            for e in &errors {
                eprintln!(" - {e}");
            }
            return ExitCode::FAILURE;
        }
    };

    let catalog_file = catalog_path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "materials_seed_catalog.csv".to_string());

    let Some(sample) = wmo_core::sample_object(&catalog, &catalog_file, &material_id) else {
        eprintln!("material_id not in catalog: {material_id}");
        return ExitCode::FAILURE;
    };

    if let Some(parent) = out_path.parent() {
        if let Err(e) = std::fs::create_dir_all(parent) {
            eprintln!("cannot create {}: {e}", parent.display());
            return ExitCode::FAILURE;
        }
    }
    let json = serde_json::to_string_pretty(&sample).expect("sample serializes") + "\n";
    if let Err(e) = std::fs::write(&out_path, json) {
        eprintln!("cannot write {}: {e}", out_path.display());
        return ExitCode::FAILURE;
    }

    println!(
        "OK: {} rows, {} unique material_id",
        catalog.materials.len(),
        catalog.materials.len()
    );
    println!("categories: {:?}", catalog.category_counts());
    println!("data_status: {:?}", catalog.status_counts());
    println!("catalog sha256: {}", catalog.sha256);
    println!("wrote sample: {} (material_id={material_id})", out_path.display());
    ExitCode::SUCCESS
}
