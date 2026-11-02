//! Cargo package discovery and preserving manifest edits; source installation owns one module.
use anyhow::{Context, Result, bail, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use toml_edit::{DocumentMut, Item};
#[derive(Clone, Debug, PartialEq)]
pub struct Configuration {
    pub schema: u32,
    pub module: String,
    pub backend: String,
}
impl Configuration {
    pub fn new(module: String, backend: Option<String>) -> Result<Self> {
        let result = Self {
            schema: 1,
            module,
            backend: backend.unwrap_or_else(|| "auto".to_owned()),
        };
        result.validate()?;
        Ok(result)
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.schema == 1,
            "unsupported source configuration schema {}",
            self.schema
        );
        let id = syn::parse_str::<syn::Ident>(&self.module)
            .context("module must be one Rust identifier")?;
        ensure!(
            id == self.module && !self.module.starts_with("r#"),
            "module must be an ordinary Rust identifier"
        );
        ensure!(
            ["auto", "dx12", "vulkan", "metal"].contains(&self.backend.as_str()),
            "backend must be auto, dx12, vulkan or metal"
        );
        Ok(())
    }
    pub fn encode(&self) -> String {
        format!(
            "schema = 1\nmodule = {:?}\nbackend = {:?}\n",
            self.module, self.backend
        )
    }
    pub fn decode(text: &str) -> Result<Self> {
        let document = text.parse::<DocumentMut>()?;
        let result = Self {
            schema: document["schema"]
                .as_integer()
                .context("configuration schema is missing")?
                .try_into()?,
            module: document["module"]
                .as_str()
                .context("configuration module is missing")?
                .to_owned(),
            backend: document["backend"]
                .as_str()
                .context("configuration backend is missing")?
                .to_owned(),
        };
        result.validate()?;
        Ok(result)
    }
}
#[derive(Clone, Debug)]
pub struct Project {
    pub root: PathBuf,
    pub manifest: PathBuf,
    pub entry: PathBuf,
    pub workspace: PathBuf,
}
impl Project {
    pub fn discover(manifest: Option<&Path>, package: Option<&str>) -> Result<Self> {
        let mut command = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
        command.args(["metadata", "--format-version", "1", "--no-deps"]);
        if let Some(path) = manifest {
            command.arg("--manifest-path").arg(path);
        }
        let result = command.output().context("run cargo metadata")?;
        ensure!(
            result.status.success(),
            "Cargo could not read this project: {}",
            String::from_utf8_lossy(&result.stderr).trim()
        );
        let metadata: serde_json::Value = serde_json::from_slice(&result.stdout)?;
        let packages = metadata["packages"]
            .as_array()
            .context("cargo metadata has no packages")?;
        let members = metadata["workspace_members"]
            .as_array()
            .context("cargo metadata has no workspace members")?;
        let current = std::env::current_dir()?.canonicalize()?;
        let explicit = manifest.map(fs::canonicalize).transpose()?;
        let candidates = packages
            .iter()
            .filter(|p| members.contains(&p["id"]))
            .collect::<Vec<_>>();
        let selected = if let Some(name) = package {
            candidates
                .iter()
                .find(|p| p["name"].as_str() == Some(name))
                .copied()
                .with_context(|| format!("workspace package {name} was not found"))?
        } else if let Some(found) = candidates
            .iter()
            .find(|p| {
                explicit.as_ref().is_some_and(|path| {
                    p["manifest_path"]
                        .as_str()
                        .is_some_and(|m| Path::new(m).canonicalize().is_ok_and(|m| m == *path))
                })
            })
            .copied()
        {
            found
        } else {
            let mut inside = candidates
                .iter()
                .filter(|p| {
                    p["manifest_path"].as_str().is_some_and(|m| {
                        Path::new(m)
                            .parent()
                            .unwrap()
                            .canonicalize()
                            .is_ok_and(|p| current.starts_with(p))
                    })
                })
                .copied()
                .collect::<Vec<_>>();
            inside.sort_by_key(|p| p["manifest_path"].as_str().unwrap().len());
            if let Some(p) = inside.last() {
                *p
            } else if candidates.len() == 1 {
                candidates[0]
            } else {
                bail!("choose a workspace package with --package")
            }
        };
        ensure!(
            selected["edition"].as_str() == Some("2024"),
            "native component source requires Rust edition 2024"
        );
        let manifest = PathBuf::from(
            selected["manifest_path"]
                .as_str()
                .context("package manifest")?,
        )
        .canonicalize()?;
        let targets = selected["targets"].as_array().context("package targets")?;
        let entry = targets
            .iter()
            .find(|t| {
                t["kind"].as_array().is_some_and(|k| {
                    k.iter().any(|v| {
                        matches!(
                            v.as_str(),
                            Some("lib" | "rlib" | "dylib" | "cdylib" | "staticlib")
                        )
                    })
                })
            })
            .or_else(|| {
                targets.iter().find(|t| {
                    t["kind"]
                        .as_array()
                        .is_some_and(|k| k.iter().any(|v| v == "bin"))
                        && t["name"] == selected["name"]
                })
            })
            .or_else(|| {
                let bins = targets
                    .iter()
                    .filter(|t| {
                        t["kind"]
                            .as_array()
                            .is_some_and(|k| k.iter().any(|v| v == "bin"))
                    })
                    .collect::<Vec<_>>();
                (bins.len() == 1).then(|| bins[0])
            })
            .context("package needs a library or unambiguous binary target")?;
        // Cargo uses ordinary Windows paths; canonical roots use the extended-length prefix.
        // Normalize both before containment tests rather than treating one project as outside itself.
        let entry = PathBuf::from(entry["src_path"].as_str().context("target source file")?)
            .canonicalize()?;
        let root = manifest.parent().unwrap().to_owned();
        ensure!(
            entry.starts_with(&root),
            "target source must stay inside the selected package"
        );
        Ok(Self {
            root,
            manifest,
            entry,
            workspace: PathBuf::from(
                metadata["workspace_root"]
                    .as_str()
                    .context("workspace root")?,
            ),
        })
    }
    pub fn module_dir(&self, config: &Configuration) -> PathBuf {
        self.entry.parent().unwrap().join(&config.module)
    }
    pub fn configuration_path(&self) -> PathBuf {
        self.root.join("gfx-ui-shadcn.toml")
    }
    pub fn lock_path(&self) -> PathBuf {
        self.root.join("gfx-ui-shadcn.lock.json")
    }
    pub fn manifest_text(&self) -> Result<String> {
        fs::read_to_string(&self.manifest).context("read package Cargo.toml")
    }
    pub fn backend(&self, configured: &str) -> Result<String> {
        if configured != "auto" {
            return Ok(configured.to_owned());
        }
        let manifest = self.manifest_text()?.parse::<DocumentMut>()?;
        let renderer = manifest.get("dependencies").and_then(|d| d.get("gfx_ui"));
        if let Some(backend) = renderer.and_then(renderer_backend) {
            return Ok(backend);
        }
        // Backend features on workspace dependencies are inherited by the member too.
        if renderer
            .and_then(|r| r.get("workspace"))
            .and_then(Item::as_bool)
            == Some(true)
        {
            let workspace =
                fs::read_to_string(self.workspace.join("Cargo.toml"))?.parse::<DocumentMut>()?;
            if let Some(backend) = workspace
                .get("workspace")
                .and_then(|w| w.get("dependencies"))
                .and_then(|d| d.get("gfx_ui"))
                .and_then(renderer_backend)
            {
                return Ok(backend);
            }
        }
        Ok(if cfg!(target_os = "windows") {
            "dx12"
        } else if cfg!(target_os = "macos") {
            "metal"
        } else {
            "vulkan"
        }
        .to_owned())
    }
    pub fn entry_with_module(&self, module: &str) -> Result<String> {
        let original = fs::read_to_string(&self.entry)?;
        let source = syn::parse_file(&original)?;
        if let Some(item) = source.items.iter().find_map(|i| {
            if let syn::Item::Mod(m) = i {
                (m.ident == module).then_some(m)
            } else {
                None
            }
        }) {
            ensure!(
                item.content.is_none() && !item.attrs.iter().any(|a| a.path().is_ident("path")),
                "existing module {module} uses inline content or a custom path"
            );
            return Ok(original);
        }
        Ok(format!("{}\npub mod {module};\n", original.trim_end()))
    }
}
fn renderer_backend(renderer: &Item) -> Option<String> {
    renderer
        .get("features")
        .and_then(Item::as_array)?
        .iter()
        .filter_map(|v| v.as_str())
        .find(|f| ["dx12", "vulkan", "metal"].contains(f))
        .map(str::to_owned)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cargo_metadata_paths_are_compared_in_the_same_canonical_form() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        std::fs::create_dir(root.join("src")).unwrap();
        std::fs::write(root.join("Cargo.toml"),"[package]\nname=\"discover_smoke\"\nversion=\"0.1.0\"\nedition=\"2024\"\n[workspace]\n").unwrap();
        std::fs::write(root.join("src/main.rs"), "fn main() {}\n").unwrap();
        let project = Project::discover(Some(&root.join("Cargo.toml")), None).unwrap();
        assert_eq!(project.root, root.canonicalize().unwrap());
        assert!(project.entry.starts_with(&project.root));
    }
    #[test]
    fn auto_backend_keeps_an_inherited_workspace_backend() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::write(root.join("Cargo.toml"), "[workspace.dependencies]\ngfx_ui = {features=[\"vulkan\"]}\n[dependencies]\ngfx_ui = {workspace=true}\n").unwrap();
        let project = Project {
            root: root.into(),
            manifest: root.join("Cargo.toml"),
            entry: root.join("src/lib.rs"),
            workspace: root.into(),
        };
        assert_eq!(project.backend("auto").unwrap(), "vulkan");
    }
    #[test]
    fn cdylib_packages_have_a_valid_source_installation_entry() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::create_dir(root.join("src")).unwrap();
        fs::write(root.join("Cargo.toml"), "[package]\nname=\"native_library\"\nversion=\"0.1.0\"\nedition=\"2024\"\n[lib]\ncrate-type=[\"cdylib\"]\n[workspace]\n").unwrap();
        fs::write(root.join("src/lib.rs"), "").unwrap();
        let p = Project::discover(Some(&root.join("Cargo.toml")), None).unwrap();
        assert_eq!(p.entry, root.join("src/lib.rs").canonicalize().unwrap());
    }
    #[test]
    fn configuration_names_cannot_escape_or_inject_rust() {
        for name in ["../ui", "x/y", "x;mod evil", "mod", "r#ui"] {
            assert!(Configuration::new(name.into(), None).is_err());
        }
        let c = Configuration::new("my_ui".into(), Some("dx12".into())).unwrap();
        assert_eq!(Configuration::decode(&c.encode()).unwrap(), c);
    }
}
