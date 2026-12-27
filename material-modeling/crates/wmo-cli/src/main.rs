//! wmo-cli: material modeling tools.
//!
//! Usage:
//!   cargo run -p wmo-cli                     validate CSV catalog, write sample object
//!   cargo run -p wmo-cli -- migrate          CSV catalog -> materials/*.json (source of truth)
//!   cargo run -p wmo-cli -- validate-materials
//!   cargo run -p wmo-cli -- export-csv       materials/*.json -> CSV export view
//!   cargo run -p wmo-cli -- validate-objects real-life-objects/objects/*.wmo

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use wmo_core::material_doc::{
    document_from_catalog_row, export_csv_row, validate_documents, MaterialDocument,
};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from("."))
}

struct Args {
    command: String,
    catalog: PathBuf,
    out: PathBuf,
    materials_dir: PathBuf,
    material_id: String,
    expected_rows: Option<usize>,
}

fn parse_args(root: &Path) -> Args {
    let mut args = Args {
        command: "validate-catalog".to_string(),
        catalog: root.join("data/materials_seed_catalog.csv"),
        out: root.join("examples/object.wmo.json"),
        materials_dir: root.join("materials"),
        material_id: "mat_steel_a36".to_string(),
        expected_rows: None,
    };
    let mut iter = std::env::args().skip(1).peekable();
    if let Some(first) = iter.peek() {
        if !first.starts_with('-') {
            args.command = iter.next().unwrap();
        }
    }
    while let Some(arg) = iter.next() {
        let mut next_value = |name: &str| -> String {
            iter.next().unwrap_or_else(|| {
                eprintln!("missing value for {name}");
                std::process::exit(2);
            })
        };
        match arg.as_str() {
            "--catalog" => args.catalog = PathBuf::from(next_value("--catalog")),
            "--out" => args.out = PathBuf::from(next_value("--out")),
            "--materials-dir" => args.materials_dir = PathBuf::from(next_value("--materials-dir")),
            "--material-id" => args.material_id = next_value("--material-id"),
            "--expected-rows" => args.expected_rows = next_value("--expected-rows").parse().ok(),
            "-h" | "--help" => {
                println!("Usage: wmo-cli [validate-catalog|migrate|validate-materials|export-csv|validate-objects] [--catalog PATH] [--materials-dir PATH] [--material-id ID] [--out PATH] [--expected-rows N]");
                std::process::exit(0);
            }
            other => {
                eprintln!("unknown argument: {other}");
                std::process::exit(2);
            }
        }
    }
    args
}

fn load_catalog(args: &Args) -> Result<wmo_core::Catalog, ExitCode> {
    let bytes = std::fs::read(&args.catalog).map_err(|e| {
        eprintln!("cannot read {}: {e}", args.catalog.display());
        ExitCode::FAILURE
    })?;
    wmo_core::parse_catalog(&bytes, args.expected_rows.or(Some(200))).map_err(|errors| {
        eprintln!("INVALID catalog:");
        for e in &errors {
            eprintln!(" - {e}");
        }
        ExitCode::FAILURE
    })
}

