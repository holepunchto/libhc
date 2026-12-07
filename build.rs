use std::env;
use std::path::PathBuf;

fn main() {
    let bindings = bindgen::Builder::default()
        .header_contents(
            "bindings.h",
            "#include <hc.h>\n#include <hc/hashes.h>\n#include <hc_schema.h>\n#include <rocksdb.h>\n#include <sodium.h>\n",
        )
        .allowlist_type("hc_.*")
        .allowlist_var("HC_KEY_.*")
        .allowlist_file(".*hc_schema\\.h")
        .allowlist_function("rocksdb_.*")
        .allowlist_function("sodium_init|randombytes_buf|crypto_generichash(_init|_update|_final)?|crypto_sign_(seed_)?keypair|crypto_sign_ed25519_sk_to_pk|crypto_sign_(verify_)?detached")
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
