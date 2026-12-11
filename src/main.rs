#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! SW Pack: packs SolidWorks assemblies and every file they use into zips
//! (flat, as Onshape imports them, or Pack and Go). Run without arguments for the window, or:
//!   sw-pack --root <search folder> --asm <assembly.SLDASM>       one assembly
//!   sw-pack --root <search folder> --folder <folder> [--top-only] every assembly in a folder
//! Repeat --root to search several folders.
//! --out <folder> puts the run folders there instead of <first search folder>/export.
//! --pack-and-go keeps folders and adds drawings instead of the flat zip.
//! Add --check to only report, without writing anything.

mod model;
mod pack;
mod resolve;
mod swfile;
#[cfg(feature = "gui")]
mod gui;
#[cfg(feature = "gui")]
mod i18n;
#[cfg(feature = "gui")]
mod pdfreport;
#[cfg(feature = "gui")]
mod update;

use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(f) = arg(&args, "--refs") {
        // Debugging aid: list the references stored in one file.
        let r = swfile::read_references(&std::fs::read(&f).unwrap_or_default());
        println!("component tree: {}", r.used_component_tree);
        for x in r.references {
            println!("{}", x.saved_path);
        }
        return;
    }
    if let (Some(f), Some(out)) = (arg(&args, "--pictures"), arg(&args, "--out")) {
        // Debugging aid: draw every component of one assembly from the 3D data
        // it stores, with its size and count, into <out>.
        let b = std::fs::read(&f).unwrap_or_default();
        let (Some(tree), Some(g)) = (model::Tree::from_file(&b), model::Graphics::from_file(&b)) else {
            eprintln!("no component tree or no stored graphics");
            std::process::exit(1);
        };
        let _ = std::fs::create_dir_all(&out);
        for r in swfile::read_references(&b).references {
            let name = r.saved_path.rsplit(['\\', '/']).next().unwrap_or("").to_string();
            let info = tree.info(&r.saved_path);
            let t0 = std::time::Instant::now();
            let mesh = g.mesh(&tree, &r.saved_path);
            let tris = mesh.as_ref().map(|m| m.tris.len()).unwrap_or(0);
            if let Some(m) = &mesh {
                let img = image::RgbaImage::from_raw(400, 300, model::render(m, 400, 300)).unwrap();
                let _ = img.save(PathBuf::from(&out).join(format!("{name}.png")));
            }
            println!("{name}\t{info:?}\t{tris} triangles\t{} ms", t0.elapsed().as_millis());
        }
        return;
    }
    let roots: Vec<PathBuf> = args.windows(2).filter(|w| w[0] == "--root").map(|w| abs(&w[1])).collect();
    if !roots.is_empty() {
        std::process::exit(cli(&args, roots));
    }
    #[cfg(feature = "gui")]
    gui::run();
    #[cfg(not(feature = "gui"))]
    {
        eprintln!("Usage: sw-pack --root <search folder> [--root <another>…] (--asm <assembly> | --folder <folder> [--top-only]) [--out <folder>] [--pack-and-go] [--check]");
        std::process::exit(1);
    }
}

/// Absolute form of a path typed on the command line, so it matches the search index.
fn abs(p: &str) -> PathBuf {
    std::path::absolute(p).unwrap_or_else(|_| PathBuf::from(p))
}

fn arg(args: &[String], key: &str) -> Option<String> {
    args.iter().position(|a| a == key).and_then(|i| args.get(i + 1)).cloned()
}

fn cli(args: &[String], roots: Vec<PathBuf>) -> i32 {
    let export_dir = pack::default_dest(&roots);
    let tops: Vec<PathBuf> = if let Some(a) = arg(args, "--asm") {
        vec![abs(&a)]
    } else if let Some(f) = arg(args, "--folder") {
        pack::assemblies_in(&abs(&f), &export_dir)
    } else {
        eprintln!("Give --asm <assembly> or --folder <folder>.");
        return 1;
    };
    let write = !args.iter().any(|a| a == "--check");
    let top_only = args.iter().any(|a| a == "--top-only");
    let mut ev = |e: pack::Event| match e {
        pack::Event::Log(l) => println!("{l}"),
        pack::Event::Assembly { n, total, name } => println!("[{n}/{total}] {name}"),
        pack::Event::File { n, total, name, .. } => println!("    ({n}/{total}) {name}"),
    };
    let out = arg(args, "--out").map(PathBuf::from);
    let format = if args.iter().any(|a| a == "--pack-and-go") { pack::Format::PackAndGo } else { pack::Format::Onshape };
    match pack::run(&roots, &tops, top_only, write, out.as_deref(), format, &mut ev) {
        Ok(res) => {
            let stamp = res.run_dir.as_ref().and_then(|d| d.file_name()).map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "check only, nothing written".into());
            println!("\n{}", pack::run_report(&roots, &stamp, &res, format));
            if let Some(p) = &res.report_path {
                println!("Report: {}", p.display());
            }
            if res.ok_count() == res.reports.len() { 0 } else { 2 }
        }
        Err(e) => {
            eprintln!("Error: {e}");
            1
        }
    }
}
