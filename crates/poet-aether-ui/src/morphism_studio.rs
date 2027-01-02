//! Native & WASM Morphism Studio — exposes all 1,300 categorical morphisms across
//! 84 categories and 3,900 `NQuin48` ontology triples inside Poet HyperCanvas.
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.

use std::collections::BTreeMap;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::AtomicBool;

use aether::prelude::*;
use serde::{Deserialize, Serialize};
use vibe::Value;

use crate::store::Workbench;

/// Compact summary of a canonical categorical morphism (`f: Domain -> Codomain`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MorphismSummary {
    pub id: String,
    pub category: String,
    pub domain: String,
    pub codomain: String,
    pub summary: String,
    pub arguments: String,
}

/// Summary of one of the 84 mathematical/physical categories in the Hypermedia ontology.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MorphismCategorySummary {
    pub id: String,
    pub object_space: String,
    pub count: usize,
}

/// Deterministic invocation receipt from Poet's live `AssetHost` bridge.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MorphismInvokeOutcome {
    pub ok: bool,
    pub canonical_id: String,
    pub output_json: String,
    pub diagnostic: Option<String>,
}

/// Returns `(morphism_count, category_count, ontology_nquin_count)` (`(1300, 84, 3900)`).
pub fn morphism_catalog_stats() -> (usize, usize, usize) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        (
            asset_production_vibe::ontology::MORPHISMS.len(),
            asset_production_vibe::ontology::CATEGORIES.len(),
            asset_production_vibe::ontology::ONTOLOGY_NQUINS.len(),
        )
    }
    #[cfg(target_arch = "wasm32")]
    {
        (1300, 84, 3900)
    }
}

/// Lists all 84 canonical categories with their admitted morphism counts.
pub fn list_morphism_categories() -> Vec<MorphismCategorySummary> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        asset_production_vibe::ontology::CATEGORIES
            .iter()
            .map(|c| {
                let count = asset_production_vibe::ontology::MORPHISMS
                    .iter()
                    .filter(|m| m.category == c.id)
                    .count();
                MorphismCategorySummary {
                    id: c.id.to_string(),
                    object_space: c.object_space.to_string(),
                    count,
                }
            })
            .collect()
    }
    #[cfg(target_arch = "wasm32")]
    {
        Vec::new()
    }
}

/// Searches the 1,300-morphism catalog by optional category and substring query.
pub fn search_morphisms(
    category: Option<&str>,
    query: &str,
    limit: usize,
) -> Vec<MorphismSummary> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let q = query.trim().to_ascii_lowercase();
        let cap = limit.max(1);
        asset_production_vibe::ontology::MORPHISMS
            .iter()
            .filter(|m| category.map_or(true, |c| c.is_empty() || m.category == c))
            .filter(|m| {
                q.is_empty()
                    || m.id.to_ascii_lowercase().contains(&q)
                    || m.summary.to_ascii_lowercase().contains(&q)
                    || m.category.to_ascii_lowercase().contains(&q)
                    || m.aliases.iter().any(|a| a.to_ascii_lowercase().contains(&q))
            })
            .take(cap)
            .map(|m| MorphismSummary {
                id: m.id.to_string(),
                category: m.category.to_string(),
                domain: m.domain.to_string(),
                codomain: m.codomain.to_string(),
                summary: m.summary.to_string(),
                arguments: m.arguments.to_string(),
            })
            .collect()
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (category, query, limit);
        Vec::new()
    }
}

fn json_to_vibe(v: &serde_json::Value) -> Value {
    match v {
        serde_json::Value::Null => Value::Null,
        serde_json::Value::Bool(b) => Value::Bool(*b),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Value::I64(i)
            } else if let Some(u) = n.as_u64() {
                Value::U64(u)
            } else {
                Value::F64(n.as_f64().unwrap_or(0.0))
            }
        }
        serde_json::Value::String(s) => Value::String(s.clone()),
        serde_json::Value::Array(items) => Value::List(items.iter().map(json_to_vibe).collect()),
        serde_json::Value::Object(map) => {
            let mut rec = BTreeMap::new();
            for (k, val) in map {
                rec.insert(k.clone(), json_to_vibe(val));
            }
            Value::Record(rec)
        }
    }
}

fn vibe_to_json(v: &Value) -> serde_json::Value {
    match v {
        Value::Null => serde_json::Value::Null,
        Value::Bool(b) => serde_json::Value::Bool(*b),
        Value::I64(i) => serde_json::json!(*i),
        Value::U64(u) => serde_json::json!(*u),
        Value::F64(f) => serde_json::json!(*f),
        Value::String(s) | Value::Iri(s) | Value::Blank(s) | Value::Var(s) => {
            serde_json::Value::String(s.clone())
        }
        Value::Prefixed(pair) => {
            let (p, l) = pair.as_ref();
            serde_json::Value::String(format!("{p}:{l}"))
        }
        Value::List(items) => serde_json::Value::Array(items.iter().map(vibe_to_json).collect()),
        Value::Record(map) => {
            let mut obj = serde_json::Map::new();
            for (k, val) in map {
                obj.insert(k.clone(), vibe_to_json(val));
            }
            serde_json::Value::Object(obj)
        }
        _ => serde_json::Value::String(format!("{v:?}")),
    }
}

