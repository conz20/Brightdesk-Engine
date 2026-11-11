use std::env;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let repository_root = manifest.join("../..");
    let hunspell_root = repository_root.join("vendor/hunspell");
    let source_root = hunspell_root.join("src");
    let hunspell_source = source_root.join("hunspell");

    let required_header = hunspell_source.join("hunspell.h");
    if !required_header.is_file() {
        panic!(
            "Pinned Hunspell source is missing. Initialise submodules recursively: \
             git submodule update --init --recursive. Expected {}",
            required_header.display()
        );
    }

    let sources = [
        "affentry.cxx",
        "affixmgr.cxx",
        "csutil.cxx",
        "filemgr.cxx",
        "hashmgr.cxx",
        "hunspell.cxx",
        "hunspelltrace.cxx",
        "hunzip.cxx",
        "phonet.cxx",
        "replist.cxx",
        "suggestmgr.cxx",
    ];

    let mut build = cc::Build::new();
    build
        .cpp(true)
        .std("c++14")
        .include(&source_root)
        .include(&hunspell_source)
        .define("HUNSPELL_STATIC", None);

    for source in sources {
        let file = hunspell_source.join(source);
        if !file.is_file() {
            panic!("Pinned Hunspell source file is missing: {}", file.display());
        }
        println!("cargo:rerun-if-changed={}", file.display());
        build.file(file);
    }

    println!("cargo:rerun-if-changed={}", required_header.display());
    println!(
        "cargo:rerun-if-changed={}",
        hunspell_root.join("license.hunspell").display()
    );
    build.compile("brightdesk_hunspell_1_7_6");
}