fn load_documents(dir: &Path) -> Result<Vec<MaterialDocument>, ExitCode> {
    let index_path = dir.join("index.json");
    let index_text = std::fs::read_to_string(&index_path).map_err(|e| {
        eprintln!("cannot read {}: {e}", index_path.display());
        ExitCode::FAILURE
    })?;
    let index: serde_json::Value = serde_json::from_str(&index_text).map_err(|e| {
        eprintln!("bad index.json: {e}");
        ExitCode::FAILURE
    })?;
    let ids: Vec<String> = index["materials"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    let mut docs = Vec::new();
    for id in &ids {
        let path = dir.join(format!("{id}.json"));
        let text = std::fs::read_to_string(&path).map_err(|e| {
            eprintln!("cannot read {}: {e}", path.display());
            ExitCode::FAILURE
        })?;
        let doc: MaterialDocument = serde_json::from_str(&text).map_err(|e| {
            eprintln!("bad {}: {e}", path.display());
            ExitCode::FAILURE
        })?;
        if &doc.material_id != id {
            eprintln!("{}: material_id {} != index id {id}", path.display(), doc.material_id);
            return Err(ExitCode::FAILURE);
        }
        docs.push(doc);
    }
    Ok(docs)
}

fn cmd_validate_catalog(args: &Args) -> ExitCode {
    let catalog = match load_catalog(args) {
        Ok(c) => c,
        Err(code) => return code,
    };
    let catalog_file = args
        .catalog
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "materials_seed_catalog.csv".to_string());
    let Some(sample) = wmo_core::sample_object(&catalog, &catalog_file, &args.material_id) else {
        eprintln!("material_id not in catalog: {}", args.material_id);
        return ExitCode::FAILURE;
    };
    if let Some(parent) = args.out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let json = serde_json::to_string_pretty(&sample).expect("sample serializes") + "\n";
    if let Err(e) = std::fs::write(&args.out, json) {
        eprintln!("cannot write {}: {e}", args.out.display());
        return ExitCode::FAILURE;
    }
    println!("OK: {} rows, {} unique material_id", catalog.materials.len(), catalog.materials.len());
    println!("categories: {:?}", catalog.category_counts());
    println!("data_status: {:?}", catalog.status_counts());
    println!("catalog sha256: {}", catalog.sha256);
    println!("wrote sample: {} (material_id={})", args.out.display(), args.material_id);
    ExitCode::SUCCESS
}

fn cmd_migrate(args: &Args) -> ExitCode {
    let catalog = match load_catalog(args) {
        Ok(c) => c,
        Err(code) => return code,
    };
    if let Err(e) = std::fs::create_dir_all(&args.materials_dir) {
        eprintln!("cannot create {}: {e}", args.materials_dir.display());
        return ExitCode::FAILURE;
    }
    let docs: Vec<MaterialDocument> =
        catalog.materials.iter().map(document_from_catalog_row).collect();
    let errors = validate_documents(&docs, args.expected_rows);
    if !errors.is_empty() {
        eprintln!("INVALID migrated documents:");
        for e in &errors {
            eprintln!(" - {e}");
        }
        return ExitCode::FAILURE;
    }
    for doc in &docs {
        let path = args.materials_dir.join(format!("{}.json", doc.material_id));
        let json = serde_json::to_string_pretty(doc).expect("document serializes") + "\n";
        if let Err(e) = std::fs::write(&path, json) {
            eprintln!("cannot write {}: {e}", path.display());
            return ExitCode::FAILURE;
        }
    }
    let index = serde_json::json!({
        "schema_version": wmo_core::material_doc::MATERIAL_SCHEMA_VERSION,
        "count": docs.len(),
        "materials": docs.iter().map(|d| d.material_id.clone()).collect::<Vec<_>>(),
    });
    let index_path = args.materials_dir.join("index.json");
    if let Err(e) =
        std::fs::write(&index_path, serde_json::to_string_pretty(&index).unwrap() + "\n")
    {
        eprintln!("cannot write {}: {e}", index_path.display());
        return ExitCode::FAILURE;
    }
    println!("OK: migrated {} materials to {}", docs.len(), args.materials_dir.display());
    ExitCode::SUCCESS
}

fn cmd_validate_materials(args: &Args) -> ExitCode {
    let docs = match load_documents(&args.materials_dir) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let errors = validate_documents(&docs, args.expected_rows);
    if !errors.is_empty() {
        eprintln!("INVALID material documents:");
        for e in &errors {
            eprintln!(" - {e}");
        }
        return ExitCode::FAILURE;
    }
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    let mut property_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut no_properties = 0usize;
    let mut missing_density = 0usize;
    for doc in &docs {
        *kinds.entry(doc.kind.to_string()).or_insert(0) += 1;
        if doc.properties.is_empty() {
            no_properties += 1;
        }
        if doc.property("density").is_none() {
            missing_density += 1;
        }
        for name in doc.properties.keys() {
            *property_counts.entry(name.clone()).or_insert(0) += 1;
        }
    }
    println!("OK: {} material documents, all valid", docs.len());
    println!("kinds: {kinds:?}");
    println!("property coverage: {property_counts:?}");
    println!("materials with no properties yet: {no_properties}");
    println!("materials missing density: {missing_density}");
    ExitCode::SUCCESS
}