/// Executes a canonical or aliased morphism against a bounded native `AssetHost` using JSON args.
pub fn invoke_morphism_json(id: &str, args_json: &str) -> MorphismInvokeOutcome {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let canonical = asset_production_vibe::ontology::canonical_morphism_id(id)
            .unwrap_or(id)
            .to_string();
        let parsed: serde_json::Value = match serde_json::from_str(args_json) {
            Ok(v) => v,
            Err(e) => {
                return MorphismInvokeOutcome {
                    ok: false,
                    canonical_id: canonical,
                    output_json: "null".into(),
                    diagnostic: Some(format!("Invalid JSON arguments: {e}")),
                };
            }
        };
        let vibe_args = json_to_vibe(&parsed);
        let limits = asset_production_vibe::ToolLimits::default();
        let cancel = AtomicBool::new(false);
        let mut host = asset_production_vibe::AssetHost {
            workspace: asset_production_vibe::AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };
        match host.invoke(&canonical, &vibe_args) {
            Ok(val) => MorphismInvokeOutcome {
                ok: true,
                canonical_id: canonical,
                output_json: serde_json::to_string(&vibe_to_json(&val))
                    .unwrap_or_else(|_| "{}".into()),
                diagnostic: None,
            },
            Err(err) => MorphismInvokeOutcome {
                ok: false,
                canonical_id: canonical,
                output_json: "null".into(),
                diagnostic: Some(err),
            },
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = args_json;
        MorphismInvokeOutcome {
            ok: false,
            canonical_id: id.to_string(),
            output_json: "null".into(),
            diagnostic: Some("Native AssetHost required for morphism execution".into()),
        }
    }
}

#[component]
/// Interactive Morphism Studio panel inside Poet HyperCanvas.
pub fn MorphismStudioBay(wb: Signal<Workbench>) -> Element {
    let mut query = use_signal(|| "chronicle".to_string());
    let mut selected_id = use_signal(|| {
        "hypermedia.chronicle.compile_script_breakdown_storyboard_and_animatic".to_string()
    });
    let mut args_text =
        use_signal(|| r#"{"scene_count":12,"panel_count":96,"total_duration_s":180.0}"#.to_string());
    let mut last_output = use_signal(String::new);

    let (m_count, c_count, q_count) = morphism_catalog_stats();
    let hits = search_morphisms(None, &query(), 16);

    rsx! {
        div { style: "padding:10px;display:grid;gap:8px;font-size:12px;",
            div { style: "display:flex;justify-content:space-between;align-items:center;",
                strong { style: "color:var(--accent-cyan);", "Morphism Studio ({m_count} Morphisms / {c_count} Categories / {q_count} NQuin48)" }
            }
            input {
                value: "{query}",
                placeholder: "Filter 1,300 categorical morphisms...",
                style: "padding:6px 8px;border-radius:6px;border:1px solid rgba(255,255,255,0.12);background:rgba(0,0,0,0.35);color:inherit;",
                oninput: move |ev| query.set(ev.value()),
            }
            div { style: "max-height:140px;overflow-y:auto;display:grid;gap:4px;",
                for item in hits {
                    {
                        let id_click = item.id.clone();
                        rsx! {
                            button {
                                key: "{item.id}",
                                r#type: "button",
                                style: "text-align:left;padding:5px 8px;border-radius:5px;border:1px solid rgba(255,255,255,0.08);background:rgba(255,255,255,0.03);color:inherit;cursor:pointer;",
                                onclick: move |_| selected_id.set(id_click.clone()),
                                div { style: "font-family:monospace;font-size:11px;color:var(--accent-emerald);", "{item.id}" }
                                div { style: "font-size:11px;color:var(--text-secondary);", "{item.summary}" }
                            }
                        }
                    }
                }
            }
            div { style: "display:grid;gap:4px;",
                div { style: "font-family:monospace;font-size:11px;", "Target: {selected_id}" }
                textarea {
                    value: "{args_text}",
                    rows: "3",
                    style: "font-family:monospace;font-size:11px;padding:6px;border-radius:6px;background:rgba(0,0,0,0.4);color:inherit;border:1px solid rgba(255,255,255,0.12);",
                    oninput: move |ev| args_text.set(ev.value()),
                }
                button {
                    r#type: "button",
                    style: "padding:6px 10px;border-radius:6px;border:1px solid var(--accent-cyan);background:rgba(6,182,212,0.16);color:inherit;cursor:pointer;",
                    onclick: move |_| {
                        let res = invoke_morphism_json(&selected_id(), &args_text());
                        let mut w = wb();
                        if res.ok {
                            w.note(format!("Executed {}", res.canonical_id));
                            last_output.set(res.output_json);
                        } else {
                            let diag = res.diagnostic.unwrap_or_else(|| "Execution failed".into());
                            w.note(format!("Morphism failed: {diag}"));
                            last_output.set(diag);
                        }
                        wb.set(w);
                    },
                    "Invoke Morphism via Native AssetHost"
                }
            }
            if !last_output().is_empty() {
                pre { style: "margin:0;padding:8px;border-radius:6px;background:rgba(0,0,0,0.45);font-size:11px;overflow-x:auto;",
                    "{last_output}"
                }
            }
        }
    }
}
