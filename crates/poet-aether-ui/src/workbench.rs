//! HyperCanvas shell — structure from `Canvas_Workbench/index.html` and `POET-SPEC-001..023`.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.

use super::chest::ToolChest;
use super::chrome::{ControlBar, Expose, StatusBar, TopMenubar};
#[cfg(target_arch = "wasm32")]
use super::host;
use super::instrument_bay::InstrumentBay;
use super::lexicon_bay::LexiconBay;
use super::qap_space_multi_device_wm::{
    QapSpaceHorizonBar, QapSpaceMultiDeviceManager, WindowTaskbarShelf,
};
use super::radial_menu::{RadialActionRing, RadialState};
use super::stage::CanvasStage;
use super::store::Workbench;
use super::styles::HyperCanvasStyles;
use aether::prelude::*;

#[component]
fn CatalogStudioBay(wb: Signal<Workbench>) -> Element {
    let mut tab = use_signal(|| "catalog");
    rsx! {
        div { class: "catalog-studio-bay-head", role: "tablist", "aria-label": "Catalog peers",
            button {
                r#type: "button",
                class: if tab() == "catalog" { "catalog-studio-bay-tab is-active" } else { "catalog-studio-bay-tab" },
                "aria-selected": "{tab() == \"catalog\"}",
                onclick: move |_| tab.set("catalog"),
                "Catalog · Lexicon"
            }
            button {
                r#type: "button",
                class: if tab() == "instruments" { "catalog-studio-bay-tab is-active" } else { "catalog-studio-bay-tab" },
                "aria-selected": "{tab() == \"instruments\"}",
                onclick: move |_| tab.set("instruments"),
                "Catalog · Instruments"
            }
            button {
                r#type: "button",
                class: if tab() == "wordnet_q42" { "catalog-studio-bay-tab is-active" } else { "catalog-studio-bay-tab" },
                "aria-selected": "{tab() == \"wordnet_q42\"}",
                onclick: move |_| tab.set("wordnet_q42"),
                "WordNet & .q42 Ontology Studio"
            }
            button {
                r#type: "button",
                class: if tab() == "investigation" { "catalog-studio-bay-tab is-active" } else { "catalog-studio-bay-tab" },
                "aria-selected": "{tab() == \"investigation\"}",
                onclick: move |_| tab.set("investigation"),
                "Forensic Investigation & Link-Analysis"
            }
            button {
                r#type: "button",
                class: if tab() == "pdf_printer" { "catalog-studio-bay-tab is-active" } else { "catalog-studio-bay-tab" },
                "aria-selected": "{tab() == \"pdf_printer\"}",
                onclick: move |_| tab.set("pdf_printer"),
                "Verifiable PDF & QECP Dossier Printer"
            }
            button {
                r#type: "button",
                class: if tab() == "synth_modules" { "catalog-studio-bay-tab is-active" } else { "catalog-studio-bay-tab" },
                "aria-selected": "{tab() == \"synth_modules\"}",
                onclick: move |_| tab.set("synth_modules"),
                "Synth Modular Containers & Industry Manifolds (.pcon / .pman)"
            }
            button {
                r#type: "button",
                class: if tab() == "morphisms" { "catalog-studio-bay-tab is-active" } else { "catalog-studio-bay-tab" },
                "aria-selected": "{tab() == \"morphisms\"}",
                onclick: move |_| tab.set("morphisms"),
                "λ Morphisms (1,186)"
            }
            button {
                r#type: "button",
                class: if tab() == "hmc_container" { "catalog-studio-bay-tab is-active" } else { "catalog-studio-bay-tab" },
                "aria-selected": "{tab() == \"hmc_container\"}",
                onclick: move |_| tab.set("hmc_container"),
                "📦 .hmc Container Editor"
            }
            button {
                r#type: "button",
                class: if tab() == "modular_panels" { "catalog-studio-bay-tab is-active" } else { "catalog-studio-bay-tab" },
                "aria-selected": "{tab() == \"modular_panels\"}",
                onclick: move |_| tab.set("modular_panels"),
                "🧩 Modular DCC Panels (20)"
            }
            button {
                r#type: "button",
                class: if tab() == "lookdev_studio" { "catalog-studio-bay-tab is-active" } else { "catalog-studio-bay-tab" },
                "aria-selected": "{tab() == \"lookdev_studio\"}",
                onclick: move |_| tab.set("lookdev_studio"),
                "🎨 Live Look-Dev & Tier Emulator"
            }
            button {
                r#type: "button",
                class: if tab() == "epistemic_diagnostics" { "catalog-studio-bay-tab is-active" } else { "catalog-studio-bay-tab" },
                "aria-selected": "{tab() == \"epistemic_diagnostics\"}",
                onclick: move |_| tab.set("epistemic_diagnostics"),
                "🛡️ M0-M3 Diagnostics & Source Whisper"
            }
        }
        if tab() == "catalog" {
            LexiconBay {}
        } else if tab() == "instruments" {
            InstrumentBay {}
        } else if tab() == "wordnet_q42" {
            super::bodies::ontology::OntologyBody {}
        } else if tab() == "investigation" {
            super::bodies::ontology::ForensicInvestigationStudioBay { wb }
        } else if tab() == "synth_modules" {
            super::synth_modular_containers::SynthModularContainerStudioBay { wb }
        } else if tab() == "morphisms" {
            super::morphism_studio::MorphismStudioBay { wb }
        } else if tab() == "hmc_container" {
            super::hmc_workspace::HmcWorkspaceStudioBay { wb }
        } else if tab() == "modular_panels" {
            super::modular_panel_runtime::ModularPanelGallery { wb }
        } else if tab() == "lookdev_studio" {
            super::lookdev_studio_view::LookDevStudioPanel { wb }
        } else if tab() == "epistemic_diagnostics" {
            super::epistemic_diagnostics_view::AssistiveDiagnosticsPanel { wb }
        } else {
            super::bodies::ontology::VerifiablePdfPrinterStudioBay {}
        }
    }
}

