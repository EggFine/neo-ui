// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The built server, spawned as a client starts it and spoken to through
//! the official SDK's client over stdio: the handshake, every tool once, the
//! resources. Once with the `initialize` handshake most clients use today,
//! once with the stateless `server/discover` of MCP 2026-07-28.

use rmcp::model::{
    CallToolRequestParams, CallToolResult, ProtocolVersion, ReadResourceRequestParams,
    ResourceContents,
};
use rmcp::service::RunningService;
use rmcp::transport::TokioChildProcess;
use rmcp::{ClientLifecycleMode, ClientServiceExt as _, RoleClient, ServiceExt as _};
use serde_json::{Map, Value, json};
use tokio::process::Command;

const TOOLS: [&str; 7] = [
    "get_component",
    "get_example",
    "get_guide",
    "get_migration",
    "get_theme_tokens",
    "list_components",
    "search",
];

fn server() -> TokioChildProcess {
    let mut command = Command::new(env!("CARGO_BIN_EXE_neo-ui-mcp"));
    command.arg("serve");
    TokioChildProcess::new(command).expect("spawn neo-ui-mcp")
}

fn text_of(result: &CallToolResult) -> String {
    result
        .content
        .iter()
        .filter_map(|content| content.as_text().map(|text| text.text.clone()))
        .collect::<Vec<_>>()
        .join("\n")
}

async fn call(client: &RunningService<RoleClient, ()>, tool: &str, arguments: Value) -> String {
    let arguments: Map<String, Value> = match arguments {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    let result = client
        .call_tool(CallToolRequestParams::new(tool.to_string()).with_arguments(arguments))
        .await
        .unwrap_or_else(|err| panic!("{tool}: {err}"));
    assert_ne!(
        result.is_error,
        Some(true),
        "{tool} failed: {}",
        text_of(&result)
    );
    text_of(&result)
}

async fn read(client: &RunningService<RoleClient, ()>, uri: &str) -> String {
    let result = client
        .read_resource(ReadResourceRequestParams::new(uri))
        .await
        .unwrap_or_else(|err| panic!("{uri}: {err}"));
    result
        .contents
        .iter()
        .map(|contents| match contents {
            ResourceContents::TextResourceContents {
                text, mime_type, ..
            } => {
                assert_eq!(mime_type.as_deref(), Some("text/markdown"));
                text.clone()
            }
            _ => panic!("{uri} is not text"),
        })
        .collect()
}

/// Every tool and resource, through one client.
async fn exercise(client: &RunningService<RoleClient, ()>) {
    let mut names: Vec<String> = client
        .list_all_tools()
        .await
        .expect("tools/list")
        .into_iter()
        .map(|tool| {
            let annotations = tool.annotations.clone().expect("annotations");
            assert_eq!(
                annotations.read_only_hint,
                Some(true),
                "{} is read-only",
                tool.name
            );
            tool.name.to_string()
        })
        .collect();
    names.sort();
    assert_eq!(names, TOOLS);

    let listed = call(
        client,
        "list_components",
        json!({ "kind": "element", "module": "neo_ui" }),
    )
    .await;
    assert!(listed.contains("`neo_ui::Button` (element)"), "{listed}");
    assert!(!listed.contains("(fn)"), "only elements: {listed}");

    let button = call(client, "get_component", json!({ "name": "Button" })).await;
    assert!(button.starts_with("# `neo_ui::Button`"), "{button}");
    for part in [
        "## Constructors",
        "## Builder methods",
        "## Callbacks",
        "on_click",
        "button_click",
    ] {
        assert!(button.contains(part), "{part} in {button}");
    }
    let method = call(client, "get_component", json!({ "name": "Button::label" })).await;
    assert!(method.contains("pub fn label"), "{method}");
    assert!(!method.contains("\n\n\n"), "no empty paragraph: {method}");

    let example = call(client, "get_example", json!({ "id": "button_click" })).await;
    assert!(example.contains("cx.listener"), "{example}");
    assert!(
        example.contains("use gpui_kit::*;"),
        "the page's imports: {example}"
    );
    // `null` reads as left out.
    let by_component = call(
        client,
        "get_example",
        json!({ "id": null, "component": "neo_ui::Switch" }),
    )
    .await;
    assert!(by_component.contains("switch_basic"), "{by_component}");

    let found = call(
        client,
        "search",
        json!({ "query": "dropdown menu", "limit": 5 }),
    )
    .await;
    assert!(found.contains("DropdownMenu"), "{found}");

    let tokens = call(client, "get_theme_tokens", json!({ "group": "sizes" })).await;
    assert!(tokens.contains("`CONTROL`"), "{tokens}");
    assert!(!tokens.contains("## durations"), "one group: {tokens}");

    let guide = call(client, "get_guide", json!({ "topic": "getting-started" })).await;
    assert!(guide.contains("gpui_kit::application()"), "{guide}");
    let topics = call(client, "get_guide", json!({})).await;
    assert!(topics.contains("`common-mistakes`"), "{topics}");

    let migration = call(client, "get_migration", json!({})).await;
    assert!(migration.contains("Select::new"), "{migration}");

    let resources = client.list_all_resources().await.expect("resources/list");
    let uris: Vec<&str> = resources
        .iter()
        .map(|resource| resource.uri.as_str())
        .collect();
    for uri in [
        "neo-ui://components",
        "neo-ui://tokens",
        "neo-ui://migration",
        "neo-ui://guide/patterns",
    ] {
        assert!(uris.contains(&uri), "{uri} in {uris:?}");
    }
    let templates = client
        .list_all_resource_templates()
        .await
        .expect("resources/templates/list");
    assert!(
        templates
            .iter()
            .any(|template| template.uri_template == "neo-ui://component/{name}")
    );

    assert!(
        read(client, "neo-ui://guide/patterns")
            .await
            .starts_with("# Patterns")
    );
    assert!(
        read(client, "neo-ui://component/neo_ui::Switch")
            .await
            .starts_with("# `neo_ui::Switch`")
    );
    assert!(
        read(client, "neo-ui://example/switch_basic")
            .await
            .contains("Switch::new")
    );
    let missing = client
        .read_resource(ReadResourceRequestParams::new("neo-ui://nothing"))
        .await;
    assert!(missing.is_err(), "an unknown address is an error");
}

#[tokio::test]
async fn the_server_answers_over_the_initialize_handshake() {
    let client = ().serve(server()).await.expect("initialize");
    let info = client.peer_info().expect("the server's info");
    assert_eq!(
        info.server_info.as_ref().map(|server| server.name.as_str()),
        Some("neo-ui-mcp")
    );
    assert_eq!(
        info.protocol_version,
        ProtocolVersion::LATEST_WITH_INITIALIZE
    );
    assert!(
        info.instructions
            .as_deref()
            .is_some_and(|text| text.contains("get_component"))
    );
    exercise(&client).await;
    client.cancel().await.expect("close");
}

#[tokio::test]
async fn the_server_answers_over_server_discover() {
    let client = ()
        .serve_with_lifecycle(
            server(),
            ClientLifecycleMode::Discover {
                preferred_versions: vec![ProtocolVersion::V_2026_07_28],
            },
        )
        .await
        .expect("server/discover");
    let info = client.peer_info().expect("the server's info");
    assert_eq!(info.protocol_version, ProtocolVersion::V_2026_07_28);
    exercise(&client).await;
    client.cancel().await.expect("close");
}
