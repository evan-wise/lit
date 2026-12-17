//! Stops the build with advice if Wiz's speech model has not been made.

use std::path::Path;

fn main() {
    for file in ["vosk.wasm", "model.bin", "worker.js"] {
        let path = Path::new("assets/ear").join(file);
        println!("cargo:rerun-if-changed={}", path.display());
        assert!(
            path.exists(),
            "{} is missing. Run `node scripts/ear/build.mjs` from the top folder first.",
            path.display()
        );
    }
}
