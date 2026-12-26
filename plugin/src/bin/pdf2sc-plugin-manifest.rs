//! Prints plugin.json for package.sh. Provenance: original code.

fn main() {
    println!(
        "{:#}",
        pdf2sc_plugin::manifest::manifest(env!("CARGO_PKG_VERSION"))
    );
}
