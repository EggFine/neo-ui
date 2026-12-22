// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The MCP server: seven read-only tools and the same content as
//! resources, answered from the catalog built into the binary. It reads no
//! file, writes none and opens no connection; it speaks MCP over stdin and
//! stdout, through the official Rust SDK (`rmcp`).

use std::fmt::Write as _;
use std::sync::Arc;

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    Implementation, ListResourceTemplatesResult, ListResourcesResult, PaginatedRequestParams,
    ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult, Resource,
    ResourceContents, ResourceTemplate, ServerCapabilities, ServerConfig,
};
use rmcp::service::RequestContext;
use rmcp::{
    ErrorData, RoleServer, ServerHandler, ServiceExt as _, schemars, tool, tool_handler,
    tool_router,
};
use serde::Deserialize;

use crate::catalog::{Catalog, Kind};
use crate::generate::TOKEN_GROUPS;
use crate::{render, search};

/// What the server tells a client it is for.
const INSTRUCTIONS: &str = "neo-ui's API, generated from its source: a desktop UI layer for Rust on \
GPUI Kit. Before writing neo-ui code, look the component up (`search`, then `get_component`) and \
start from a gallery sample (`get_example`), whose code compiles. `get_guide getting-started` shows \
a whole app; `get_guide common-mistakes` the usual slips. Use neo-ui's own controls, not the kit's \
`gpui_kit::component` ones; take sizes and durations from `get_theme_tokens`; check \
`get_migration` before using an API marked deprecated.";

/// An optional parameter: left out, or sent as `null`, it is its default.
/// Written as a plain optional field rather than a nullable one, so that the
/// tool schemas use a single `type` throughout, which every client reads.
fn or_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Option::unwrap_or_default)
}

