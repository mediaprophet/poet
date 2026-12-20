//! Menubar, pager, strata, epistemic, 4D ribbon, exposé, status — NLP chrome.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.

use super::engine::{self, DaemonProbe};
use super::host;
use super::kinds::{DimMode, Epistemic, ManifoldId, Strata};
use super::store::Workbench;
use aether::prelude::*;

#[component]
/// Aether `TopMenubar` component.
pub fn TopMenubar(wb: Signal<Workbench>) -> Element {
    let open = wb().menu;
    rsx! {
        header { class: "top-menubar",
            div { class: "menu-items-group",
                span { class: "brand-icon", "🌌" }
                span { style: "font-weight:700;font-size:13px;letter-spacing:0.04em;color:var(--accent-cyan);margin-right:8px;", "POET" }
                Menu { name: "file", label: "File", open, wb,
                    Item { left: "New Manifold Desk (Reset Active)", right: "",
                        action: move |_| {
                            let mut s = wb();
                            let active = s.active;
                            s.switch(active);
                            s.note(format!("Reset {} manifold desk", active.short()));
                            s.menu = None;
                            wb.set(s);
                        } }
                    Item { left: "Open .hcf Desk (clipboard)", right: "Ctrl+O",
                        action: move |_| host::open_hcf_from_clipboard(wb) }
                    Item { left: "Import .hcf Container (from clipboard)", right: "",
                        action: move |_| host::open_hcf_from_clipboard(wb) }
                    Divider {}
                    Item { left: "Save Desk Checkpoint (local)", right: "Ctrl+S",
                        action: move |_| host::save_checkpoint(wb) }
                    Item { left: "Load Desk Checkpoint", right: "",
                        action: move |_| host::load_checkpoint(wb) }
                    Item { left: "Export .hcf (clipboard)", right: "",
                        action: move |_| {
                            let mut s = wb();
                            let (n, m) = (s.nodes.len(), s.wires.len());
                            host::copy_to_clipboard(s.to_hcf_json());
                            s.note(format!("Exported .hcf → clipboard ({n} containers, {m} wires)"));
                            s.menu = None;
                            wb.set(s);
                        } }
                    Item { left: "Export RDF 1.2 Triples (Turtle → clipboard)", right: "",
                        action: move |_| {
                            let mut s = wb();
                            host::copy_to_clipboard(s.to_turtle());
                            s.note("Exported desk as Turtle → clipboard");
                            s.menu = None;
                            wb.set(s);
                        } }
                    Divider {}
                    Item { left: "Project Forensic Investigation Graph onto Canvas", right: "Alt+I",
                        action: move |_| {
                            let mut s = wb();
                            crate::investigation_link_analysis::InvestigationCaseBoard::default()
                                .project_onto_workbench_canvas(&mut s, ManifoldId::Rights);
                            s.menu = None;
                            wb.set(s);
                        } }
                    Item { left: "Print Verifiable Clinical Dossier (%PDF-1.7 + QECP)", right: "Ctrl+P",
                        action: move |_| {
                            let mut s = wb();
                            let board = crate::investigation_link_analysis::InvestigationCaseBoard::default();
                            let pdf = crate::verifiable_pdf_printer::generate_verifiable_pdf_dossier(
                                &board,
                                &[],
                                crate::verifiable_pdf_printer::RecipientReportProfile::ClinicalDoctorAndPsychologist,
                                "did:q42:person:timothy-holborn",
                                "Natural Person Principal",
                            );
                            host::copy_to_clipboard(String::from_utf8_lossy(&pdf.pdf_bytes).to_string());
                            s.note(format!("Printed Verifiable PDF Dossier ({} bytes, sig {}…) → clipboard", pdf.pdf_bytes.len(), &pdf.pades_qecp_master_signature_hex[..12]));
                            s.menu = None;
                            wb.set(s);
                        } }
                    Item { left: "Print Verifiable Human-Rights Legal Brief (%PDF-1.7 + QECP)", right: "",
                        action: move |_| {
                            let mut s = wb();
                            let board = crate::investigation_link_analysis::InvestigationCaseBoard::default();
                            let pdf = crate::verifiable_pdf_printer::generate_verifiable_pdf_dossier(
                                &board,
                                &[],
                                crate::verifiable_pdf_printer::RecipientReportProfile::HumanRightsAndLegalAdvocacy,
                                "did:q42:person:timothy-holborn",
                                "Natural Person Principal",
                            );
                            host::copy_to_clipboard(String::from_utf8_lossy(&pdf.pdf_bytes).to_string());
                            s.note(format!("Printed Human-Rights PDF Brief ({} bytes, sig {}…) → clipboard", pdf.pdf_bytes.len(), &pdf.pades_qecp_master_signature_hex[..12]));
                            s.menu = None;
                            wb.set(s);
                        } }
                    Item { left: "Open .hmc Container Panel on Canvas", right: "",
                        action: move |_| {
                            let mut s = wb();
                            s.spawn_container(super::kinds::ContainerKind::HmcExplorer, "📦 .hmc Container Explorer & Editor");
                            s.menu = None;
                            wb.set(s);
                        } }
                    Item { left: "Open λ Morphism Runner (1,186) on Canvas", right: "",
                        action: move |_| {
                            let mut s = wb();
                            s.spawn_container(super::kinds::ContainerKind::MorphismRunner, "λ Morphism Runner (1,186)");
                            s.menu = None;
                            wb.set(s);
                        } }
                    Item { left: "Export Solid Pod Turtle (.ttl)", right: "",
                        action: move |_| {
                            let mut s = wb();
                            let ttl = s.to_turtle();
                            let fname = format!("{}-solid-pod.ttl", s.active.id());
                            match host::export_text_file(&fname, &ttl) {
                                Ok(dest) => s.note(format!("Exported Solid Pod Turtle → {dest}")),
                                Err(err) => s.note(format!("Turtle export failed: {err}")),
                            }
                            s.menu = None;
                            wb.set(s);
                        } }
                }
                Menu { name: "canvases", label: "Manifolds", open, wb,
                    for (id, hint) in [
                        (ManifoldId::Research, "Alt+1"), (ManifoldId::Media, "Alt+2"), (ManifoldId::Social, "Alt+3"),
                        (ManifoldId::Communications, "Alt+4"), (ManifoldId::Knowledge, "Alt+5"), (ManifoldId::Ontology, ""),
                        (ManifoldId::Projects, "Alt+6"), (ManifoldId::Rights, "Alt+7"), (ManifoldId::Sanctuary, "Alt+8"),
                        (ManifoldId::Health, ""), (ManifoldId::Anatomy, ""), (ManifoldId::Studio, ""),
                        (ManifoldId::Datasets, ""), (ManifoldId::Settings, "Alt+9"), (ManifoldId::Devices, ""),
                        (ManifoldId::Vibe, "Alt+0"),
                    ] {
                        CanvasItem { wb, id, hint }
                    }
                    Divider {}
                    div { class: "dropdown-item",
                        onclick: move |_| { let mut w = wb(); w.auto_arrange(); w.menu = None; wb.set(w); },
                        span { "✨ Auto-Arrange Desktops" }
                        span { class: "shortcut-hint", "Alt+A" }
                    }
                    div { class: "dropdown-item",
                        onclick: move |_| { let mut w = wb(); w.expose = !w.expose; w.menu = None; wb.set(w); },
                        span { "🗂️ Exposé Overview (All Desktops)" }
                        span { class: "shortcut-hint", "Alt+O" }
                    }
                }
                Menu { name: "view", label: "View", open, wb,
                    div { class: "dropdown-item", onclick: move |_| set_dim(wb, DimMode::D2), span { "Page / Flat Canvas (2D)" } }
                    div { class: "dropdown-item", onclick: move |_| set_dim(wb, DimMode::D3), span { "Spatial Lens (Perspective Orbit)" } }
                    div { class: "dropdown-item", onclick: move |_| set_dim(wb, DimMode::D4), span { "4D Spatiotemporal Weave" } }
                }
                Menu { name: "insert", label: "Insert", open, wb,
                    for ind in crate::synth_modular_containers::IndustryDomainProfile::ALL {
                        div {
                            class: "dropdown-item",
                            onclick: move |_| {
                                let mut s = wb();
                                let pman = crate::synth_modular_containers::synthesize_industry_manifold_module(ind);
                                let mut dummy_wm = crate::qap_space_multi_device_wm::QapSpaceMultiDeviceManager::default();
                                crate::synth_modular_containers::mount_manifold_module_onto_workbench(&pman, &mut s, &mut dummy_wm);
                                s.menu = None;
                                wb.set(s);
                            },
                            span { "🧩 Mount {ind.title()} (.pcon / .pman)" }
                        }
                    }
                    Divider {}
                    span { style: "padding:6px 14px;color:var(--text-muted);font-size:11px;", "Or use the 4-way tool chest to place individual containers." }
                }
            }
            div { class: "menu-items-group", style: "display:flex;align-items:center;gap:12px;",
                button {
                    class: "habitat-switch-btn",
                    style: "background:rgba(56,189,248,0.15);border:1px solid rgba(56,189,248,0.35);color:var(--accent-cyan);font-size:11px;font-weight:600;padding:2px 8px;border-radius:6px;cursor:pointer;",
                    title: "Open Settings Manifold",
                    onclick: move |_| {
                        let mut s = wb();
                        s.switch(ManifoldId::Settings);
                        wb.set(s);
                    },
                    "⚙️ Settings"
                }
                NativeDaemonChip {}
                // Ambient Job Indicator
                div {
                    class: "ambient-job-indicator",
                    style: "display:flex;align-items:center;gap:6px;padding:3px 10px;background:rgba(0,200,255,0.08);border:1px solid rgba(0,200,255,0.25);border-radius:12px;font-size:11px;color:var(--accent-cyan);",
                    span { style: "display:inline-block;width:7px;height:7px;border-radius:50%;background:#00E676;box-shadow:0 0 6px #00E676;" }
                    span {
                        {
                            let (m_count, _, _) = crate::morphism_studio::morphism_catalog_stats();
                            if m_count > 0 {
                                format!("Native AssetHost ({m_count} λ) · 42MB Sentinel OK")
                            } else {
                                "Poet WASM · 42MB Sentinel OK".to_string()
                            }
                        }
                    }
                }
                span { style: "font-family:var(--font-mono);font-size:11px;color:var(--text-muted);", "Poet HyperCanvas · vibe-0.1" }
            }
        }
    }
}