/// Document-level key handling — Delete/Backspace removes the selected
/// wire or container, Escape unwinds menus/armed-wire/selection, and
/// Ctrl+S/O/D drive checkpoint save, .hcf clipboard-open, and duplicate.
/// The bubbling `onkeydown` on #app-root only fires while a focusable
/// child holds focus, so canvas selection needs a real document listener.
#[cfg(target_arch = "wasm32")]
fn install_global_keys(mut wb: Signal<Workbench>, mut radial: Signal<RadialState>) {
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;
    let handler = Closure::wrap(Box::new(move |event: web_sys::KeyboardEvent| {
        let editing = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.active_element())
            .map(|el| {
                matches!(el.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT")
                    || el.get_attribute("contenteditable").as_deref() == Some("true")
            })
            .unwrap_or(false);

        if event.ctrl_key() || event.meta_key() {
            match event.key().as_str() {
                "s" | "S" => {
                    event.prevent_default();
                    host::save_checkpoint(wb);
                }
                "o" | "O" => {
                    event.prevent_default();
                    host::open_hcf_from_clipboard(wb);
                }
                "d" | "D" if !editing => {
                    event.prevent_default();
                    let mut s = wb();
                    match s.duplicate_selected() {
                        Some(id) => s.note(format!("Duplicated → {id}")),
                        None => s.note("Duplicate — select a container first"),
                    }
                    wb.set(s);
                }
                _ => {}
            }
            return;
        }

        match event.key().as_str() {
            "Delete" | "Backspace" if !editing => {
                event.prevent_default();
                let mut s = wb();
                if s.delete_selected() {
                    s.note("Deleted selection");
                }
                wb.set(s);
            }
            "Escape" => {
                let mut s = wb();
                s.menu = None;
                s.wire_source = None;
                s.clear_selection();
                s.expose = false;
                wb.set(s);
                let mut rd = radial();
                rd.visible = false;
                radial.set(rd);
            }
            _ => {}
        }
    }) as Box<dyn FnMut(_)>);
    if let Some(document) = web_sys::window().and_then(|w| w.document()) {
        let _ =
            document.add_event_listener_with_callback("keydown", handler.as_ref().unchecked_ref());
        handler.forget();
    }
}

