use std::{
    fs,
    path::{Path, PathBuf},
};
fn collect(dir: &Path, paths: &mut Vec<PathBuf>) {
    let mut entries = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect::<Vec<_>>();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect(&path, paths)
        } else if path.extension().is_some_and(|e| e == "rs") {
            paths.push(path);
        }
    }
}
fn main() {
    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .parent()
        .unwrap()
        .to_owned();
    let src = root.join("src");
    let lib = src.join("lib.rs");
    let syntax = syn::parse_file(&fs::read_to_string(&lib).unwrap()).unwrap();
    let mut files = vec![lib];
    // Bundle declared native module trees, not unrelated files sitting in the checkout.
    // Runtime dependency traversal further excludes test-only descendants when installing.
    for item in syntax.items {
        if let syn::Item::Mod(module) = item {
            if module.attrs.iter().any(|attr| {
                attr.path().is_ident("cfg")
                    && attr
                        .parse_args::<syn::Path>()
                        .is_ok_and(|path| path.is_ident("test"))
            }) {
                continue;
            }
            assert!(
                module.content.is_none() && !module.attrs.iter().any(|a| a.path().is_ident("path")),
                "top-level native modules require ordinary source mappings"
            );
            let stem = src.join(module.ident.to_string());
            let file = stem.with_extension("rs");
            if file.exists() {
                files.push(file);
            } else {
                assert!(stem.join("mod.rs").exists(), "missing native module source");
            }
            if stem.is_dir() {
                collect(&stem, &mut files);
            }
        }
    }
    files.extend([
        root.join("Cargo.toml"),
        root.join("LICENSE"),
        root.join("upstream/manifest.json"),
    ]);
    // Component dependency discovery selects assets later; bundling must not discard
    // binary data based on its format (for example ICU search tables).
    println!("cargo:rerun-if-changed={}", root.join("assets").display());
    files.extend(
        fs::read_dir(root.join("assets"))
            .unwrap()
            .map(|p| p.unwrap().path())
            .filter(|p| p.is_file()),
    );
    files.sort();
    files.dedup();
    let mut code = String::from("pub static FILES:&[(&str,&[u8])]=&[\n");
    for path in files {
        println!("cargo:rerun-if-changed={}", path.display());
        let relative = path
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        code.push_str(&format!(
            "({relative:?},include_bytes!({:?})),\n",
            path.to_str().unwrap()
        ));
    }
    code.push_str("];\n");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("bundle.rs");
    fs::write(out, code).unwrap();
}
