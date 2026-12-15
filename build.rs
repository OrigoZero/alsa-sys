extern crate pkg_config;

#[cfg(feature = "use-bindgen")]
extern crate bindgen;

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    if env::var_os("CARGO_FEATURE_DLOPEN").is_some() {
        build_dlopen();
        return;
    }
    match pkg_config::Config::new().statik(false).probe("alsa") {
        Err(pkg_config::Error::Failure { command, output }) => panic!(
            "Pkg-config failed - usually this is because alsa development headers are not installed.\n\n\
            For Fedora users:\n# dnf install alsa-lib-devel\n\n\
            For Debian/Ubuntu users:\n# apt-get install libasound2-dev\n\n\
            pkg_config details:\n{}\n", pkg_config::Error::Failure { command, output }),
        Err(e) => panic!("{}", e),
        Ok(_alsa_library) => {
            #[cfg(feature = "use-bindgen")]
            generate_bindings(&_alsa_library);
        } 
    };
}

/// The `dlopen` build: links nothing, and turns each `extern "C"` block of
/// the bindings into a `dynamic_function!` that calls the function through
/// the address it looks up in libasound at run time.
fn build_dlopen() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    #[cfg(feature = "use-bindgen")]
    let bindings = {
        let alsa_library = pkg_config::Config::new()
            .statik(false)
            .cargo_metadata(false)
            .probe("alsa")
            .expect("use-bindgen reads the alsa headers pkg-config names");
        generate_bindings(&alsa_library);
        out_dir.join("generated.rs")
    };
    #[cfg(not(feature = "use-bindgen"))]
    let bindings = {
        println!("cargo:rerun-if-changed=src/generated.rs");
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"))
            .join("src/generated.rs")
    };
    let source = fs::read_to_string(&bindings).expect("the bindings are readable");
    fs::write(out_dir.join("functions.rs"), dynamic_functions(&source))
        .expect("OUT_DIR is writable");
}

/// The bindings with every `extern "C" { ... }` block written as
/// `dynamic_function! { ... }`.
fn dynamic_functions(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    for line in source.lines() {
        let trimmed = line.trim_end();
        if trimmed == "unsafe extern \"C\" {" || trimmed == "extern \"C\" {" {
            out.push_str("dynamic_function! {");
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

#[cfg(feature = "use-bindgen")]
fn generate_bindings(alsa_library: &pkg_config::Library) {
    use std::env;
    use std::path::PathBuf;

    let clang_include_args = alsa_library.include_paths.iter().map(|include_path| {
        format!(
            "-I{}",
            include_path.to_str().expect("include path was not UTF-8")
        )
    });

    let mut codegen_config = bindgen::CodegenConfig::empty();
    codegen_config.insert(bindgen::CodegenConfig::FUNCTIONS);
    codegen_config.insert(bindgen::CodegenConfig::TYPES);

    let builder = bindgen::Builder::default()
        .use_core()
        .size_t_is_usize(true)
        .allowlist_recursively(false)
        .prepend_enum_name(false)
        .layout_tests(false)
        .allowlist_function("snd_.*")
        .allowlist_type("_?snd_.*")
        .allowlist_type(".*va_list.*")
        .with_codegen_config(codegen_config)
        .clang_args(clang_include_args)
        .header("wrapper.h")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()));
    let bindings = builder.generate().expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());

    bindings
        .write_to_file(out_path.join("generated.rs"))
        .expect("Couldn't write bindings");
}
