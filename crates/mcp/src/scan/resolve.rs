// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Name resolution: what a path names, seen from a module, and the public
//! paths of every item, walked from each crate's root.

use std::collections::{BTreeMap, BTreeSet};

use super::{DefKind, Entry, Export, ImplsOf, Res, Target, World};
use crate::catalog::{Deprecation, Kind};

impl World {
    fn root_named(&self, name: &str) -> Option<usize> {
        self.specs
            .iter()
            .position(|spec| spec.name == name)
            .map(|krate| self.roots[krate])
    }

    /// What `segments` names, seen from `module`.
    pub fn resolve(&self, module: usize, segments: &[String]) -> Vec<Res> {
        self.resolve_depth(module, segments, 0)
    }

    fn resolve_depth(&self, module: usize, segments: &[String], depth: u32) -> Vec<Res> {
        if depth > 24 || segments.is_empty() {
            return Vec::new();
        }
        let first = segments[0].as_str();
        let mut current: Vec<Res> = match first {
            "crate" => vec![Res::Module(self.roots[self.modules[module].krate])],
            "self" => vec![Res::Module(module)],
            "super" => self.modules[module]
                .parent
                .map(Res::Module)
                .into_iter()
                .collect(),
            "" => match segments.get(1).and_then(|name| self.root_named(name)) {
                Some(root) => {
                    return self.walk(vec![Res::Module(root)], &segments[2..], depth);
                }
                None => vec![Res::External(segments[1..].join("::"))],
            },
            name => {
                let found = self.lookup(module, name, depth + 1);
                if !found.is_empty() {
                    found
                } else if let Some(root) = self.root_named(name) {
                    vec![Res::Module(root)]
                } else {
                    vec![Res::External(name.to_string())]
                }
            }
        };
        // `super::super::x`
        let mut rest = &segments[1..];
        while let Some(next) = rest.first() {
            if next != "super" {
                break;
            }
            current = current
                .into_iter()
                .filter_map(|res| match res {
                    Res::Module(m) => self.modules[m].parent.map(Res::Module),
                    _ => None,
                })
                .collect();
            rest = &rest[1..];
        }
        self.walk(current, rest, depth)
    }

    fn walk(&self, mut current: Vec<Res>, rest: &[String], depth: u32) -> Vec<Res> {
        for segment in rest {
            let mut next = Vec::new();
            for res in current {
                match res {
                    Res::Module(m) => next.extend(self.lookup(m, segment, depth + 1)),
                    // An enum's variant: the enum is what is documented. A
                    // function or a constant is never the start of a path.
                    Res::Def(d) if self.defs[d].kind == DefKind::Enum => next.push(Res::Def(d)),
                    Res::Def(_) => {}
                    Res::External(path) => next.push(Res::External(format!("{path}::{segment}"))),
                }
            }
            next.sort();
            next.dedup();
            current = next;
        }
        current
    }

    /// What the `use` entry `index` of `module` brings in.
    fn resolve_entry(&self, module: usize, index: usize, depth: u32) -> Vec<Res> {
        let Target::Use(path) = &self.modules[module].entries[index].target else {
            return Vec::new();
        };
        if self.resolving.borrow().contains(&(module, index)) {
            return Vec::new();
        }
        self.resolving.borrow_mut().push((module, index));
        let found = self.resolve_depth(module, path, depth + 1);
        self.resolving.borrow_mut().pop();
        found
    }

    /// The things `name` stands for in `module`: what it defines or brings
    /// in under that name, else what its glob imports do.
    fn lookup(&self, module: usize, name: &str, depth: u32) -> Vec<Res> {
        if depth > 24 {
            return Vec::new();
        }
        let mut found = Vec::new();
        for (index, entry) in self.modules[module].entries.iter().enumerate() {
            if entry.name != name {
                continue;
            }
            match &entry.target {
                Target::Def(d) => found.push(Res::Def(*d)),
                Target::Module(m) => found.push(Res::Module(*m)),
                Target::Use(_) => found.extend(self.resolve_entry(module, index, depth)),
            }
        }
        if found.is_empty() {
            for glob in &self.modules[module].globs {
                for res in self.resolve_depth(module, &glob.path, depth + 1) {
                    if let Res::Module(m) = res
                        && m != module
                    {
                        found.extend(self.lookup(m, name, depth + 1));
                    }
                }
            }
        }
        found.sort();
        found.dedup();
        found
    }

