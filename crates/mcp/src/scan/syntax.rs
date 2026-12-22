// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Reading syntax: doc comments, attributes, `use` trees, signatures, and
//! the enums a local `macro_rules!` writes.

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::{Attribute, Expr, Item, Lit, Meta, Visibility};

use crate::catalog::{Deprecation, Method, summary_of};

/// `use a::{b, c::d as e, f::*}` as `(Some("b"), a::b)`, `(Some("e"), a::c::d)`
/// and `(None, a::f)`.
pub(super) fn flatten_use(
    tree: &syn::UseTree,
    prefix: &mut Vec<String>,
    out: &mut Vec<(Option<String>, Vec<String>)>,
) {
    match tree {
        syn::UseTree::Path(path) => {
            prefix.push(path.ident.to_string());
            flatten_use(&path.tree, prefix, out);
            prefix.pop();
        }
        syn::UseTree::Name(name) => {
            let ident = name.ident.to_string();
            if ident == "self" {
                if let Some(last) = prefix.last() {
                    out.push((Some(last.clone()), prefix.clone()));
                }
            } else {
                let mut path = prefix.clone();
                path.push(ident.clone());
                out.push((Some(ident), path));
            }
        }
        syn::UseTree::Rename(rename) => {
            let alias = rename.rename.to_string();
            let ident = rename.ident.to_string();
            let mut path = prefix.clone();
            if ident != "self" {
                path.push(ident);
            }
            // `use Trait as _` brings a trait's methods in, and no name.
            if alias != "_" {
                out.push((Some(alias), path));
            }
        }
        syn::UseTree::Glob(_) => out.push((None, prefix.clone())),
        syn::UseTree::Group(group) => {
            for tree in &group.items {
                flatten_use(tree, prefix, out);
            }
        }
    }
}

pub(super) fn method_of(
    attrs: &[Attribute],
    sig: &syn::Signature,
    signature: String,
    type_name: &str,
) -> Method {
    let docs = docs_of(attrs);
    let receiver = match sig.receiver() {
        None => String::new(),
        Some(receiver) => match (&receiver.reference, &receiver.colon_token) {
            (Some(_), _) if receiver.mutability.is_some() => "&mut self".to_string(),
            (Some(_), _) => "&self".to_string(),
            (None, Some(_)) => one_line(&receiver.ty.to_token_stream_string()),
            (None, None) => "self".to_string(),
        },
    };
    let output = match &sig.output {
        syn::ReturnType::Default => String::new(),
        syn::ReturnType::Type(_, ty) => ty.to_token_stream_string(),
    };
    let returns_self = {
        let output = output.replace(' ', "");
        output == "Self" || (!type_name.is_empty() && output == type_name)
    };
    let name = sig.ident.to_string();
    let takes_closure = sig.inputs.iter().any(|input| {
        let text = match input {
            syn::FnArg::Typed(typed) => typed.ty.to_token_stream_string(),
            syn::FnArg::Receiver(_) => String::new(),
        };
        let text = text.replace(' ', "");
        text.contains("Fn(") || text.contains("FnMut(") || text.contains("FnOnce(")
    });
    Method {
        summary: summary_of(&docs),
        docs,
        builder: receiver == "self" && returns_self,
        callback: name.starts_with("on_") || takes_closure,
        receiver,
        name,
        signature,
        deprecated: deprecation_of(attrs),
        from_trait: None,
        provided: false,
    }
}

trait TokensText {
    fn to_token_stream_string(&self) -> String;
}

impl<T: quote::ToTokens> TokensText for T {
    fn to_token_stream_string(&self) -> String {
        let mut tokens = TokenStream::new();
        self.to_tokens(&mut tokens);
        tokens.to_string()
    }
}

/// The arms of a `macro_rules!` an app calls, by their patterns; the
/// macro's own inner arms (`(@impl ..)`) are left out.
pub(super) fn macro_rules_arms(tokens: &TokenStream) -> Vec<String> {
    let mut arms = Vec::new();
    let mut expect_matcher = true;
    for tree in tokens.clone() {
        match &tree {
            TokenTree::Group(group) if expect_matcher => {
                let matcher = group.stream().to_string();
                if !matcher.trim_start().starts_with('@') {
                    let matcher = tidy_tokens(&matcher)
                        .replace("$ ", "$")
                        .replace(": ", ":")
                        .replace(":", ": ");
                    arms.push(format!("({matcher}) => {{ .. }}"));
                }
                expect_matcher = false;
            }
            TokenTree::Punct(punct) if punct.as_char() == ';' => expect_matcher = true,
            _ => {}
        }
    }
    arms
}

pub(super) fn item_attrs(item: &Item) -> &[Attribute] {
    match item {
        Item::Const(i) => &i.attrs,
        Item::Enum(i) => &i.attrs,
        Item::ExternCrate(i) => &i.attrs,
        Item::Fn(i) => &i.attrs,
        Item::ForeignMod(i) => &i.attrs,
        Item::Impl(i) => &i.attrs,
        Item::Macro(i) => &i.attrs,
        Item::Mod(i) => &i.attrs,
        Item::Static(i) => &i.attrs,
        Item::Struct(i) => &i.attrs,
        Item::Trait(i) => &i.attrs,
        Item::TraitAlias(i) => &i.attrs,
        Item::Type(i) => &i.attrs,
        Item::Union(i) => &i.attrs,
        Item::Use(i) => &i.attrs,
        _ => &[],
    }
}