#[component]
fn Menu(
    name: &'static str,
    label: &'static str,
    open: Option<&'static str>,
    wb: Signal<Workbench>,
    children: Element,
) -> Element {
    let shown = open == Some(name);
    rsx! {
        button {
            class: if shown { "menu-btn active" } else { "menu-btn" },
            onclick: move |e| {
                e.stop_propagation();
                let mut w = wb();
                w.menu = if w.menu == Some(name) { None } else { Some(name) };
                wb.set(w);
            },
            "{label}"
            if shown {
                div { class: "dropdown-menu show", id: "menu-{name}",
                    {children}
                }
            }
        }
    }
}

#[component]
fn Item(
    left: &'static str,
    right: &'static str,
    action: Option<EventHandler<MouseEvent>>,
    #[props(default)] held: bool,
) -> Element {
    rsx! {
        div {
            class: "dropdown-item",
            style: if held { "opacity:0.5;cursor:default;" } else { "" },
            title: if held { "held / not yet" } else { "" },
            onclick: move |e| {
                if let Some(action) = action {
                    action.call(e);
                }
            },
            span { "{left}" }
            if !right.is_empty() { span { class: "shortcut-hint", "{right}" } }
        }
    }
}

#[component]
fn Divider() -> Element {
    rsx! { div { class: "dropdown-divider" } }
}