    /// The names `module` makes public, each with what it names.
    fn public_names(&self, module: usize, depth: u32) -> Vec<(String, Res, &Entry)> {
        let mut names = Vec::new();
        if depth > 8 {
            return names;
        }
        for (index, entry) in self.modules[module].entries.iter().enumerate() {
            if !entry.public || entry.hidden {
                continue;
            }
            let targets = match &entry.target {
                Target::Def(d) => vec![Res::Def(*d)],
                Target::Module(m) => vec![Res::Module(*m)],
                Target::Use(_) => self.resolve_entry(module, index, 0),
            };
            for res in targets {
                names.push((entry.name.clone(), res, entry));
            }
        }
        for glob in &self.modules[module].globs {
            if !glob.public {
                continue;
            }
            for res in self.resolve(module, &glob.path) {
                if let Res::Module(m) = res
                    && m != module
                {
                    names.extend(self.public_names(m, depth + 1));
                }
            }
        }
        names
    }

    /// Every public path of every crate, from its root down `pub mod` and
    /// `pub use`, with the modules reached on the way.
    pub fn exports(&self) -> (Vec<Export>, BTreeMap<usize, Vec<Export>>) {
        let mut exports = Vec::new();
        let mut modules: BTreeMap<usize, Vec<Export>> = BTreeMap::new();
        let mut queue: std::collections::VecDeque<(usize, Vec<String>, Option<Deprecation>)> = self
            .roots
            .iter()
            .map(|&root| (root, self.modules[root].path.clone(), None))
            .collect();
        let mut seen: BTreeSet<(usize, Vec<String>)> = BTreeSet::new();
        while let Some((module, path, deprecated)) = queue.pop_front() {
            if path.len() > 6 || !seen.insert((module, path.clone())) {
                continue;
            }
            for (name, res, entry) in self.public_names(module, 0) {
                let mut at = path.clone();
                at.push(name);
                let deprecated = entry.deprecated.clone().or_else(|| deprecated.clone());
                let source = self.sources[entry.file].rel.clone();
                let export = Export {
                    path: at.clone(),
                    res: res.clone(),
                    deprecated: deprecated.clone(),
                    docs: entry.docs.clone(),
                    written: entry.written.clone(),
                    source,
                    cfg: entry.cfg.clone(),
                };
                match res {
                    Res::Module(child) => {
                        modules.entry(child).or_default().push(export);
                        queue.push_back((child, at, deprecated));
                    }
                    _ => exports.push(export),
                }
            }
        }
        (exports, modules)
    }

    /// The methods, trait implementations and events of `def`, and for a
    /// trait, what implements it.
    pub fn impls_of(&self, def: usize) -> (ImplsOf, Vec<String>) {
        let mut of = ImplsOf::default();
        let mut implementors = Vec::new();
        for block in &self.impls {
            let self_res = block
                .self_path
                .as_ref()
                .map(|path| self.resolve(block.module, path))
                .unwrap_or_default();
            let is_self = self_res.contains(&Res::Def(def));
            if is_self {
                match &block.trait_written {
                    Some(written) => {
                        if !of.traits.contains(written) {
                            of.traits.push(written.clone());
                        }
                        if let Some(event) = written
                            .strip_prefix("EventEmitter<")
                            .and_then(|rest| rest.strip_suffix('>'))
                        {
                            of.events.push(event.to_string());
                        }
                    }
                    None => of.methods.extend(block.methods.iter().cloned()),
                }
            }
            let Some(trait_path) = &block.trait_path else {
                continue;
            };
            if self.defs[def].kind != DefKind::Trait
                || !self
                    .resolve(block.module, trait_path)
                    .contains(&Res::Def(def))
            {
                continue;
            }
            let implementor = match self_res.iter().find_map(|res| match res {
                Res::Def(d) => Some(self.defs[*d].name.clone()),
                _ => None,
            }) {
                Some(name) => name,
                None => block.header.clone(),
            };
            if !implementors.contains(&implementor) {
                implementors.push(implementor);
            }
        }
        of.traits.sort();
        of.events.sort();
        of.events.dedup();
        implementors.sort();
        (of, implementors)
    }

    /// What kind of item a definition is, as an app uses it.
    pub fn kind_of(&self, def: usize, traits: &[String]) -> Kind {
        let named = |name: &str| {
            traits
                .iter()
                .any(|written| written == name || written.starts_with(&format!("{name}<")))
        };
        match self.defs[def].kind {
            DefKind::Struct | DefKind::Enum | DefKind::Union => {
                if self.defs[def].into_element
                    || named("RenderOnce")
                    || named("IntoElement")
                    || named("Element")
                {
                    Kind::Element
                } else if named("Render") || named("EventEmitter") {
                    Kind::Entity
                } else if self.defs[def].kind == DefKind::Enum {
                    Kind::Enum
                } else {
                    Kind::Struct
                }
            }
            DefKind::Trait => Kind::Trait,
            DefKind::Fn => Kind::Fn,
            DefKind::Const => Kind::Const,
            DefKind::Static => Kind::Static,
            DefKind::Type => Kind::Type,
            DefKind::Macro => Kind::Macro,
        }
    }
}
