//! Dependency closure comes from actual production Rust modules, not a hand-maintained list.
use crate::{bundle, transform};
use anyhow::{Context, Result, bail, ensure};
use quote::ToTokens;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};
#[derive(Clone, Deserialize)]
pub struct Component {
    pub name: String,
    pub status: String,
    pub native_module: Option<String>,
}
#[derive(Deserialize)]
struct Manifest {
    components: Vec<Component>,
}
pub struct Source {
    pub path: PathBuf,
    pub syntax: syn::File,
}
pub struct Module {
    pub public: bool,
    pub files: Vec<Source>,
    pub dependencies: BTreeSet<String>,
}
pub struct Registry {
    components: Vec<Component>,
    pub modules: BTreeMap<String, Module>,
    pub revision: String,
    pub dependency_manifest: String,
}
pub fn bytes(path: &str) -> Result<&'static [u8]> {
    bundle::FILES
        .iter()
        .find(|(name, _)| *name == path)
        .map(|(_, content)| *content)
        .with_context(|| format!("missing bundled source {path}"))
}
pub fn text(path: &str) -> Result<&'static str> {
    std::str::from_utf8(bytes(path)?).with_context(|| format!("source is not UTF-8: {path}"))
}
fn slash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
fn file_path(module: &syn::ItemMod, directory: &Path, source: &Path) -> Result<PathBuf> {
    if let Some(attr) = module.attrs.iter().find(|a| a.path().is_ident("path")) {
        let syn::Meta::NameValue(value) = &attr.meta else {
            bail!("module path must be a literal")
        };
        let syn::Expr::Lit(value) = &value.value else {
            bail!("module path must be a literal")
        };
        let syn::Lit::Str(value) = &value.lit else {
            bail!("module path must be text")
        };
        return transform::normalize(&source.parent().unwrap().join(value.value()));
    }
    let stem = directory.join(module.ident.to_string());
    let file = stem.with_extension("rs");
    if bytes(&slash(&file)).is_ok() {
        Ok(file)
    } else {
        Ok(stem.join("mod.rs"))
    }
}
fn children(
    items: &[syn::Item],
    directory: &Path,
    source: &Path,
    files: &mut BTreeMap<PathBuf, syn::File>,
) -> Result<()> {
    for item in items {
        if let syn::Item::Mod(module) = item {
            if let Some((_, items)) = &module.content {
                children(
                    items,
                    &directory.join(module.ident.to_string()),
                    source,
                    files,
                )?;
            } else {
                load_file(&file_path(module, directory, source)?, files)?;
            }
        }
    }
    Ok(())
}
fn load_file(path: &Path, files: &mut BTreeMap<PathBuf, syn::File>) -> Result<()> {
    if files.contains_key(path) {
        return Ok(());
    }
    ensure!(
        path.starts_with("src"),
        "native modules must stay in src: {}",
        path.display()
    );
    let file = transform::parse(text(&slash(path))?)
        .with_context(|| format!("parse {}", path.display()))?;
    files.insert(path.to_owned(), file.clone());
    let directory = if path.file_name().is_some_and(|n| n == "mod.rs") {
        path.parent().unwrap().to_owned()
    } else {
        path.with_extension("")
    };
    children(&file.items, &directory, path, files)
}
impl Registry {
    pub fn load() -> Result<Self> {
        let manifest: Manifest = serde_json::from_slice(bytes("upstream/manifest.json")?)?;
        let lib = transform::parse(text("src/lib.rs")?)?;
        let roots = lib
            .items
            .iter()
            .filter_map(|item| {
                if let syn::Item::Mod(m) = item {
                    Some(m.ident.to_string())
                } else {
                    None
                }
            })
            .collect::<BTreeSet<_>>();
        let mut modules = BTreeMap::new();
        for item in &lib.items {
            if let syn::Item::Mod(module) = item {
                let name = module.ident.to_string();
                ensure!(
                    module.content.is_none(),
                    "top-level native inline modules need an explicit source mapping"
                );
                let path = file_path(module, Path::new("src"), Path::new("src/lib.rs"))?;
                let mut files = BTreeMap::new();
                load_file(&path, &mut files)?;
                let mut dependencies = BTreeSet::new();
                for (path, file) in &files {
                    dependencies.extend(transform::dependencies(file.to_token_stream(), &roots));
                    let depth = path.strip_prefix("src")?.components().count()
                        - usize::from(path.file_name().is_some_and(|n| n == "mod.rs"));
                    dependencies.extend(transform::super_dependencies(
                        file.to_token_stream(),
                        &roots,
                        depth,
                    ));
                }
                dependencies.remove(&name);
                modules.insert(
                    name.clone(),
                    Module {
                        public: matches!(module.vis, syn::Visibility::Public(_)),
                        files: files
                            .into_iter()
                            .map(|(path, syntax)| Source { path, syntax })
                            .collect(),
                        dependencies,
                    },
                );
            }
        }
        let mut digest = Sha256::new();
        for (name, contents) in bundle::FILES {
            digest.update(name.as_bytes());
            digest.update([0]);
            digest.update(contents);
            digest.update([0]);
        }
        let revision = format!("{:x}", digest.finalize());
        Ok(Self {
            components: manifest.components,
            modules,
            revision,
            dependency_manifest: text("Cargo.toml")?.to_owned(),
        })
    }
    pub fn components(&self) -> &[Component] {
        &self.components
    }
    pub fn closure(&self, components: &BTreeSet<String>) -> Result<BTreeSet<String>> {
        let mut todo = vec!["theme".to_owned(), "style".to_owned()];
        for name in components {
            let component = self
                .components
                .iter()
                .find(|c| c.name == *name)
                .with_context(|| {
                    format!("unknown component {name}; use cargo gfx-ui-shadcn list")
                })?;
            let source = component.native_module.as_ref().with_context(|| {
                format!(
                    "{name} is not ready for native source installation ({})",
                    component.status
                )
            })?;
            todo.push(
                Path::new(source)
                    .file_stem()
                    .context("component module name")?
                    .to_string_lossy()
                    .into_owned(),
            );
        }
        let mut out = BTreeSet::new();
        while let Some(name) = todo.pop() {
            if !out.insert(name.clone()) {
                continue;
            }
            let module = self
                .modules
                .get(&name)
                .with_context(|| format!("native module {name} is not registered"))?;
            todo.extend(module.dependencies.iter().cloned());
        }
        Ok(out)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_button_card_dialog_closure_contains_helpers_and_never_test_fixture_files() {
        let r = Registry::load().unwrap();
        let selected = ["button", "card", "dialog"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        let closure = r.closure(&selected).unwrap();
        for name in ["button", "card", "dialog", "bindings", "theme"] {
            assert!(closure.contains(name), "{name}");
        }
        for name in closure {
            for f in &r.modules[&name].files {
                assert!(!f.path.ends_with("tests.rs"));
            }
        }
    }
    #[test]
    fn card_installation_includes_text_children_and_layout_direction() {
        let registry = Registry::load().unwrap();
        let closure = registry.closure(&["card".to_owned()].into()).unwrap();
        assert!(closure.contains("prose"));
        assert!(closure.contains("layout_direction"));
        let prose = &registry.modules["prose"];
        for path in ["src/prose/inline.rs", "src/prose/text_node.rs"] {
            assert!(
                prose.files.iter().any(|file| file.path == Path::new(path)),
                "{path}"
            );
        }
    }
    #[test]
    fn binary_component_assets_are_bundled_independently_of_their_extension() {
        assert!(
            !bytes("assets/combobox-collation.postcard")
                .unwrap()
                .is_empty()
        );
    }
    #[test]
    fn bundle_contains_bytes_from_the_current_checkout() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        for (name, embedded) in bundle::FILES {
            assert!(
                std::fs::read(root.join(name)).unwrap() == *embedded,
                "bundled {name} differs from this checkout"
            );
        }
    }

    #[test]
    fn bundle_has_no_unregistered_top_level_native_modules() {
        let registry = Registry::load().unwrap();
        for (path, _) in bundle::FILES {
            if let Some(path) = path.strip_prefix("src/") {
                let module = path.split('/').next().unwrap().trim_end_matches(".rs");
                assert!(
                    module == "lib" || registry.modules.contains_key(module),
                    "unregistered bundled source: {path}"
                );
            }
        }
    }
    #[test]
    fn unsupported_and_unknown_components_fail_before_any_project_mutation() {
        let r = Registry::load().unwrap();
        assert!(r.closure(&["not-a-component".to_owned()].into()).is_err());
        for component in r.components().iter().filter(|c| c.native_module.is_none()) {
            assert!(r.closure(&[component.name.clone()].into()).is_err());
        }
    }
    #[test]
    fn connected_divider_uses_the_shared_skin_without_expanding_standalone_installation() {
        let registry = Registry::load().unwrap();
        let standalone = registry.closure(&["separator".to_owned()].into()).unwrap();
        let connected = registry
            .closure(&["button-group".to_owned()].into())
            .unwrap();
        assert!(standalone.contains("separator") && !standalone.contains("button_group"));
        assert!(connected.contains("separator") && connected.contains("button_group"));
        assert!(
            registry.modules["separator"]
                .files
                .iter()
                .any(|file| { file.path.ends_with("separator/skin.rs") })
        );
    }

    #[test]
    fn standalone_label_does_not_install_the_field_component() {
        let registry = Registry::load().unwrap();
        let label = registry.closure(&["label".to_owned()].into()).unwrap();
        let field = registry.closure(&["field".to_owned()].into()).unwrap();
        assert!(label.contains("label") && !label.contains("field"));
        assert!(field.contains("label"));
    }

    #[test]
    fn select_scroll_geometry_does_not_install_the_scroll_area_component() {
        let registry = Registry::load().unwrap();
        let select = registry.closure(&["select".to_owned()].into()).unwrap();
        assert!(select.contains("scroll_geometry"));
        assert!(!select.contains("scroll_area"));
        let combobox = registry.closure(&["combobox".to_owned()].into()).unwrap();
        assert!(combobox.contains("scroll_geometry"));
        assert!(combobox.contains("scroll_area"));
    }

    #[test]
    fn text_form_installation_keeps_shared_support_without_copying_the_other_wrapper() {
        let registry = Registry::load().unwrap();
        for (component, unrelated) in [("input", "textarea"), ("textarea", "input")] {
            let closure = registry.closure(&[component.to_owned()].into()).unwrap();
            for support in [component, "text_field", "form"] {
                assert!(closure.contains(support), "{component} lost {support}");
            }
            for unrelated in [unrelated, "input_group", "select", "radio_group"] {
                assert!(
                    !closure.contains(unrelated),
                    "{component} unnecessarily installs {unrelated}"
                );
            }
        }
    }
}