#[component]
fn CanvasItem(wb: Signal<Workbench>, id: ManifoldId, hint: &'static str) -> Element {
    rsx! {
        div { class: "dropdown-item",
            onclick: move |_| { let mut w = wb(); w.switch(id); wb.set(w); },
            span { "{id.icon()} {id.title()}" }
            span { class: "shortcut-hint", "{hint}" }
        }
    }
}

fn set_dim(mut wb: Signal<Workbench>, dim: DimMode) {
    let mut w = wb();
    w.dim = dim;
    w.menu = None;
    wb.set(w);
}

#[component]
/// Aether `ControlBar` component.
pub fn ControlBar(wb: Signal<Workbench>) -> Element {
    let w = wb();
    let secs = (w.time_progress.clamp(0.0, 1.0) * 86399.0) as u64;
    let active_clock = format!(
        "{:02}:{:02}:{:02}",
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    );
    rsx! {
        div { class: "canvas-control-bar",
            div { class: "virtual-desktop-pager",
                button { class: "pager-expose-btn",
                    onclick: move |_| { let mut s = wb(); s.expose = !s.expose; wb.set(s); },
                    "🗂️ Overview"
                }
                div { class: "pager-desktops-list",
                    for (i, id) in ManifoldId::ALL.iter().enumerate() {
                        button {
                            class: if w.active == *id { "desktop-tab-btn active" } else { "desktop-tab-btn" },
                            title: "{id.title()}",
                            onclick: move |_| { let mut s = wb(); s.switch(*id); wb.set(s); },
                            span { class: "desktop-num", "{i + 1}" }
                            span { "{id.icon()}" }
                            span { "{id.short()}" }
                        }
                    }
                }
                button {
                    class: "pager-add-btn",
                    title: "Create New Manifold Workspace — held / not yet (manifolds are a fixed vocabulary)",
                    onclick: move |_| {
                        let mut s = wb();
                        s.note("New manifold held — the 10-manifold vocabulary is fixed; extend ManifoldId to add one");
                        wb.set(s);
                    },
                    "+"
                }
                button {
                    class: "pager-tidy-btn",
                    style: "background:rgba(56,189,248,0.12);border:1px solid rgba(56,189,248,0.3);color:var(--accent-cyan);font-size:11px;font-weight:600;padding:2px 8px;border-radius:4px;cursor:pointer;margin-left:4px;",
                    title: "Auto-Arrange Non-Overlapping Layout (Alt+A)",
                    onclick: move |_| {
                        let mut s = wb();
                        s.auto_arrange();
                        wb.set(s);
                    },
                    "✨ Tidy"
                }
            }
            div { class: "canvas-title-box",
                input {
                    class: "canvas-title-input",
                    value: "{w.title}",
                    title: "Desk title — editable",
                    oninput: move |e| {
                        let mut s = wb();
                        s.title = e.value();
                        wb.set(s);
                    },
                }
                span { class: "graph-address-badge", "{w.graph_iri}" }
            }
            super::bodies::ShedConstructSelector { wb }
            div { class: "strata-deck-selector",
                button {
                    class: if w.strata.len() >= 5 { "strata-deck-btn active" } else { "strata-deck-btn" },
                    "data-strata": "all",
                    onclick: move |_| { let mut s = wb(); s.select_all_strata(); wb.set(s); },
                    "All Strata"
                }
                for s in Strata::ALL {
                    button {
                        class: if w.strata_on(s) { "strata-deck-btn active" } else { "strata-deck-btn" },
                        "data-strata": "{s.id()}",
                        onclick: move |_| { let mut st = wb(); st.toggle_strata(s); wb.set(st); },
                        "{s.label()}"
                    }
                }
            }
            div { class: "epistemic-lens-selector",
                for epi in [Epistemic::All, Epistemic::Objective, Epistemic::Subjective, Epistemic::Intersubjective] {
                    button {
                        class: if w.epistemic == epi { "epistemic-btn active" } else { "epistemic-btn" },
                        "data-epistemic": "{epi.id()}",
                        onclick: move |_| { let mut st = wb(); st.epistemic = epi; wb.set(st); },
                        if epi == Epistemic::All { "All Modalities" }
                        else { "{epi.icon()} {epi.id()}" }
                    }
                }
            }
            div { class: "dimension-switch",
                for dim in [DimMode::D2, DimMode::D3, DimMode::D4] {
                    button {
                        class: if w.dim == dim { "dim-btn active" } else { "dim-btn" },
                        onclick: move |_| { let mut st = wb(); st.dim = dim; wb.set(st); },
                        if dim == DimMode::D2 { "2D" }
                        else if dim == DimMode::D3 { "Spatial Lens" }
                        else { "4D Weave" }
                    }
                }
            }
            super::lens_hospitality::PresentationLensSwitcherBar { wb }
            div { class: "datetime-span-ribbon",
                span { class: "datetime-badge", "08-15 00:00" }
                div { class: "time-slider-container",
                    button { class: "play-pause-btn",
                        onclick: move |_| {
                            let mut st = wb();
                            st.playing = !st.playing;
                            st.play_epoch = st.play_epoch.wrapping_add(1);
                            let epoch = st.play_epoch;
                            let active = st.playing;
                            wb.set(st);
                            #[cfg(target_arch = "wasm32")]
                            if active {
                                spawn(async move {
                                    loop {
                                        super::host::sleep_ms(100).await;
                                        let mut s = wb();
                                        if !s.playing || s.play_epoch != epoch {
                                            break;
                                        }
                                        s.time_progress = (s.time_progress + 0.002).min(1.0);
                                        if s.time_progress >= 1.0 {
                                            s.playing = false;
                                        }
                                        wb.set(s);
                                    }
                                });
                            }
                            #[cfg(not(target_arch = "wasm32"))]
                            let _ = (epoch, active);
                        },
                        if w.playing { "⏸" } else { "▶" }
                    }
                    input {
                        r#type: "range", class: "time-slider", min: "0", max: "100",
                        value: "{(w.time_progress * 100.0) as i32}",
                        oninput: move |e| {
                            if let Ok(v) = e.value().parse::<f64>() {
                                let mut st = wb();
                                st.time_progress = v / 100.0;
                                wb.set(st);
                            }
                        },
                    }
                    span { class: "datetime-badge active-time", "{active_clock}" }
                }
                span { class: "datetime-badge", "08-15 23:59" }
            }
            super::telemetry_drawer::A11yPersonaButtonAndModal { wb }
            button { class: "btn",
                style: "background:var(--surface-panel);border:1px solid var(--border-medium);color:var(--text-primary);font-size:11px;padding:4px 8px;border-radius:var(--radius-sm);cursor:pointer;",
                onclick: move |_| { let mut st = wb(); st.sidebar = !st.sidebar; wb.set(st); },
                "⚙️ Telemetry & DAG"
            }
        }
    }
}

