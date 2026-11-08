//! Syn treats macro bodies as opaque tokens. Nested asset includes still need relocation and copying.
use super::{normalize, relative};
use anyhow::{Context, Result, ensure};
use proc_macro2::{Group, TokenStream, TokenTree};
use quote::quote;
use std::{collections::BTreeSet, path::Path};
use syn::{Token, parse::Parser, punctuated::Punctuated};

struct Assets<'a> {
    source: &'a Path,
    target: &'a Path,
    files: BTreeSet<String>,
}
impl Assets<'_> {
    fn include(&mut self, tokens: TokenStream) -> Result<TokenStream> {
        let values = Punctuated::<syn::LitStr, Token![,]>::parse_terminated
            .parse2(tokens)
            .context("native asset must use a literal include path")?;
        ensure!(
            values.len() == 1,
            "native asset must have one literal include path"
        );
        let value = &values[0];
        let original = normalize(&self.source.parent().unwrap().join(value.value()))?;
        let asset = original
            .strip_prefix("assets")
            .context("production include must refer to a bundled asset")?;
        let target = Path::new("assets").join(asset);
        let emitted = relative(self.target.parent().unwrap_or(Path::new("")), &target)
            .to_string_lossy()
            .replace('\\', "/");
        let literal = syn::LitStr::new(&emitted, value.span());
        self.files
            .insert(original.to_string_lossy().replace('\\', "/"));
        Ok(quote!(#literal))
    }
    fn walk(&mut self, tokens: TokenStream) -> Result<TokenStream> {
        let mut input = tokens.into_iter().peekable();
        let mut output = TokenStream::new();
        while let Some(token) = input.next() {
            if matches!(&token, TokenTree::Ident(name) if name == "include_bytes" || name == "include_str")
                && matches!(input.peek(), Some(TokenTree::Punct(punctuation)) if punctuation.as_char() == '!')
            {
                let bang = input.next().unwrap();
                let Some(TokenTree::Group(group)) = input.next() else {
                    anyhow::bail!("native asset include needs a delimited argument")
                };
                let mut relocated = Group::new(group.delimiter(), self.include(group.stream())?);
                relocated.set_span(group.span());
                output.extend([token, bang, TokenTree::Group(relocated)]);
            } else if let TokenTree::Group(group) = token {
                let mut relocated = Group::new(group.delimiter(), self.walk(group.stream())?);
                relocated.set_span(group.span());
                output.extend([TokenTree::Group(relocated)]);
            } else {
                output.extend([token]);
            }
        }
        Ok(output)
    }
}
pub(super) fn relocate(
    tokens: TokenStream,
    source: &Path,
    target: &Path,
) -> Result<(TokenStream, BTreeSet<String>)> {
    let mut assets = Assets {
        source,
        target,
        files: BTreeSet::new(),
    };
    let tokens = assets.walk(tokens)?;
    Ok((tokens, assets.files))
}