fn yes() -> bool {
    true
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct ListParams {
    /// Only items of this kind: element, entity, struct, enum, trait, fn, const, type, macro, module, reexport.
    #[serde(default, deserialize_with = "or_default")]
    pub kind: String,
    /// Only items in this module or crate, such as `neo_ui`, `neo_ui::ribbon` or `neo_look`.
    #[serde(default, deserialize_with = "or_default")]
    pub module: String,
    /// Only items whose name or summary has this text.
    #[serde(default, deserialize_with = "or_default")]
    pub query: String,
    /// List deprecated items too.
    #[serde(default = "yes")]
    pub include_deprecated: bool,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct NameParams {
    /// The item's name or path: `Button`, `neo_ui::Button`, `neo_ui::ribbon`, or `Button::label` for one method.
    pub name: String,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct ExampleParams {
    /// A sample's id, such as `button_click`.
    #[serde(default, deserialize_with = "or_default")]
    pub id: String,
    /// Or a component's name or path: the samples that use it.
    #[serde(default, deserialize_with = "or_default")]
    pub component: String,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct SearchParams {
    /// Words to find, such as `dropdown menu` or `focus ring`.
    pub query: String,
    /// How many hits at most, 1 to 100 (20 when left out).
    #[serde(default, deserialize_with = "or_default")]
    pub limit: u32,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct TokensParams {
    /// One group: sizes, durations, radii, colours, easing, look or limits. All when left out.
    #[serde(default, deserialize_with = "or_default")]
    pub group: String,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct GuideParams {
    /// The guide: getting-started, patterns, i18n, accessibility, testing or common-mistakes. The list when left out.
    #[serde(default, deserialize_with = "or_default")]
    pub topic: String,
}

/// The answers, as Markdown; the MCP tools and resources call these.
pub struct Answers {
    pub catalog: Catalog,
}

impl Answers {
    pub fn list_components(&self, params: &ListParams) -> String {
        let kind = Some(params.kind.trim()).filter(|kind| !kind.is_empty());
        let kind_filter = match kind {
            Some(word) => match Kind::from_word(word) {
                Some(kind) => Some(kind),
                None => {
                    let words: Vec<&str> = Kind::ALL.iter().map(|kind| kind.word()).collect();
                    return format!("No kind `{word}`. Kinds: {}.", words.join(", "));
                }
            },
            None => None,
        };
        let module = Some(params.module.trim()).filter(|module| !module.is_empty());
        let query = Some(params.query.trim().to_lowercase()).filter(|query| !query.is_empty());
        let with_deprecated = params.include_deprecated;
        let items: Vec<String> = self
            .catalog
            .items
            .iter()
            .filter(|item| kind_filter.is_none_or(|kind| item.kind == kind))
            .filter(|item| {
                module.is_none_or(|module| {
                    item.module == module
                        || item.module.starts_with(&format!("{module}::"))
                        || item.krate == module
                })
            })
            .filter(|item| {
                query.as_ref().is_none_or(|query| {
                    item.name.to_lowercase().contains(query.as_str())
                        || item.summary.to_lowercase().contains(query.as_str())
                })
            })
            .filter(|item| with_deprecated || item.deprecated.is_none())
            .map(render::item_line)
            .collect();
        if items.is_empty() {
            return "Nothing matches. `search` looks through docs, guides and samples too."
                .to_string();
        }
        format!(
            "{} item(s). `get_component` gives one in full.\n\n{}\n",
            items.len(),
            items.join("\n")
        )
    }

    pub fn get_component(&self, name: &str) -> String {
        let found = self.catalog.find_items(name);
        if let [item] = found.as_slice() {
            return render::component(&self.catalog, item, 1);
        }
        if found.len() > 1 {
            let lines: Vec<String> = found.iter().map(|item| render::item_line(item)).collect();
            return format!(
                "`{name}` names {} items; ask for one by its path:\n\n{}\n",
                found.len(),
                lines.join("\n")
            );
        }
        // `Type::method`
        if let Some((owner, method)) = name.trim().rsplit_once("::")
            && let [item] = self.catalog.find_items(owner).as_slice()
            && let Some(found) = item
                .constructors
                .iter()
                .chain(&item.methods)
                .find(|candidate| candidate.name == method)
        {
            let mut out = format!("# `{}::{}`\n\n", item.path, found.name);
            let _ = writeln!(out, "```rust\n{}\n```\n", found.signature);
            if let Some(deprecated) = &found.deprecated {
                let _ = writeln!(
                    out,
                    "> **{}.**\n",
                    crate::generate::deprecation_line(deprecated)
                );
            }
            if let Some(from) = &found.from_trait {
                let _ = writeln!(out, "From `impl {from}`.\n");
            }
            let docs = if found.docs.is_empty() {
                &found.summary
            } else {
                &found.docs
            };
            if !docs.is_empty() {
                let _ = writeln!(out, "{docs}\n");
            }
            let _ = writeln!(out, "On `{}`: {}", item.path, item.summary);
            return out;
        }
        let hits = search::search(&self.catalog, name, 8);
        let mut out = format!("No item is called `{name}`.");
        if !hits.is_empty() {
            out.push_str(" Close matches:\n\n");
            for hit in hits {
                let _ = writeln!(out, "- {} `{}` — {}", hit.kind, hit.id, hit.line);
            }
        }
        out
    }

    pub fn get_example(&self, params: &ExampleParams) -> String {
        let component = Some(params.component.trim()).filter(|name| !name.is_empty());
        if let Some(id) = Some(params.id.trim()).filter(|id| !id.is_empty()) {
            if let Some(sample) = self.catalog.sample(id) {
                return render::example(sample);
            }
            // An id may be a component's name too.
            if component.is_none() && !self.catalog.find_items(id).is_empty() {
                return self.examples_of(id);
            }
            let ids: Vec<&str> = self
                .catalog
                .samples
                .iter()
                .map(|sample| sample.id.as_str())
                .collect();
            return format!("No sample `{id}`. The samples: {}.", ids.join(", "));
        }
        match component {
            Some(name) => self.examples_of(name),
            None => "Give a sample's `id` (`search` finds them) or a `component`.".to_string(),
        }
    }

    fn examples_of(&self, name: &str) -> String {
        let found = self.catalog.find_items(name);
        let Some(item) = found.first() else {
            return format!("No item is called `{name}`.");
        };
        let samples = self.catalog.samples_using(&item.path);
        if samples.is_empty() {
            return format!(
                "No gallery sample uses `{}`. `get_component {}` shows its API; `search` may find a guide.",
                item.path, item.path
            );
        }
        let mut out = format!("{} sample(s) use `{}`.\n\n", samples.len(), item.path);
        for sample in samples.iter().take(4) {
            out.push_str(&render::example(sample));
            out.push('\n');
        }
        if samples.len() > 4 {
            let rest: Vec<String> = samples[4..]
                .iter()
                .map(|sample| format!("`{}`", sample.id))
                .collect();
            let _ = writeln!(out, "More: {} (ask `get_example` by id).", rest.join(", "));
        }
        out
    }

    pub fn search(&self, query: &str, limit: u32) -> String {
        let limit = if limit == 0 { 20 } else { limit.min(100) } as usize;
        let hits = search::search(&self.catalog, query, limit);
        if hits.is_empty() {
            return format!("Nothing found for `{query}`. Fewer or other words may find more.");
        }
        let mut out = format!("{} hit(s) for `{query}`:\n\n", hits.len());
        for hit in hits {
            let ask = match hit.kind {
                "component" => format!("get_component `{}`", hit.id),
                "guide" => format!("get_guide `{}`", hit.id),
                "example" => format!("get_example `{}`", hit.id),
                _ => format!("get_theme_tokens `{}`", hit.id),
            };
            let _ = writeln!(
                out,
                "- **{}** ({}; {ask}) — {}",
                hit.title, hit.kind, hit.line
            );
        }
        out
    }

    pub fn get_theme_tokens(&self, group: &str) -> String {
        match Some(group.trim()).filter(|group| !group.is_empty()) {
            Some(group) if !TOKEN_GROUPS.contains(&group) => {
                format!(
                    "No token group `{group}`. Groups: {}.",
                    TOKEN_GROUPS.join(", ")
                )
            }
            group => render::tokens(&self.catalog, group),
        }
    }

    pub fn get_guide(&self, topic: &str) -> String {
        if let Some(topic) = Some(topic.trim()).filter(|topic| !topic.is_empty()) {
            if topic == "migration" {
                return self.get_migration();
            }
            if let Some(guide) = self.catalog.guide(topic) {
                return render::guide(guide);
            }
        }
        let mut out = String::from("The guides:\n\n");
        for guide in &self.catalog.guides {
            let _ = writeln!(
                out,
                "- `{}`: {} — {}",
                guide.topic, guide.title, guide.summary
            );
        }
        out.push_str("- `migration`: what changed in the API (also `get_migration`)\n");
        out
    }

    pub fn get_migration(&self) -> String {
        render::migration(&self.catalog)
    }

    /// The resources a client can list.
    pub fn resources(&self) -> Vec<Resource> {
        let markdown = |resource: Resource| resource.with_mime_type("text/markdown");
        let mut resources = vec![
            markdown(
                Resource::new("neo-ui://components", "components")
                    .with_description("Every public item, one line each"),
            ),
            markdown(
                Resource::new("neo-ui://examples", "examples")
                    .with_description("Every gallery sample, by page"),
            ),
            markdown(
                Resource::new("neo-ui://tokens", "tokens")
                    .with_description("neo-look's design tokens"),
            ),
            markdown(
                Resource::new("neo-ui://migration", "migration")
                    .with_description("What changed in the API"),
            ),
        ];
        for guide in &self.catalog.guides {
            resources.push(markdown(
                Resource::new(
                    format!("neo-ui://guide/{}", guide.topic),
                    guide.topic.clone(),
                )
                .with_title(guide.title.clone())
                .with_description(guide.summary.clone()),
            ));
        }
        resources
    }

    pub fn resource_templates(&self) -> Vec<ResourceTemplate> {
        [
            (
                "neo-ui://component/{name}",
                "component",
                "One item in full, by name or path",
            ),
            (
                "neo-ui://example/{id}",
                "example",
                "One gallery sample, with its imports",
            ),
            ("neo-ui://guide/{topic}", "guide", "One guide"),
            ("neo-ui://tokens/{group}", "tokens", "One group of tokens"),
        ]
        .into_iter()
        .map(|(template, name, description)| {
            ResourceTemplate::new(template, name)
                .with_description(description)
                .with_mime_type("text/markdown")
        })
        .collect()
    }

    /// What a resource's address holds, or `None` for an address it does not know.
    pub fn read(&self, uri: &str) -> Option<String> {
        let rest = uri.strip_prefix("neo-ui://")?;
        let (head, tail) = match rest.split_once('/') {
            Some((head, tail)) => (head, Some(percent_decoded(tail))),
            None => (rest, None),
        };
        match (head, tail.as_deref()) {
            ("components", None) => Some(render::components_index(&self.catalog)),
            ("examples", None) => Some(render::examples_index(&self.catalog)),
            ("tokens", None) => Some(render::tokens(&self.catalog, None)),
            ("tokens", Some(group)) if TOKEN_GROUPS.contains(&group) => {
                Some(render::tokens(&self.catalog, Some(group)))
            }
            ("migration", None) => Some(self.get_migration()),
            ("guide", Some(topic)) => self.catalog.guide(topic).map(render::guide),
            ("example", Some(id)) => self.catalog.sample(id).map(render::example),
            ("component", Some(name)) => match self.catalog.find_items(name).as_slice() {
                [item] => Some(render::component(&self.catalog, item, 1)),
                [] => None,
                _ => Some(self.get_component(name)),
            },
            _ => None,
        }
    }
}

/// `%3A%3A` as `::`, for paths written into an address.
fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%'
            && at + 2 < bytes.len()
            && let Some(byte) = std::str::from_utf8(&bytes[at + 1..at + 3])
                .ok()
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        {
            out.push(byte);
            at += 3;
            continue;
        }
        out.push(bytes[at]);
        at += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The server: [`Answers`] behind MCP.
#[derive(Clone)]
pub struct NeoUiServer {
    answers: Arc<Answers>,
    tool_router: ToolRouter<Self>,
}

impl NeoUiServer {
    pub fn new(catalog: Catalog) -> Self {
        Self {
            answers: Arc::new(Answers { catalog }),
            tool_router: Self::tool_router(),
        }
    }

    pub fn answers(&self) -> &Answers {
        &self.answers
    }
}

#[tool_router]
impl NeoUiServer {
    #[tool(
        description = "List neo-ui's public items (components, functions, traits, modules), one line each: path, kind, summary, deprecation. Filter by kind, module or text.",
        annotations(
            title = "List components",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    fn list_components(&self, Parameters(params): Parameters<ListParams>) -> String {
        self.answers.list_components(&params)
    }

    #[tool(
        description = "Everything about one item: its import path, kind, signature, constructors, builder methods, callbacks, events, traits, deprecation and the gallery samples that use it.",
        annotations(
            title = "Get a component",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    fn get_component(&self, Parameters(params): Parameters<NameParams>) -> String {
        self.answers.get_component(&params.name)
    }

    #[tool(
        description = "A gallery sample's code, which compiles in the gallery, with the imports of its page and the state it reads. By sample id, or the samples that use a component.",
        annotations(
            title = "Get an example",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    fn get_example(&self, Parameters(params): Parameters<ExampleParams>) -> String {
        self.answers.get_example(&params)
    }

    #[tool(
        description = "Keyword search across components, guides, gallery samples and design tokens.",
        annotations(title = "Search", read_only_hint = true, open_world_hint = false)
    )]
    fn search(&self, Parameters(params): Parameters<SearchParams>) -> String {
        self.answers.search(&params.query, params.limit)
    }

    #[tool(
        description = "neo-look's design tokens: control heights and other sizes, durations, radii, colours, easing, the Look options and limits.",
        annotations(
            title = "Get theme tokens",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    fn get_theme_tokens(&self, Parameters(params): Parameters<TokensParams>) -> String {
        self.answers.get_theme_tokens(&params.group)
    }

    #[tool(
        description = "A guide: getting-started (a whole app), patterns, i18n, accessibility (keyboard and screen readers), testing, common-mistakes, or migration.",
        annotations(title = "Get a guide", read_only_hint = true, open_world_hint = false)
    )]
    fn get_guide(&self, Parameters(params): Parameters<GuideParams>) -> String {
        self.answers.get_guide(&params.topic)
    }

    #[tool(
        description = "What changed in neo-ui's API: CHANGELOG's migration table (before → now) and every deprecated item with what replaces it.",
        annotations(
            title = "Get migration notes",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    fn get_migration(&self) -> String {
        self.answers.get_migration()
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for NeoUiServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .build(),
        )
        .with_server_info(
            Implementation::new("neo-ui-mcp", env!("CARGO_PKG_VERSION"))
                .with_title("neo-ui")
                .with_description("neo-ui's API, guides and examples for coding assistants"),
        )
        .with_instructions(INSTRUCTIONS)
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        Ok(ListResourcesResult::with_all_items(
            self.answers.resources(),
        ))
    }

    async fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourceTemplatesResult, ErrorData> {
        Ok(ListResourceTemplatesResult::with_all_items(
            self.answers.resource_templates(),
        ))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        match self.answers.read(&request.uri) {
            Some(text) => Ok(ReadResourceResult::new(vec![
                ResourceContents::text(text, request.uri).with_mime_type("text/markdown"),
            ])
            .into()),
            None => Err(ErrorData::resource_not_found(
                format!(
                    "no resource `{}`; list_resources and the templates name them",
                    request.uri
                ),
                None,
            )),
        }
    }
}

/// Serves the built-in catalog on stdin and stdout until the client leaves.
pub fn serve_stdio() -> anyhow::Result<()> {
    let catalog = Catalog::embedded()?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async move {
        let running = NeoUiServer::new(catalog)
            .serve(rmcp::transport::stdio())
            .await?;
        running.waiting().await?;
        anyhow::Ok(())
    })
}