#[component]
/// Aether `NativeDaemonChip` component.
pub fn NativeDaemonChip() -> Element {
    let mut probe = use_signal(DaemonProbe::default);
    use_effect(move || {
        spawn(async move {
            if let Ok(next) = engine::daemon_probe().await {
                probe.set(next);
            }
        });
    });
    let p = probe();
    let live = p.reachable;
    let label = if p.label.is_empty() {
        "held / not yet — local daemon 127.0.0.1:4242".to_string()
    } else {
        p.label.clone()
    };
    let title = if live {
        format!(
            "{} · {} · {}",
            label,
            p.engine.clone().unwrap_or_else(|| "qualia-core-db".into()),
            p.version.clone().unwrap_or_else(|| p.honesty.clone())
        )
    } else {
        label.clone()
    };
    let color = if live {
        "var(--accent-emerald)"
    } else {
        "var(--accent-gold, #fbbf24)"
    };
    rsx! {
        button {
            r#type: "button",
            class: "webizen-native-status-badge",
            "data-honesty": if live { "live" } else { "held" },
            "data-daemon-port": "{p.port}",
            "data-daemon-url": "{p.url}",
            style: "display:flex;align-items:center;gap:6px;padding:3px 10px;background:rgba(0,200,255,0.08);border:1px solid rgba(0,200,255,0.25);border-radius:12px;font-size:11px;color:{color};cursor:pointer;",
            title: "{title}",
            onclick: move |_| {
                spawn(async move {
                    if let Ok(next) = engine::daemon_probe().await {
                        probe.set(next);
                    }
                });
            },
            span {
                style: "display:inline-block;width:7px;height:7px;border-radius:50%;background:{color};box-shadow:0 0 6px {color};",
            }
            span { "{label}" }
        }
    }
}

