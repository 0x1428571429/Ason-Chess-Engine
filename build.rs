#[cfg(feature = "reference")]
use std::path::{Path, PathBuf};

// The engine's command line entry point, random generator and checker are not
// needed to pair a round.
#[cfg(feature = "reference")]
const SKIP: [&str; 3] = ["main.cpp", "generator.cpp", "checker.cpp"];

#[cfg(feature = "reference")]
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("engine sources; run `git submodule update --init`") {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "cpp")
            && !SKIP.iter().any(|s| path.ends_with(s))
        {
            out.push(path);
        }
    }
}

fn main() {
    #[cfg(feature = "reference")]
    reference();
}

#[cfg(feature = "reference")]
fn reference() {
    let engine = Path::new("vendor/bbpPairings/src");
    let mut files = vec![PathBuf::from("cpp/bridge.cpp")];
    sources(engine, &mut files);
    cc::Build::new()
        .cpp(true)
        .std("c++20")
        .include(engine)
        .define("NDEBUG", None)
        .define("OMIT_GENERATOR", None)
        .define("OMIT_CHECKER", None)
        .warnings(false)
        .files(&files)
        .compile("bbp");
    println!("cargo:rerun-if-changed=cpp/bridge.cpp");
    println!("cargo:rerun-if-changed={}", engine.display());
}
