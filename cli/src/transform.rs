//! Parse Rust before transforming it: retain production modules, relocate only real crate paths.
use anyhow::{Context, Result, bail};
use proc_macro2::{Group, Ident, Span, TokenStream, TokenTree};
use quote::{ToTokens, quote};
use std::{
    collections::BTreeSet,
    path::{Component, Path, PathBuf},
};
use syn::{
    Item, Meta, Token,
    parse::Parser,
    punctuated::Punctuated,
    visit_mut::{self, VisitMut},
};
fn cfg_value(meta: &Meta) -> Option<bool> {
    match meta {
        Meta::Path(p) if p.is_ident("test") => Some(false),
        Meta::List(list) => {
            let values = Punctuated::<Meta, Token![,]>::parse_terminated
                .parse2(list.tokens.clone())
                .ok()?
                .iter()
                .map(cfg_value)
                .collect::<Vec<_>>();
            if list.path.is_ident("all") {
                if values.contains(&Some(false)) {
                    Some(false)
                } else if values.iter().all(|v| *v == Some(true)) {
                    Some(true)
                } else {
                    None
                }
            } else if list.path.is_ident("any") {
                if values.contains(&Some(true)) {
                    Some(true)
                } else if values.iter().all(|v| *v == Some(false)) {
                    Some(false)
                } else {
                    None
                }
            } else if list.path.is_ident("not") && values.len() == 1 {
                values[0].map(|v| !v)
            } else {
                None
            }
        }
        _ => None,
    }
}
fn attributes(item: &Item) -> &[syn::Attribute] {
    match item {
        Item::Const(x) => &x.attrs,
        Item::Enum(x) => &x.attrs,
        Item::ExternCrate(x) => &x.attrs,
        Item::Fn(x) => &x.attrs,
        Item::ForeignMod(x) => &x.attrs,
        Item::Impl(x) => &x.attrs,
        Item::Macro(x) => &x.attrs,
        Item::Mod(x) => &x.attrs,
        Item::Static(x) => &x.attrs,
        Item::Struct(x) => &x.attrs,
        Item::Trait(x) => &x.attrs,
        Item::TraitAlias(x) => &x.attrs,
        Item::Type(x) => &x.attrs,
        Item::Union(x) => &x.attrs,
        Item::Use(x) => &x.attrs,
        _ => &[],
    }
}
fn production(item: &Item) -> bool {
    attributes(item).iter().all(|attr| {
        !attr.path().is_ident("test")
            && (!attr.path().is_ident("cfg")
                || attr.parse_args::<Meta>().ok().and_then(|m| cfg_value(&m)) != Some(false))
    })
}
pub fn parse(source: &str) -> Result<syn::File> {
    let mut file = syn::parse_file(source).context("parse native Rust source")?;
    clean(&mut file.items);
    Ok(file)
}
fn clean(items: &mut Vec<Item>) {
    items.retain(production);
    for item in items {
        if let Item::Mod(m) = item
            && let Some((_, items)) = &mut m.content
        {
            clean(items);
        }
    }
}
pub fn dependencies(tokens: TokenStream, roots: &BTreeSet<String>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    scan(tokens, roots, &mut out);
    out
}
fn group_roots(group: &Group, roots: &BTreeSet<String>, out: &mut BTreeSet<String>) {
    if let Ok(items) =
        Punctuated::<syn::UseTree, Token![,]>::parse_terminated.parse2(group.stream())
    {
        for item in items {
            let name = match item {
                syn::UseTree::Path(path) => Some(path.ident),
                syn::UseTree::Name(name) => Some(name.ident),
                syn::UseTree::Rename(rename) => Some(rename.ident),
                syn::UseTree::Glob(_) => {
                    out.extend(roots.iter().cloned());
                    None
                }
                syn::UseTree::Group(_) => None,
            };
            if let Some(name) = name
                && roots.contains(&name.to_string())
            {
                out.insert(name.to_string());
            }
        }
    }
}
fn scan(tokens: TokenStream, roots: &BTreeSet<String>, out: &mut BTreeSet<String>) {
    let tokens = tokens.into_iter().collect::<Vec<_>>();
    for (i, token) in tokens.iter().enumerate() {
        if let TokenTree::Group(g) = token {
            scan(g.stream(), roots, out);
        }
        if matches!(token,TokenTree::Ident(id) if id=="crate")
            && colon(tokens.get(i + 1))
            && colon(tokens.get(i + 2))
        {
            match tokens.get(i + 3) {
                Some(TokenTree::Ident(id)) if roots.contains(&id.to_string()) => {
                    out.insert(id.to_string());
                }
                Some(TokenTree::Group(group)) => group_roots(group, roots, out),
                _ => {}
            }
        }
    }
}
pub fn super_dependencies(
    tokens: TokenStream,
    roots: &BTreeSet<String>,
    depth: usize,
) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let tokens = tokens.into_iter().collect::<Vec<_>>();
    for (i, t) in tokens.iter().enumerate() {
        if let TokenTree::Group(g) = t {
            let inline = i >= 2 && matches!(&tokens[i-2],TokenTree::Ident(id)if id=="mod");
            out.extend(super_dependencies(
                g.stream(),
                roots,
                depth + usize::from(inline),
            ));
        }
        if !matches!(t,TokenTree::Ident(id)if id=="super") {
            continue;
        }
        let mut end = i;
        let mut count = 0;
        while matches!(tokens.get(end),Some(TokenTree::Ident(id))if id=="super")
            && colon(tokens.get(end + 1))
            && colon(tokens.get(end + 2))
        {
            count += 1;
            end += 3;
        }
        if count == depth
            && let Some(TokenTree::Ident(id)) = tokens.get(end)
            && roots.contains(&id.to_string())
        {
            out.insert(id.to_string());
        }
    }
    out
}
fn colon(token: Option<&TokenTree>) -> bool {
    matches!(token,Some(TokenTree::Punct(p))if p.as_char()==':')
}
fn relocate(tokens: TokenStream, module: &str) -> TokenStream {
    let tokens = tokens.into_iter().collect::<Vec<_>>();
    let mut out = TokenStream::new();
    let module = Ident::new(module, Span::call_site());
    for (i, token) in tokens.iter().enumerate() {
        let token = if let TokenTree::Group(g) = token {
            let mut group = Group::new(g.delimiter(), relocate(g.stream(), &module.to_string()));
            group.set_span(g.span());
            TokenTree::Group(group)
        } else {
            token.clone()
        };
        out.extend([token]);
        if matches!(&tokens[i],TokenTree::Ident(id)if id=="crate")
            && colon(tokens.get(i + 1))
            && colon(tokens.get(i + 2))
        {
            out.extend(quote!(::#module));
        }
    }
    out
}
pub fn normalize(path: &Path) -> Result<PathBuf> {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(value) => out.push(value),
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    bail!("source path escapes the registry: {}", path.display())
                }
            }
            _ => bail!("source path must be relative: {}", path.display()),
        }
    }
    Ok(out)
}
fn relative(from: &Path, to: &Path) -> PathBuf {
    let a = from.components().collect::<Vec<_>>();
    let b = to.components().collect::<Vec<_>>();
    let shared = a.iter().zip(&b).take_while(|(a, b)| a == b).count();
    let mut out = PathBuf::new();
    for _ in shared..a.len() {
        out.push("..");
    }
    for c in &b[shared..] {
        out.push(c.as_os_str());
    }
    out
}
// Reexports are the source kit's interface for peers that may not have been added yet.
// Suppress only their unused-import lint; retain ordinary import/type diagnostics.
struct Reexports;
impl VisitMut for Reexports {
    fn visit_item_use_mut(&mut self, item: &mut syn::ItemUse) {
        if !matches!(item.vis, syn::Visibility::Inherited) {
            item.attrs.push(syn::parse_quote!(#[allow(unused_imports)]));
        }
        visit_mut::visit_item_use_mut(self, item);
    }
}
struct Assets<'a> {
    source: &'a Path,
    target: &'a Path,
    files: BTreeSet<String>,
    error: Option<anyhow::Error>,
}
impl VisitMut for Assets<'_> {
    fn visit_macro_mut(&mut self, node: &mut syn::Macro) {
        if node.path.is_ident("include_bytes") || node.path.is_ident("include_str") {
            let result = (|| -> Result<()> {
                let value = syn::parse2::<syn::LitStr>(node.tokens.clone())
                    .context("native asset must use a literal include path")?;
                let original = normalize(&self.source.parent().unwrap().join(value.value()))?;
                let asset = original
                    .strip_prefix("assets")
                    .context("production include must refer to a bundled asset")?;
                let target = Path::new("assets").join(asset);
                let emitted = relative(self.target.parent().unwrap_or(Path::new("")), &target)
                    .to_string_lossy()
                    .replace('\\', "/");
                let literal = syn::LitStr::new(&emitted, value.span());
                node.tokens = quote!(#literal);
                self.files
                    .insert(original.to_string_lossy().replace('\\', "/"));
                Ok(())
            })();
            if let Err(error) = result {
                self.error = Some(error);
            }
        } else {
            visit_mut::visit_macro_mut(self, node);
        }
    }
}
pub fn emit(
    file: &syn::File,
    source: &Path,
    target: &Path,
    module: &str,
) -> Result<(String, BTreeSet<String>)> {
    let mut file = file.clone();
    Reexports.visit_file_mut(&mut file);
    let mut assets = Assets {
        source,
        target,
        files: BTreeSet::new(),
        error: None,
    };
    assets.visit_file_mut(&mut file);
    if let Some(error) = assets.error {
        return Err(error);
    }
    let tokens = relocate(file.into_token_stream(), module);
    let file = syn::parse2::<syn::File>(tokens).context("validate relocated Rust module")?;
    Ok((prettyplease::unparse(&file), assets.files))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grouped_crate_imports_and_macro_paths_resolve_real_root_dependencies() {
        let roots = ["bindings", "native_alias", "theme", "button"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        let file=parse("use crate::{bindings::Bindings, theme::{Theme,Tokens}}; macro_rules! a {()=>{$crate::native_alias::x!()};}").unwrap();
        let actual = dependencies(file.to_token_stream(), &roots);
        assert_eq!(
            actual,
            ["bindings", "native_alias", "theme"]
                .into_iter()
                .map(str::to_owned)
                .collect()
        );
    }
    #[test]
    fn relocation_handles_use_groups_macros_and_visibility_without_touching_strings() {
        let f=parse(r##"pub(crate) fn text()->&'static str {let _=crate::theme::token;"crate::theme"} macro_rules! a {()=>{$crate::native_alias::x!()};} use crate::{button,card};"##).unwrap();
        let (s, _) = emit(&f, Path::new("src/a.rs"), Path::new("a.rs"), "ui").unwrap();
        assert!(s.contains("pub(crate)"));
        assert!(s.contains("crate::ui::theme"));
        assert!(s.contains("$crate::ui::native_alias"));
        assert!(s.contains("\"crate::theme\""));
        assert!(s.contains("crate::ui::{button, card}"));
    }
    #[test]
    fn test_only_modules_are_not_installed_and_nested_production_modules_stay() {
        let f = parse(
            "#[cfg(test)] mod tests; mod content { #[cfg(test)] fn test(){} pub fn actual(){} }",
        )
        .unwrap();
        assert_eq!(f.items.len(), 1);
        let (s, _) = emit(&f, Path::new("src/a.rs"), Path::new("a.rs"), "ui").unwrap();
        assert!(!s.contains("fn test"));
        assert!(s.contains("fn actual"));
    }
    #[test]
    fn asset_relocation_follows_the_emitted_file_depth() {
        let f = parse("const FONT:&[u8]=include_bytes!(\"../../assets/Inter.ttf\");").unwrap();
        let (s, a) = emit(
            &f,
            Path::new("src/theme/font.rs"),
            Path::new("theme/font.rs"),
            "ui",
        )
        .unwrap();
        assert!(s.contains("../assets/Inter.ttf"));
        assert!(a.contains("assets/Inter.ttf"));
    }
}