fn cmd_export_csv(args: &Args, root: &Path) -> ExitCode {
    let docs = match load_documents(&args.materials_dir) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let out = if args.out.ends_with("object.wmo.json") {
        root.join("data/materials_export.csv")
    } else {
        args.out.clone()
    };
    let mut text = String::new();
    text.push_str(&wmo_core::EXPECTED_HEADER.join(","));
    text.push('\n');
    for doc in &docs {
        let cells: Vec<String> = export_csv_row(doc)
            .iter()
            .map(|c| {
                if c.contains(',') || c.contains('"') || c.contains('\n') {
                    format!("\"{}\"", c.replace('"', "\"\""))
                } else {
                    c.clone()
                }
            })
            .collect();
        text.push_str(&cells.join(","));
        text.push('\n');
    }
    if let Err(e) = std::fs::write(&out, text) {
        eprintln!("cannot write {}: {e}", out.display());
        return ExitCode::FAILURE;
    }
    println!("OK: exported {} rows to {}", docs.len(), out.display());
    ExitCode::SUCCESS
}

fn cmd_validate_objects(args: &Args, root: &Path) -> ExitCode {
    // Objects live in their own folder beside material-modeling/.
    let objects_dir = root.join("../real-life-objects/objects");
    let docs = match load_documents(&args.materials_dir) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let material_ids: std::collections::BTreeSet<&str> =
        docs.iter().map(|d| d.material_id.as_str()).collect();
    let mut errors: Vec<String> = Vec::new();
    let mut count = 0usize;
    let entries = match std::fs::read_dir(&objects_dir) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("cannot read {}: {e}", objects_dir.display());
            return ExitCode::FAILURE;
        }
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|x| x.to_str()) != Some("wmo") {
            continue;
        }
        count += 1;
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let value: serde_json::Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(e) => {
                errors.push(format!("{}: invalid JSON: {e}", path.display()));
                continue;
            }
        };
        if value["format"] != "wmo" {
            errors.push(format!("{}: format is not wmo", path.display()));
        }
        let mut fraction = 0.0f64;
        if let Some(parts) = value["parts"].as_array() {
            for part in parts {
                let mid = part["material_id"].as_str().unwrap_or("");
                if !material_ids.contains(mid) {
                    errors.push(format!("{}: unknown material {mid}", path.display()));
                }
                if part["role"] == "contents" {
                    errors.push(format!("{}: contents part, objects are elemental", path.display()));
                }
                fraction += part["mass_fraction"].as_f64().unwrap_or(0.0);
            }
        } else {
            errors.push(format!("{}: parts missing", path.display()));
        }
        if (fraction - 1.0).abs() > 1e-6 {
            errors.push(format!("{}: mass fractions sum to {fraction}", path.display()));
        }
        if value["mass_kg"].as_f64().map_or(true, |m| m <= 0.0) {
            errors.push(format!("{}: mass_kg not positive", path.display()));
        }
    }
    if !errors.is_empty() {
        eprintln!("INVALID objects:");
        for e in &errors {
            eprintln!(" - {e}");
        }
        return ExitCode::FAILURE;
    }
    println!("OK: {count} .wmo objects, all valid, all empty and elemental");
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let root = workspace_root();
    let args = parse_args(&root);
    match args.command.as_str() {
        "validate-catalog" => cmd_validate_catalog(&args),
        "migrate" => cmd_migrate(&args),
        "validate-materials" => cmd_validate_materials(&args),
        "export-csv" => cmd_export_csv(&args, &root),
        "validate-objects" => cmd_validate_objects(&args, &root),
        other => {
            eprintln!("unknown command: {other}");
            ExitCode::from(2)
        }
    }
}