#[component]
/// Aether `StatusBar` component.
pub fn StatusBar(wb: Signal<Workbench>) -> Element {
    let w = wb();
    let node = w.selected.clone().unwrap_or_else(|| "none".into());
    let strata = if w.strata.len() >= 5 {
        "All (5 Levels Active)".into()
    } else {
        w.strata
            .iter()
            .map(|s| s.id())
            .collect::<Vec<_>>()
            .join(", ")
    };
    rsx! {
        footer { class: "bottom-statusbar",
            div { style: "display:flex;gap:16px;align-items:center;flex-wrap:wrap;",
                NativeDaemonChip {}
                super::epistemic_diagnostics_view::CommonsMaturityBadgePill {}
                span { strong { "Graph:" } " " NativeGraphHint {} }
                span { strong { "Active Node:" } " " span { style: "color:var(--accent-cyan);", "{node}" } }
                span { strong { "Strata:" } " " span { style: "color:var(--accent-emerald);", "{strata}" } }
                span { strong { "Epistemic Lens:" } " " span { style: "color:var(--modality-objective);", "{w.epistemic.id()}" } }
                if let Some(note) = &w.status_note {
                    span { style: "color:var(--accent-gold, #fbbf24);", "· {note}" }
                }
            }
            div { style: "display:flex;gap:16px;",
                span { strong { "Identity:" } " did:qualia:timothy_charles_holborn" }
                span { strong { "Fiduciary Gate:" } " " span { style: "color:var(--accent-emerald);", "Level 3 Inalienable Custody" } }
            }
        }
    }
}

