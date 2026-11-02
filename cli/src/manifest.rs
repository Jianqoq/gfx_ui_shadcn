//! Preserve Cargo dependency declarations while adding only required native dependencies.
use crate::project::Project;
use anyhow::{Context, Result, ensure};
use std::{collections::BTreeSet, fs};
use toml_edit::{DocumentMut, Item, Table, value};
impl Project {
    pub fn manifest_with_dependencies(
        &self,
        source: &str,
        required: &BTreeSet<String>,
        backend: &str,
    ) -> Result<String> {
        let mut document = self.manifest_text()?.parse::<DocumentMut>()?;
        let source = source.parse::<DocumentMut>()?;
        if !document.contains_key("dependencies") {
            document["dependencies"] = Item::Table(Table::new());
        }
        for name in required {
            let expected = source["dependencies"]
                .get(name)
                .with_context(|| format!("missing native dependency {name}"))?
                .clone();
            if document["dependencies"].get(name).is_none() {
                document["dependencies"][name] = expected;
            }
            if name == "gfx_ui" {
                let item = &document["dependencies"][name];
                let inherited = item.get("workspace").and_then(Item::as_bool) == Some(true);
                let workspace;
                if inherited {
                    workspace = fs::read_to_string(self.workspace.join("Cargo.toml"))?
                        .parse::<DocumentMut>()?;
                    validate_renderer(
                        &workspace["workspace"]["dependencies"][name],
                        &source["dependencies"][name],
                    )?;
                } else {
                    validate_renderer(item, &source["dependencies"][name])?;
                }
                let table = document["dependencies"][name]
                    .as_table_like_mut()
                    .context("renderer dependency must use a table")?;
                let mut features = table
                    .get("features")
                    .and_then(Item::as_array)
                    .cloned()
                    .unwrap_or_default();
                if !features.iter().any(|f| f.as_str() == Some(backend)) {
                    features.push(backend);
                }
                table.insert("features", value(features));
                if !inherited {
                    table.insert("default-features", value(false));
                }
            }
        }
        Ok(document.to_string())
    }
}
fn validate_renderer(current: &Item, expected: &Item) -> Result<()> {
    ensure!(
        current.get("git").and_then(Item::as_str) == expected.get("git").and_then(Item::as_str)
            && current.get("rev").and_then(Item::as_str)
                == expected.get("rev").and_then(Item::as_str),
        "existing gfx_ui dependency differs from the component source's pinned renderer; unify its Git URL and revision first"
    );
    ensure!(
        current.get("default-features").and_then(Item::as_bool) != Some(true),
        "gfx_ui must not enable default backend features implicitly"
    );
    Ok(())
}
