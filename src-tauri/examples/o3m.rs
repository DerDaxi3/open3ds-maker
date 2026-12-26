//! Bauen ohne Oberfläche: O3M_TOOLCHAIN=... cargo run --example o3m -- <projekt> [cia|3dsx|both]
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 2 {
        eprintln!("Aufruf: o3m <projekt.o3dsproj> [cia|3dsx|both]");
        std::process::exit(2);
    }
    let format = a.get(2).map_or("both", |s| s.as_str());
    let r = open3ds_maker_lib::pipeline::build_project(Path::new(&a[1]), Path::new(""), format);
    println!("{}", r.log());
    std::process::exit(if r.success { 0 } else { 1 });
}