#[component]
fn NativeGraphHint() -> Element {
    let mut probe = use_signal(DaemonProbe::default);
    use_effect(move || {
        spawn(async move {
            if let Ok(next) = engine::daemon_probe().await {
                probe.set(next);
            }
        });
    });
    let p = probe();
    if p.reachable {
        let quins = p.graph_quin_count.unwrap_or(0);
        rsx! { span { style: "color:var(--accent-emerald);", "live · {quins} quins" } }
    } else {
        rsx! { span { style: "color:var(--accent-gold, #fbbf24);", "held / not yet" } }
    }
}

#[component]
/// Aether `Expose` component.
pub fn Expose(wb: Signal<Workbench>) -> Element {
    if !wb().expose {
        return rsx! {};
    }
    rsx! {
        div { class: "expose-overview-grid", style: "display:flex;",
            div { class: "expose-header",
                h2 { "🗂️ Manifold Overview" }
                button { class: "pager-expose-btn", onclick: move |_| { let mut s = wb(); s.expose = false; wb.set(s); }, "Close" }
            }
            div { class: "expose-grid",
                for id in ManifoldId::ALL {
                    div {
                        class: if wb().active == id { "expose-card active" } else { "expose-card" },
                        onclick: move |_| { let mut s = wb(); s.switch(id); s.expose = false; wb.set(s); },
                        div { class: "expose-card-header", span { "{id.icon()} {id.short()}" } span { class: "graph-address-badge", "{id.graph_iri()}" } }
                        div { class: "expose-card-preview", p { style: "color:var(--text-secondary);font-size:12px;", "{id.title()}" } }
                    }
                }
            }
        }
    }
}