pub(super) fn item_vis(item: &Item) -> Option<&Visibility> {
    match item {
        Item::Const(i) => Some(&i.vis),
        Item::Enum(i) => Some(&i.vis),
        Item::Fn(i) => Some(&i.vis),
        Item::Static(i) => Some(&i.vis),
        Item::Struct(i) => Some(&i.vis),
        Item::Trait(i) => Some(&i.vis),
        Item::Type(i) => Some(&i.vis),
        Item::Union(i) => Some(&i.vis),
        _ => None,
    }
}

pub(super) fn is_pub(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

/// The doc comment, its lines as written less the one space after `///`.
pub fn docs_of(attrs: &[Attribute]) -> String {
    let mut lines = Vec::new();
    for attr in attrs {
        if !attr.path().is_ident("doc") {
            continue;
        }
        if let Meta::NameValue(pair) = &attr.meta
            && let Expr::Lit(lit) = &pair.value
            && let Lit::Str(text) = &lit.lit
        {
            let value = text.value();
            for line in value.lines() {
                lines.push(
                    line.strip_prefix(' ')
                        .unwrap_or(line)
                        .trim_end()
                        .to_string(),
                );
            }
            if value.is_empty() {
                lines.push(String::new());
            }
        }
    }
    while lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    while lines.first().is_some_and(|line| line.is_empty()) {
        lines.remove(0);
    }
    lines.join("\n")
}

pub(super) fn join_docs(outer: &str, inner: &str) -> String {
    match (outer.is_empty(), inner.is_empty()) {
        (true, _) => inner.to_string(),
        (_, true) => outer.to_string(),
        _ => format!("{outer}\n\n{inner}"),
    }
}

pub(super) fn is_hidden(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("doc")
            && matches!(&attr.meta, Meta::List(list) if list.tokens.to_string().contains("hidden"))
    })
}

pub(super) fn derives(attrs: &[Attribute], name: &str) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("derive")
            && matches!(&attr.meta, Meta::List(list)
                if list.tokens.clone().into_iter().any(|tree| matches!(&tree, TokenTree::Ident(ident) if ident == name)))
    })
}

/// `#[deprecated]`, `#[deprecated = ".."]` and `#[deprecated(since, note)]`.
pub fn deprecation_of(attrs: &[Attribute]) -> Option<Deprecation> {
    let attr = attrs
        .iter()
        .find(|attr| attr.path().is_ident("deprecated"))?;
    let mut deprecation = Deprecation::default();
    match &attr.meta {
        Meta::Path(_) => {}
        Meta::NameValue(pair) => {
            if let Expr::Lit(lit) = &pair.value
                && let Lit::Str(note) = &lit.lit
            {
                deprecation.note = Some(note.value());
            }
        }
        Meta::List(_) => {
            let _ = attr.parse_nested_meta(|meta| {
                let value = meta.value()?.parse::<syn::LitStr>()?.value();
                if meta.path.is_ident("since") {
                    deprecation.since = Some(value);
                } else if meta.path.is_ident("note") {
                    deprecation.note = Some(value);
                }
                Ok(())
            });
        }
    }
    deprecation.note = deprecation.note.map(|note| one_line(&note));
    Some(deprecation)
}

/// The `cfg` an item carries, as written: `windows`, `target_os = "macos"`.
pub(super) fn cfg_of(attrs: &[Attribute]) -> Option<String> {
    attrs.iter().find_map(|attr| match &attr.meta {
        Meta::List(list) if attr.path().is_ident("cfg") => Some(one_line(&list.tokens.to_string())),
        _ => None,
    })
}

/// Whether an item is only built for tests: `cfg(test)`, or `cfg(all(.., test))`.
pub(super) fn is_test_only(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| match &attr.meta {
        Meta::List(list) if attr.path().is_ident("cfg") => {
            let written = list.tokens.to_string().replace(' ', "");
            written == "test"
                || (written.starts_with("all(")
                    && written[4..written.len().saturating_sub(1)]
                        .split(',')
                        .any(|part| part == "test"))
        }
        _ => false,
    })
}

pub(super) fn line_of(span: Span) -> usize {
    span.start().line
}

pub(super) fn end_line_of(span: Span) -> usize {
    span.end().line
}

