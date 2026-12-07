use std::env;
use std::path::PathBuf;

fn main() {
    let bindings = bindgen::Builder::default()
        .header_contents(
            "bindings.h",
            "#include <hc.h>\n#include <hc/hashes.h>\n#include <hc_schema.h>\n#include <rocksdb.h>\n",
        )
        .allowlist_type("hc_.*")
        .allowlist_function("rocksdb_.*")
        .allowlist_function("hc_(tree_node|head|store_head|store_core|manifest)_(preencode|encode|decode|destroy)")
        .prepend_enum_name(false)
        .derive_default(true)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("the C headers must produce bindings");

    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    bindings
        .write_to_file(out.join("bindings.rs"))
        .expect("the bindings must be writable");
}
