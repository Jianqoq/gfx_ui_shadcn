//! A complete source plan is checked before mutating the application.
use crate::{
    project::{Configuration, Project},
    registry::{self, Registry},
    transaction::{self, WriteFile},
    transform,
};
use anyhow::{Context, Result, bail, ensure};
use quote::ToTokens;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};
#[derive(Default, Serialize, Deserialize)]
struct Lock {
    schema: u32,
    registry: String,
    components: BTreeSet<String>,
    files: BTreeMap<String, String>,
}
pub struct Plan {
    pub files: Vec<WriteFile>,
    pub components: BTreeSet<String>,
    pub modules: BTreeSet<String>,
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn relative(root: &Path, path: &Path) -> Result<String> {
    Ok(path
        .strip_prefix(root)?
        .to_str()
        .context("project source paths must be UTF-8")?
        .replace('\\', "/"))
}
fn binds_renderer(tree: &syn::UseTree, parent: Option<&syn::Ident>) -> bool {
    match tree {
        syn::UseTree::Path(path) => binds_renderer(&path.tree, Some(&path.ident)),
        syn::UseTree::Name(name) => {
            if name.ident == "self" {
                parent.is_some_and(|name| name == "gfx_ui")
            } else {
                name.ident == "gfx_ui"
            }
        }
        syn::UseTree::Rename(rename) => rename.rename == "gfx_ui",
        syn::UseTree::Group(group) => group.items.iter().any(|tree| binds_renderer(tree, parent)),
        syn::UseTree::Glob(_) => false,
    }
}
fn root_module(
    existing: Option<&[u8]>,
    registry: &Registry,
    modules: &BTreeSet<String>,
) -> Result<Vec<u8>> {
    let mut text = existing
        .map(std::str::from_utf8)
        .transpose()?
        .unwrap_or(
            "//! Native shadcn component source, owned by this project.\n#![allow(dead_code)]\n",
        )
        .to_owned();
    let file = syn::parse_file(&text).context("parse existing UI module declarations")?;
    let existing = file
        .items
        .iter()
        .filter_map(|i| {
            if let syn::Item::Mod(m) = i {
                Some((m.ident.to_string(), m))
            } else {
                None
            }
        })
        .collect::<BTreeMap<_, _>>();
    for name in modules {
        if let Some(module) = existing.get(name) {
            ensure!(
                module.content.is_none() && !module.attrs.iter().any(|a| a.path().is_ident("path")),
                "existing UI module {name} has inline content or a custom path"
            );
        } else {
            text.push_str(&format!(
                "\n{}mod {name};\n",
                if registry.modules[name].public {
                    "pub "
                } else {
                    ""
                }
            ));
        }
    }
    // A type import is not the renderer namespace. Reserve that binding rather than
    // silently omitting the reexport or adding a duplicate import to user-owned source.
    let mut has_renderer = false;
    ensure!(
        !existing.contains_key("gfx_ui"),
        "UI namespace reserves gfx_ui for its renderer reexport"
    );
    for item in &file.items {
        if let syn::Item::Use(item) = item {
            let direct = matches!(&item.tree, syn::UseTree::Name(name) if name.ident == "gfx_ui")
                && matches!(item.vis, syn::Visibility::Public(_));
            ensure!(
                direct || !binds_renderer(&item.tree, None),
                "UI namespace reserves gfx_ui; use `pub use gfx_ui;` for the renderer reexport"
            );
            has_renderer |= direct;
        }
    }
    if !has_renderer {
        text.push_str("\n#[allow(unused_imports)]\npub use gfx_ui;\n");
    }
    Ok(text.into_bytes())
}
impl Plan {
    pub fn build(
        project: &Project,
        requested: Option<Configuration>,
        components: &[String],
    ) -> Result<Self> {
        let registry = Registry::load()?;
        let old_config = transaction::read(&project.configuration_path())?;
        let mut config = match (requested, old_config.as_deref()) {
            (Some(config), Some(bytes)) => {
                let old = Configuration::decode(std::str::from_utf8(bytes)?)?;
                ensure!(
                    config.module == old.module,
                    "module is already {}; move source explicitly before changing it",
                    old.module
                );
                config
            }
            (Some(config), None) => config,
            (None, Some(bytes)) => Configuration::decode(std::str::from_utf8(bytes)?)?,
            (None, None) => Configuration::new("ui".into(), None)?,
        };
        config.validate()?;
        config.backend = project.backend(&config.backend)?;
        let old_lock = transaction::read(&project.lock_path())?;
        let mut lock: Lock = old_lock
            .as_deref()
            .map(serde_json::from_slice)
            .transpose()?
            .unwrap_or_default();
        ensure!(
            lock.schema == 0 || lock.schema == 1,
            "unsupported source lock schema {}",
            lock.schema
        );
        let mut selected = lock.components.clone();
        selected.extend(components.iter().cloned());
        let modules = registry.closure(&selected)?;
        let directory = project.module_dir(&config);
        transaction::confined(&project.root, &directory)?;
        let mut sources = BTreeMap::<PathBuf, Vec<u8>>::new();
        let mut assets = BTreeSet::new();
        let mut external = BTreeSet::new();
        let dependencies = registry
            .dependency_manifest
            .parse::<toml_edit::DocumentMut>()?;
        let available = dependencies["dependencies"]
            .as_table_like()
            .context("native dependency manifest")?
            .iter()
            .map(|(name, _)| (name.replace('-', "_"), name.to_owned()))
            .collect::<BTreeMap<_, _>>();
        for name in &modules {
            for file in &registry.modules[name].files {
                let target = file.path.strip_prefix("src")?;
                let (source, needed) =
                    transform::emit(&file.syntax, &file.path, target, &config.module)?;
                assets.extend(needed);
                for (symbol, package) in &available {
                    if mentions(file.syntax.to_token_stream(), symbol) {
                        external.insert(package.clone());
                    }
                }
                sources.insert(directory.join(target), source.into_bytes());
            }
        }
        for asset in assets {
            let original = Path::new(&asset);
            let target = directory.join(original);
            sources.insert(target, registry::bytes(&asset)?.to_vec());
        }
        for (path, bytes) in crate::bundle::FILES {
            // A source install leaves the repository. Notices for adapted code
            // (including Slider's Decimal) travel with it as well as asset licenses.
            if path.starts_with("LICENSE")
                || path.starts_with("licenses/")
                || (path.starts_with("assets/") && path.ends_with(".txt"))
            {
                sources.insert(directory.join(path), bytes.to_vec());
            }
        }
        let module_path = directory.join("mod.rs");
        let module_original = transaction::read(&module_path)?;
        sources.insert(
            module_path.clone(),
            root_module(module_original.as_deref(), &registry, &modules)?,
        );
        let mut records = BTreeMap::new();
        let mut writes = Vec::new();
        for (path, after) in sources {
            transaction::confined(&project.root, &path)?;
            let before = transaction::read(&path)?;
            let key = relative(&project.root, &path)?;
            if path != module_path && before.as_deref().is_some_and(|b| b != after.as_slice()) {
                match lock.files.get(&key) {
                    Some(expected) => ensure!(
                        before.as_ref().is_some_and(|b| digest(b) == *expected),
                        "locally modified component source: {key}; source files were not changed"
                    ),
                    None => bail!(
                        "existing untracked file would be overwritten: {key}; source files were not changed"
                    ),
                }
            }
            records.insert(key, digest(&after));
            if before.as_ref() != Some(&after) {
                writes.push(WriteFile {
                    path,
                    before,
                    after,
                });
            }
        }
        let manifest = project
            .manifest_with_dependencies(&registry.dependency_manifest, &external, &config.backend)?
            .into_bytes();
        push(&mut writes, project.manifest.clone(), manifest)?;
        push(
            &mut writes,
            project.entry.clone(),
            project.entry_with_module(&config.module)?.into_bytes(),
        )?;
        push(
            &mut writes,
            project.configuration_path(),
            config.encode().into_bytes(),
        )?;
        lock.schema = 1;
        lock.registry = registry.revision;
        lock.components = selected.clone();
        lock.files = records;
        let mut encoded = serde_json::to_vec_pretty(&lock)?;
        encoded.push(b'\n');
        push(&mut writes, project.lock_path(), encoded)?;
        for file in &writes {
            transaction::confined(&project.root, &file.path)?;
        }
        Ok(Self {
            files: writes,
            components: selected,
            modules,
        })
    }
    pub fn apply(&self, project: &Project) -> Result<()> {
        transaction::apply(&project.root, &self.files)
    }
}
fn push(files: &mut Vec<WriteFile>, path: PathBuf, after: Vec<u8>) -> Result<()> {
    let before = transaction::read(&path)?;
    if before.as_ref() != Some(&after) {
        files.push(WriteFile {
            path,
            before,
            after,
        });
    }
    Ok(())
}
fn mentions(tokens: proc_macro2::TokenStream, name: &str) -> bool {
    tokens.into_iter().any(|t| match t {
        proc_macro2::TokenTree::Ident(id) => id == name,
        proc_macro2::TokenTree::Group(g) => mentions(g.stream(), name),
        _ => false,
    })
}
pub fn run(
    project: &Project,
    config: Option<Configuration>,
    components: &[String],
    dry_run: bool,
) -> Result<()> {
    let plan = Plan::build(project, config, components)?;
    for file in &plan.files {
        println!(
            "{} {}",
            if dry_run { "would write" } else { "write" },
            relative(&project.root, &file.path)?
        );
    }
    if !dry_run {
        plan.apply(project)?;
    }
    println!(
        "{} components, {} native modules; {}",
        plan.components.len(),
        plan.modules.len(),
        if dry_run {
            "no files changed"
        } else {
            "source ready in the project"
        }
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    fn project(root: &Path) -> Project {
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname=\"demo\"\nversion=\"0.1.0\"\nedition=\"2024\"\n[workspace]\n",
        )
        .unwrap();
        fs::write(root.join("src/main.rs"), "fn main() {}\n").unwrap();
        Project {
            root: root.to_owned(),
            manifest: root.join("Cargo.toml"),
            entry: root.join("src/main.rs"),
            workspace: root.to_owned(),
        }
    }
    #[test]
    fn importing_a_renderer_type_does_not_replace_the_renderer_reexport() {
        let registry = Registry::load().unwrap();
        let source =
            root_module(Some(b"use gfx_ui::Color;\n"), &registry, &BTreeSet::new()).unwrap();
        assert!(
            String::from_utf8(source)
                .unwrap()
                .contains("pub use gfx_ui;")
        );
        for source in [
            "use gfx_ui;",
            "use gfx_ui::{self, Color};",
            "use other::Renderer as gfx_ui;",
            "mod gfx_ui;",
        ] {
            assert!(root_module(Some(source.as_bytes()), &registry, &BTreeSet::new()).is_err());
        }
        let existing = b"pub use gfx_ui;\n";
        assert_eq!(
            root_module(Some(existing), &registry, &BTreeSet::new()).unwrap(),
            existing
        );
    }
    #[test]
    fn actual_sources_are_installed_idempotently_without_a_component_crate_dependency() {
        let temp = tempfile::tempdir().unwrap();
        let p = project(&temp.path().canonicalize().unwrap());
        let requested = ["button", "card", "dialog"].map(str::to_owned);
        let plan = Plan::build(&p, None, &requested).unwrap();
        assert!(!p.root.join("src/ui").exists());
        plan.apply(&p).unwrap();
        let second = Plan::build(&p, None, &requested).unwrap();
        assert!(
            second.files.is_empty(),
            "{:?}",
            second.files.iter().map(|f| &f.path).collect::<Vec<_>>()
        );
        assert!(p.root.join("src/ui/button.rs").exists());
        assert!(p.root.join("src/ui/assets/Inter.ttf").exists());
        assert!(p.root.join("src/ui/assets/Shadcn-Optical.ttc").exists());
        let manifest = p.manifest_text().unwrap();
        assert!(!manifest.contains("gfx_ui_shadcn"));
        assert!(manifest.contains("gfx_ui"));
    }
    #[test]
    fn slider_install_preserves_project_and_third_party_licenses() {
        let temp = tempfile::tempdir().unwrap();
        let project = project(&temp.path().canonicalize().unwrap());
        Plan::build(&project, None, &["slider".to_owned()])
            .unwrap()
            .apply(&project)
            .unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        for notice in [
            "licenses/chromium-decimal.txt",
            "licenses/rust-dependencies.txt",
            "LICENSE",
            "LICENSE-MIT",
            "LICENSE-APACHE",
            "assets/MIT-Base-UI.txt",
        ] {
            let installed = project.root.join("src/ui").join(notice);
            assert_eq!(
                fs::read(installed).unwrap_or_else(|err| panic!("{notice}: {err}")),
                fs::read(root.join(notice)).unwrap(),
                "{notice}",
            );
        }
    }

    #[test]
    fn edited_source_and_unknown_components_fail_without_overwriting_anything() {
        let temp = tempfile::tempdir().unwrap();
        let p = project(&temp.path().canonicalize().unwrap());
        let a = ["button".to_owned()];
        Plan::build(&p, None, &a).unwrap().apply(&p).unwrap();
        let path = p.root.join("src/ui/button.rs");
        fs::write(&path, b"// user source\n").unwrap();
        let before = p.manifest_text().unwrap();
        assert!(Plan::build(&p, None, &["dialog".to_owned()]).is_err());
        assert_eq!(fs::read(path).unwrap(), b"// user source\n");
        assert_eq!(p.manifest_text().unwrap(), before);
        assert!(Plan::build(&p, None, &["missing".to_owned()]).is_err());
    }
    #[test]
    fn adding_preserves_user_module_declarations_and_comments() {
        let temp = tempfile::tempdir().unwrap();
        let p = project(&temp.path().canonicalize().unwrap());
        Plan::build(&p, None, &["card".to_owned()])
            .unwrap()
            .apply(&p)
            .unwrap();
        let path = p.root.join("src/ui/mod.rs");
        let mut original = fs::read_to_string(&path).unwrap();
        original.push_str("\n// keep my custom view\npub mod custom_view;\n");
        fs::write(&path, original).unwrap();
        Plan::build(&p, None, &["dialog".to_owned()])
            .unwrap()
            .apply(&p)
            .unwrap();
        assert!(
            fs::read_to_string(path)
                .unwrap()
                .contains("// keep my custom view\npub mod custom_view;")
        );
    }
}