#[component]
/// Aether `PoetWorkbench` component.
pub fn PoetWorkbench() -> Element {
    let mut wb = use_signal(Workbench::new);
    use_context_provider(|| wb);
    let wm = use_signal(QapSpaceMultiDeviceManager::default);
    use_context_provider(|| wm);
    let hmc = use_signal(super::hmc_workspace::HmcWorkingCopy::sample);
    use_context_provider(|| hmc);
    let lookdev = use_signal(super::lookdev_studio::LookDevState::default);
    use_context_provider(|| lookdev);
    let lens_hospitality = use_signal(super::lens_hospitality::LensHospitalityState::default);
    use_context_provider(|| lens_hospitality);
    let epistemic_diag = use_signal(super::epistemic_diagnostics::EpistemicDiagnosticsState::default);
    use_context_provider(|| epistemic_diag);
    let mut radial = use_signal(RadialState::default);
    #[allow(unused_mut)] // set() only happens under wasm32
    let mut key_listener_started = use_signal(|| false);
    use_effect(move || {
        #[cfg(target_arch = "wasm32")]
        {
            if !key_listener_started() {
                key_listener_started.set(true);
                install_global_keys(wb, radial);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = key_listener_started;
        }
    });

    rsx! {
        HyperCanvasStyles {}
        div {
            id: "app-root",
            onclick: move |_| {
                let mut s = wb();
                if s.menu.is_some() {
                    s.menu = None;
                    wb.set(s);
                }
                let mut rd = radial();
                if rd.visible {
                    rd.visible = false;
                    radial.set(rd);
                }
            },
            oncontextmenu: move |e| {
                e.prevent_default();
                e.stop_propagation();
                let coords = e.data().client_coordinates();
                radial.set(RadialState {
                    visible: true,
                    x: coords.x,
                    y: coords.y,
                });
            },
            onkeydown: move |e| {
                let key = e.data().key().to_string();
                let alt = e.data().modifiers().alt();
                let ctrl = e.data().modifiers().ctrl() || e.data().modifiers().meta();
                if ctrl && key.eq_ignore_ascii_case("d") {
                    let mut s = wb();
                    if let Some(id) = s.duplicate_selected() {
                        s.note(format!("Duplicated → {id}"));
                    }
                    wb.set(s);
                    return;
                }
                if key == "Escape" {
                    let mut s = wb();
                    s.menu = None;
                    s.wire_source = None;
                    s.clear_selection();
                    s.expose = false;
                    wb.set(s);
                    let mut rd = radial();
                    rd.visible = false;
                    radial.set(rd);
                    return;
                }
                if alt {
                    if key.eq_ignore_ascii_case("o") {
                        let mut s = wb();
                        s.expose = !s.expose;
                        wb.set(s);
                    } else if key.eq_ignore_ascii_case("a") {
                        let mut s = wb();
                        s.auto_arrange();
                        wb.set(s);
                    } else if key.eq_ignore_ascii_case("u") {
                        let mut s = wb();
                        s.switch(super::kinds::ManifoldId::Settings);
                        wb.set(s);
                    } else if key.eq_ignore_ascii_case("b") || key.eq_ignore_ascii_case("h") {
                        let mut s = wb();
                        s.switch(super::kinds::ManifoldId::Research);
                        wb.set(s);
                    } else if let Ok(digit) = key.parse::<usize>() {
                        let idx = if digit == 0 { 9 } else { digit - 1 };
                        if let Some(id) = super::kinds::ManifoldId::ALL.get(idx) {
                            let mut s = wb();
                            s.switch(*id);
                            wb.set(s);
                        }
                    }
                }
            },
            TopMenubar { wb }
            QapSpaceHorizonBar { wb, wm }
            ControlBar { wb }
            super::toolchain_deck::ToolchainDeck { wb }
            div { class: "main-workspace",
                div { class: "workspace-row",
                    ToolChest { wb }
                    CanvasStage { wb }
                    aside {
                        class: if wb().sidebar { "tech-sidebar open" } else { "tech-sidebar" },
                        super::telemetry_drawer::TechTelemetryDeck { wb }
                    }
                }
                WindowTaskbarShelf { wb, wm }
                section {
                    class: "catalog-studio-bay",
                    "data-catalog-studio-bay": "1",
                    "aria-label": "Catalog · Lexicon and Instruments",
                    CatalogStudioBay { wb }
                }
            }
            StatusBar { wb }
            super::epistemic_diagnostics_view::SourceWhisperDrawer {}
            Expose { wb }
            RadialActionRing { wb, state: radial }
        }
    }
}