/// Code as one line: runs of white space as one space, comments taken out,
/// and no space just inside brackets, a `use` group's braces among them, or
/// before a closing one's comma.
pub fn one_line(written: &str) -> String {
    let mut out = String::with_capacity(written.len());
    for line in written.lines() {
        let line = match line.find("//") {
            // Not a `//` inside a string, as far as a signature goes.
            Some(at) if !line[..at].contains('"') => &line[..at],
            _ => line,
        };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(line);
    }
    let mut squeezed = String::with_capacity(out.len());
    let mut last_space = false;
    for ch in out.chars() {
        if ch.is_whitespace() {
            if !last_space {
                squeezed.push(' ');
            }
            last_space = true;
        } else {
            squeezed.push(ch);
            last_space = false;
        }
    }
    let mut text = squeezed;
    for (from, to) in [
        ("( ", "("),
        (" )", ")"),
        ("[ ", "["),
        (" ]", "]"),
        (",)", ")"),
        (",]", "]"),
        // A `use` group written over several lines: `use a::{b, c};`.
        ("::{ ", "::{"),
        (", };", "};"),
    ] {
        while text.contains(from) {
            text = text.replace(from, to);
        }
    }
    text.trim().trim_end_matches(',').trim().to_string()
}

/// The body of a `macro_rules!`'s first arm.
pub(super) fn first_transcriber(rules: &TokenStream) -> TokenStream {
    let mut groups = rules.clone().into_iter().filter_map(|tree| match tree {
        TokenTree::Group(group) => Some(group.stream()),
        _ => None,
    });
    let _matcher = groups.next();
    groups.next().unwrap_or_default()
}

/// The `pub fn`s and `pub const`s of the `impl $name { .. }` blocks in a
/// macro's body, with their doc comments: the parts that name no macro
/// variable.
pub(super) fn transcribed_methods(body: &TokenStream, type_name: &str) -> Vec<Method> {
    let trees: Vec<TokenTree> = body.clone().into_iter().collect();
    let mut methods = Vec::new();
    for (at, tree) in trees.iter().enumerate() {
        let TokenTree::Ident(ident) = tree else {
            continue;
        };
        if ident != "impl" {
            continue;
        }
        let Some(TokenTree::Group(block)) = trees[at + 1..]
            .iter()
            .find(|tree| matches!(tree, TokenTree::Group(group) if group.delimiter() == proc_macro2::Delimiter::Brace))
        else {
            continue;
        };
        let inner: Vec<TokenTree> = block.stream().into_iter().collect();
        let mut docs: Vec<String> = Vec::new();
        let mut index = 0;
        while index < inner.len() {
            match &inner[index] {
                TokenTree::Punct(punct) if punct.as_char() == '#' => {
                    if let Some(TokenTree::Group(attr)) = inner.get(index + 1) {
                        let attr_text = attr.stream().to_string();
                        if let Some(rest) = attr_text.strip_prefix("doc =") {
                            let text: String =
                                serde_json::from_str(rest.trim()).unwrap_or_default();
                            docs.push(text.strip_prefix(' ').unwrap_or(&text).to_string());
                        }
                    }
                    index += 2;
                }
                TokenTree::Ident(word) if word == "pub" => {
                    // Up to the body, or the `=` of a constant.
                    let mut end = index + 1;
                    while end < inner.len() {
                        match &inner[end] {
                            TokenTree::Group(group)
                                if group.delimiter() == proc_macro2::Delimiter::Brace =>
                            {
                                break;
                            }
                            TokenTree::Punct(punct)
                                if punct.as_char() == '=' || punct.as_char() == ';' =>
                            {
                                break;
                            }
                            _ => end += 1,
                        }
                    }
                    let signature: TokenStream = inner[index..end].iter().cloned().collect();
                    let written = tidy_tokens(&signature.to_string());
                    let name = inner[index..end].iter().find_map(|tree| match tree {
                        TokenTree::Ident(word)
                            if word != "pub" && word != "fn" && word != "const" =>
                        {
                            Some(word.to_string())
                        }
                        _ => None,
                    });
                    if let Some(name) = name
                        && !written.contains('$')
                    {
                        let doc_text = docs.join("\n");
                        let receiver = if written.contains("(self") {
                            "self".to_string()
                        } else if written.contains("(&self") {
                            "&self".to_string()
                        } else {
                            String::new()
                        };
                        methods.push(Method {
                            summary: summary_of(&doc_text),
                            docs: doc_text,
                            builder: receiver == "self"
                                && (written.ends_with("-> Self")
                                    || written.ends_with(&format!("-> {type_name}"))),
                            callback: false,
                            receiver,
                            name,
                            signature: written,
                            deprecated: None,
                            from_trait: None,
                            provided: false,
                        });
                    }
                    docs.clear();
                    // Past the body.
                    index = end + 1;
                }
                _ => {
                    docs.clear();
                    index += 1;
                }
            }
        }
    }
    methods
}

/// Printed tokens as code is written: `fn id (self) -> & 'static str` as
/// `fn id(self) -> &'static str`.
pub(super) fn tidy_tokens(text: &str) -> String {
    let mut text = one_line(text);
    for (from, to) in [
        (" (", "("),
        (" ,", ","),
        (" :", ":"),
        ("& ", "&"),
        (" <", "<"),
        ("< ", "<"),
        (" >", ">"),
        (":: ", "::"),
        (" ::", "::"),
    ] {
        while text.contains(from) {
            text = text.replace(from, to);
        }
    }
    text.replace("->", " -> ")
        .replace("  ", " ")
        .replace(">  ", "> ")
}
