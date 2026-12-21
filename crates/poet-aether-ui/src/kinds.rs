//! HyperCanvas vocabulary from `C:\Projects\NLP\Canvas_Workbench` and `POET-SPEC-001..023`.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ManifoldId {
    Research,
    Social,
    Knowledge,
    Ontology,
    Projects,
    Rights,
    Sanctuary,
    Health,
    Anatomy,
    Media,
    Studio,
    Datasets,
    Communications,
    Settings,
    Devices,
    Vibe,
}

impl ManifoldId {
    pub const ALL: [Self; 16] = [
        Self::Research,
        Self::Media,
        Self::Social,
        Self::Communications,
        Self::Knowledge,
        Self::Ontology,
        Self::Projects,
        Self::Rights,
        Self::Sanctuary,
        Self::Health,
        Self::Anatomy,
        Self::Studio,
        Self::Datasets,
        Self::Settings,
        Self::Devices,
        Self::Vibe,
    ];

    /// Identifier.
    pub fn id(self) -> &'static str {
        match self {
            Self::Research => "manifold-research-01",
            Self::Social => "manifold-social-01",
            Self::Knowledge => "manifold-knowledge-01",
            Self::Ontology => "manifold-ontology-01",
            Self::Projects => "manifold-projects-01",
            Self::Rights => "manifold-rights-01",
            Self::Sanctuary => "manifold-sanctuary-01",
            Self::Health => "manifold-health-01",
            Self::Anatomy => "manifold-anatomy-01",
            Self::Media => "manifold-media-01",
            Self::Studio => "manifold-studio-01",
            Self::Datasets => "manifold-datasets-01",
            Self::Communications => "manifold-communications-01",
            Self::Settings => "manifold-settings-01",
            Self::Devices => "manifold-devices-01",
            Self::Vibe => "manifold-vibe-01",
        }
    }

    /// Title.
    pub fn title(self) -> &'static str {
        match self {
            Self::Research => "Research & Epistemological Mindware",
            Self::Social => "Social ERP & Multi-Agent Collaboration",
            Self::Knowledge => "Knowledge Graphs & Ontological Mindware",
            Self::Ontology => "Ontology, WordNet 3.1 & .q42 Studio",
            Self::Projects => "Projects & Agile Delivery Workspace",
            Self::Rights => "Rights, Consent & Legal Engineering",
            Self::Sanctuary => "Sanctuary Mode & Private Intimacy Vault",
            Self::Health => "Health, Clinical Risk & Wellfair",
            Self::Anatomy => "Anatomical Topology & Living-World Atlas",
            Self::Media => "Media Production & Spatial Place-Synthesis Studio",
            Self::Studio => "Hypermedia 1,186-Morphism & Chronicle (.hmc) Studio",
            Self::Datasets => "Datasets, Tensors & Tabular Cubes",
            Self::Communications => "Inalienable Communications & Domain Mail",
            Self::Settings => "System Governance & Sentinel Watchdog",
            Self::Devices => "Devices, Sensors & Multi-Device Mesh",
            Self::Vibe => "VibeScript & Live Reactive Canvas",
        }
    }

    /// Short descriptor.
    pub fn short(self) -> &'static str {
        match self {
            Self::Research => "Research",
            Self::Social => "Social",
            Self::Knowledge => "Knowledge",
            Self::Ontology => "Ontology",
            Self::Projects => "Projects",
            Self::Rights => "Rights",
            Self::Sanctuary => "Sanctuary",
            Self::Health => "Health",
            Self::Anatomy => "Anatomy",
            Self::Media => "Media",
            Self::Studio => "Studio",
            Self::Datasets => "Datasets",
            Self::Communications => "Mail",
            Self::Settings => "Settings",
            Self::Devices => "Devices",
            Self::Vibe => "Vibe",
        }
    }

    /// Icon.
    pub fn icon(self) -> &'static str {
        match self {
            Self::Research => "🔬",
            Self::Social => "👥",
            Self::Knowledge => "📚",
            Self::Ontology => "🕸️",
            Self::Projects => "📋",
            Self::Rights => "⚖️",
            Self::Sanctuary => "🛡️",
            Self::Health => "🩺",
            Self::Anatomy => "🫀",
            Self::Media => "🎨",
            Self::Studio => "🎬",
            Self::Datasets => "📊",
            Self::Communications => "✉️",
            Self::Settings => "⚙️",
            Self::Devices => "📱",
            Self::Vibe => "⚡",
        }
    }

    /// Blurb.
    pub fn blurb(self) -> &'static str {
        match self {
            Self::Research => {
                "Hypermedia document synthesis, ontology graphs, and clinical calculators."
            }
            Self::Social => "Cooperative ERP, Workstream A deliverable cards, and voting ballots.",
            Self::Knowledge => "W3C Solid Pods, RDF-Star knowledge graphs, and SHACL validation.",
            Self::Ontology => "WordNet 3.1, OWL/N3/SHACL authoring, and .q42 binary vault compilation.",
            Self::Projects => {
                "Gantt timeline, agile sprint board, milestone dashboard, and wiki pages."
            }
            Self::Rights => {
                "Fiduciary L3 custody, Hohfeldian legal position visualizer, consent ledger."
            }
            Self::Sanctuary => "Zero-telemetry cryptographic vault, local-only offline storage.",
            Self::Health => "Clinical risk scores, comorbidity analysis, DICOM/HU windows, and Wellfair.",
            Self::Anatomy => "Cavity SDF containment, radial tissue depth, entheses, and anatomical Characterized Forms.",
            Self::Media => {
                "CCF anatomical Characterized Forms, EnCodec P64 audio streams, and Place-Synthesis."
            }
            Self::Studio => "Full 1,186-morphism Hypermedia Studio, Chronicle (.hmc) editor, and Spatial Lens preview.",
            Self::Datasets => "Structured datasets, reactive tensors, QUDT metrology, and tabular cubes.",
            Self::Communications => {
                "Domain-first inalienable email, CML composer, and WebID publishing."
            }
            Self::Settings => "42MB Sentinel watchdog, local GGUF models, and P2P SDN swarms.",
            Self::Devices => "Local & paired devices, sensors, WebRTC swarm, and QapSpace horizons.",
            Self::Vibe => "Interactive live VibeScript runtime evaluating reactive visual cells.",
        }
    }

    /// Graph IRI.
    pub fn graph_iri(self) -> &'static str {
        match self {
            Self::Research => "graph:manifold:research_epistemology_01",
            Self::Social => "graph:manifold:social_governance_01",
            Self::Knowledge => "graph:manifold:knowledge_graphs_01",
            Self::Ontology => "graph:manifold:ontology_q42_01",
            Self::Projects => "graph:manifold:projects_agile_01",
            Self::Rights => "graph:manifold:rights_consent_01",
            Self::Sanctuary => "graph:manifold:sanctuary_vault_01",
            Self::Health => "graph:manifold:health_clinical_01",
            Self::Anatomy => "graph:manifold:anatomy_topology_01",
            Self::Media => "graph:manifold:media_production_01",
            Self::Studio => "graph:manifold:studio_hypermedia_01",
            Self::Datasets => "graph:manifold:datasets_tensors_01",
            Self::Communications => "graph:manifold:domain_communications_01",
            Self::Settings => "graph:manifold:system_settings_01",
            Self::Devices => "graph:manifold:devices_mesh_01",
            Self::Vibe => "graph:manifold:vibe_reactive_01",
        }
    }

    /// Default dimension mode.
    pub fn default_dim(self) -> DimMode {
        match self {
            Self::Media | Self::Knowledge | Self::Anatomy | Self::Studio => DimMode::D3,
            Self::Vibe => DimMode::D4,
            _ => DimMode::D2,
        }
    }

    /// Default toolboxes.
    pub fn default_toolboxes(self) -> &'static [ToolboxId] {
        match self {
            Self::Research => &[
                ToolboxId::Epistemic,
                ToolboxId::Office,
                ToolboxId::Spatial,
                ToolboxId::Health,
                ToolboxId::Scientific,
            ],
            Self::Social => &[
                ToolboxId::Erp,
                ToolboxId::Communication,
                ToolboxId::Rights,
                ToolboxId::Sdn,
            ],
            Self::Knowledge | Self::Ontology => &[
                ToolboxId::Office,
                ToolboxId::Epistemic,
                ToolboxId::Spatial,
                ToolboxId::Rights,
            ],
            Self::Projects => &[ToolboxId::Erp, ToolboxId::Office, ToolboxId::Communication],
            Self::Rights => &[ToolboxId::Rights, ToolboxId::Epistemic, ToolboxId::Erp],
            Self::Sanctuary => &[ToolboxId::Rights, ToolboxId::Office, ToolboxId::Sdn],
            Self::Health | Self::Anatomy => &[
                ToolboxId::Health,
                ToolboxId::Scientific,
                ToolboxId::Spatial,
                ToolboxId::Office,
            ],
            Self::Media | Self::Studio => &[
                ToolboxId::Image,
                ToolboxId::Spatial,
                ToolboxId::Audio,
                ToolboxId::Code,
                ToolboxId::Ai,
            ],
            Self::Datasets => &[ToolboxId::Sheet, ToolboxId::Scientific, ToolboxId::Code],
            Self::Communications => &[
                ToolboxId::Mail,
                ToolboxId::Office,
                ToolboxId::Communication,
                ToolboxId::Rights,
            ],
            Self::Settings | Self::Devices => &[
                ToolboxId::Rights,
                ToolboxId::Code,
                ToolboxId::Sdn,
                ToolboxId::Ai,
            ],
            Self::Vibe => &[
                ToolboxId::Code,
                ToolboxId::Ai,
                ToolboxId::Spatial,
                ToolboxId::Office,
            ],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContainerKind {
    Subcanvas,
    Social,
    WebRtc,
    Health,
    Webview,
    Map,
    Doc,
    Ontology,
    Code,
    Sheet,
    Portal,
    Media,
    Mesh3d,
    Mail,
    Chora,
    ErpKanban,
    GitForge,
    SolidHub,
    Economics,
    JobCenter,
    Bookmarks,
    Shaders,
    Codecs,
    Domains,
    Deck,
    Pdf,
    Vector,
    SemanticInstrument,
    MorphismRunner,
    HmcExplorer,
    Anatomy,
    Studio,
    Datasets,
    Devices,
    PhotoLayers,
    VideoTimeline,
    AudioMixer,
    SceneOutliner,
    ModularPanel,
    InfosphereStudio,
}

impl ContainerKind {
    /// Identifier.
    pub fn id(self) -> &'static str {
        match self {
            Self::Subcanvas => "subcanvas",
            Self::Social => "social",
            Self::WebRtc => "webrtc",
            Self::Health => "health",
            Self::Webview => "webview",
            Self::Map => "map",
            Self::Doc => "doc",
            Self::Ontology => "ontology",
            Self::Code => "code",
            Self::Sheet => "sheet",
            Self::Portal => "portal",
            Self::Media => "media",
            Self::Mesh3d => "3d",
            Self::Mail => "mail",
            Self::Chora => "chora",
            Self::ErpKanban => "kanban",
            Self::GitForge => "git",
            Self::SolidHub => "solid",
            Self::Economics => "economics",
            Self::JobCenter => "jobs",
            Self::Bookmarks => "bookmarks",
            Self::Shaders => "shaders",
            Self::Codecs => "codecs",
            Self::Domains => "domains",
            Self::Deck => "deck",
            Self::Pdf => "pdf",
            Self::Vector => "vector",
            Self::SemanticInstrument => "instrument",
            Self::MorphismRunner => "morphisms",
            Self::HmcExplorer => "hmc",
            Self::Anatomy => "anatomy",
            Self::Studio => "studio",
            Self::Datasets => "datasets",
            Self::Devices => "devices",
            Self::PhotoLayers => "photo_layers",
            Self::VideoTimeline => "video_timeline",
            Self::AudioMixer => "audio_mixer",
            Self::SceneOutliner => "scene_outliner",
            Self::ModularPanel => "modular_panel",
            Self::InfosphereStudio => "infosphere_studio",
        }
    }

    /// Parse an `id()` string back into a kind — `.hcf` checkpoint restore.
    pub fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "subcanvas" => Self::Subcanvas,
            "social" => Self::Social,
            "webrtc" => Self::WebRtc,
            "health" => Self::Health,
            "webview" => Self::Webview,
            "map" => Self::Map,
            "doc" => Self::Doc,
            "ontology" => Self::Ontology,
            "code" => Self::Code,
            "sheet" => Self::Sheet,
            "portal" => Self::Portal,
            "media" => Self::Media,
            "3d" => Self::Mesh3d,
            "mail" => Self::Mail,
            "chora" => Self::Chora,
            "kanban" => Self::ErpKanban,
            "git" => Self::GitForge,
            "solid" => Self::SolidHub,
            "economics" => Self::Economics,
            "jobs" => Self::JobCenter,
            "bookmarks" => Self::Bookmarks,
            "shaders" => Self::Shaders,
            "codecs" => Self::Codecs,
            "domains" => Self::Domains,
            "deck" => Self::Deck,
            "pdf" => Self::Pdf,
            "vector" => Self::Vector,
            "instrument" => Self::SemanticInstrument,
            "morphisms" => Self::MorphismRunner,
            "hmc" => Self::HmcExplorer,
            "anatomy" => Self::Anatomy,
            "studio" => Self::Studio,
            "datasets" => Self::Datasets,
            "devices" => Self::Devices,
            "photo_layers" => Self::PhotoLayers,
            "video_timeline" => Self::VideoTimeline,
            "audio_mixer" => Self::AudioMixer,
            "scene_outliner" => Self::SceneOutliner,
            "modular_panel" => Self::ModularPanel,
            "infosphere_studio" => Self::InfosphereStudio,
            _ => return None,
        })
    }

    /// Title.
    pub fn title(self) -> &'static str {
        match self {
            Self::Subcanvas => "Sub-manifold",
            Self::Social => "Social graph",
            Self::WebRtc => "WebRTC",
            Self::Health => "Health & Clinical",
            Self::Webview => "Webview",
            Self::Map => "Map & GIS",
            Self::Doc => "HyperDoc",
            Self::Ontology => "Ontology",
            Self::Code => "VibeScript IDE",
            Self::Sheet => "Spreadsheet",
            Self::Portal => "Portal",
            Self::Media => "Media Studio",
            Self::Mesh3d => "Anatomical Characterized Form",
            Self::Mail => "Inalienable Mail",
            Self::Chora => "Chora Dialectical",
            Self::ErpKanban => "Cooperative Kanban",
            Self::GitForge => "Distributed Git",
            Self::SolidHub => "W3C Solid Hub",
            Self::Economics => "Cooperative Economics",
            Self::JobCenter => "Job Centre",
            Self::Bookmarks => "Meaning Shelf",
            Self::Shaders => "WGSL Forge",
            Self::Codecs => "Media Codecs",
            Self::Domains => "Domain Presence",
            Self::Deck => "Slide Deck Studio",
            Self::Pdf => "PDF Preflight & Sign Studio",
            Self::Vector => "Vector & RAW Develop Studio",
            Self::SemanticInstrument => "Semantic Instrument Studio",
            Self::MorphismRunner => "λ Morphism Runner (1,186)",
            Self::HmcExplorer => "📦 Chronicle (.hmc) Explorer",
            Self::Anatomy => "🫀 Anatomy & Tissue Topology",
            Self::Studio => "🎬 Hypermedia Place-Synthesis Studio",
            Self::Datasets => "📊 Datasets & Tensor Cubes",
            Self::Devices => "📱 Devices & Multi-Device Mesh",
            Self::PhotoLayers => "🎨 Photo, Layers & Color Grading",
            Self::VideoTimeline => "🎞️ NLE Weave Timeline & Transport",
            Self::AudioMixer => "🎚️ Audio Mixer & Spatial HOA",
            Self::SceneOutliner => "🧊 Characterized Place Outliner & MAT5",
            Self::ModularPanel => "🧩 Modular .pcon Panel",
            Self::InfosphereStudio => "🌐 Infosphere Studio (v1.9)",
        }
    }

    /// Honesty label.
    pub fn honesty(self) -> &'static str {
        match self {
            Self::Code
            | Self::Doc
            | Self::Sheet
            | Self::Map
            | Self::Media
            | Self::Social
            | Self::Health
            | Self::Ontology
            | Self::Mail
            | Self::ErpKanban
            | Self::GitForge
            | Self::SolidHub
            | Self::Economics
            | Self::JobCenter
            | Self::Bookmarks
            | Self::Shaders
            | Self::Codecs
            | Self::Domains
            | Self::Deck
            | Self::Pdf
            | Self::Vector
            | Self::SemanticInstrument
            | Self::MorphismRunner
            | Self::HmcExplorer
            | Self::Anatomy
            | Self::Studio
            | Self::Datasets
            | Self::Devices
            | Self::PhotoLayers
            | Self::VideoTimeline
            | Self::AudioMixer
            | Self::SceneOutliner
            | Self::ModularPanel
            | Self::InfosphereStudio => "live",
            Self::Subcanvas | Self::Chora => "partial",
            Self::WebRtc | Self::Webview | Self::Portal | Self::Mesh3d => "present",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToolboxId {
    Epistemic,
    Office,
    Image,
    Sheet,
    Spatial,
    Audio,
    Code,
    Erp,
    Mail,
    Scientific,
    Ai,
    Rights,
    Communication,
    Health,
    Sdn,
}

impl ToolboxId {
    pub const ALL: [Self; 15] = [
        Self::Epistemic,
        Self::Office,
        Self::Sheet,
        Self::Image,
        Self::Spatial,
        Self::Audio,
        Self::Code,
        Self::Erp,
        Self::Mail,
        Self::Scientific,
        Self::Ai,
        Self::Rights,
        Self::Communication,
        Self::Health,
        Self::Sdn,
    ];

    /// Identifier.
    pub fn id(self) -> &'static str {
        match self {
            Self::Epistemic => "epistemic",
            Self::Office => "office",
            Self::Image => "image",
            Self::Sheet => "sheet",
            Self::Spatial => "spatial",
            Self::Audio => "audio",
            Self::Code => "code",
            Self::Erp => "erp",
            Self::Mail => "mail",
            Self::Scientific => "scientific",
            Self::Ai => "ai",
            Self::Rights => "rights",
            Self::Communication => "communication",
            Self::Health => "health",
            Self::Sdn => "sdn",
        }
    }

    /// Title.
    pub fn title(self) -> &'static str {
        match self {
            Self::Epistemic => "Epistemic & Qualia Modalities",
            Self::Office => "Word Processor & CML Authoring",
            Self::Image => "Graphics, Vector Drawing & Image",
            Self::Sheet => "Spreadsheets & Vibe Formulas",
            Self::Spatial => "Spatial Kinematics & CCF Anatomy",
            Self::Audio => "Audio, Triad Synth & Speech",
            Self::Code => "VibeScript IDE & Shader Forge",
            Self::Erp => "Cooperative ERP & Workstream",
            Self::Mail => "Inalienable Mail & Web Publisher",
            Self::Scientific => "Scientific Labs & Physics",
            Self::Ai => "AI Mindware & Deontic Co-Pilot",
            Self::Rights => "Governance, DID Keys & Sanctuary",
            Self::Communication => "Social, WebRTC & Webview",
            Self::Health => "Health, Clinical & Sensory",
            Self::Sdn => "SDN & Cooperative Economics",
        }
    }

    /// Icon.
    pub fn icon(self) -> &'static str {
        match self {
            Self::Epistemic => "🎭",
            Self::Office => "📝",
            Self::Image => "🎨",
            Self::Sheet => "📊",
            Self::Spatial => "🧊",
            Self::Audio => "🫀",
            Self::Code => "⚡",
            Self::Erp => "📋",
            Self::Mail => "✉️",
            Self::Scientific => "🧪",
            Self::Ai => "🧠",
            Self::Rights => "🔒",
            Self::Communication => "📞",
            Self::Health => "🩺",
            Self::Sdn => "🌐",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strata {
    Environmental,
    Social,
    Legal,
    Financial,
    Technical,
}

impl Strata {
    pub const ALL: [Self; 5] = [
        Self::Environmental,
        Self::Social,
        Self::Legal,
        Self::Financial,
        Self::Technical,
    ];

    /// Identifier.
    pub fn id(self) -> &'static str {
        match self {
            Self::Environmental => "environmental",
            Self::Social => "social",
            Self::Legal => "legal",
            Self::Financial => "financial",
            Self::Technical => "technical",
        }
    }

    /// Constructs from id.
    pub fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "environmental" => Self::Environmental,
            "social" => Self::Social,
            "legal" => Self::Legal,
            "financial" => Self::Financial,
            "technical" => Self::Technical,
            _ => return None,
        })
    }

    /// Label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Environmental => "🌿 Env",
            Self::Social => "👥 Social",
            Self::Legal => "⚖️ Legal",
            Self::Financial => "💰 Fin",
            Self::Technical => "⚙️ Tech",
        }
    }

    /// CSS class.
    pub fn css(self) -> &'static str {
        match self {
            Self::Environmental => "strata-env",
            Self::Social => "strata-social",
            Self::Legal => "strata-legal",
            Self::Financial => "strata-fin",
            Self::Technical => "strata-tech",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Epistemic {
    All,
    Objective,
    Subjective,
    Intersubjective,
    Normative,
}

impl Epistemic {
    /// Identifier.
    pub fn id(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Objective => "objective",
            Self::Subjective => "subjective",
            Self::Intersubjective => "intersubjective",
            Self::Normative => "normative",
        }
    }

    /// Constructs from id.
    pub fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "all" => Self::All,
            "objective" => Self::Objective,
            "subjective" => Self::Subjective,
            "intersubjective" => Self::Intersubjective,
            "normative" => Self::Normative,
            _ => return None,
        })
    }

    /// Icon.
    pub fn icon(self) -> &'static str {
        match self {
            Self::All => "",
            Self::Objective => "🔬",
            Self::Subjective => "🧠",
            Self::Intersubjective => "🌊",
            Self::Normative => "⚖️",
        }
    }

    /// CSS class.
    pub fn css(self) -> &'static str {
        match self {
            Self::All => "",
            Self::Objective => "modality-objective",
            Self::Subjective => "modality-subjective",
            Self::Intersubjective => "modality-intersubjective",
            Self::Normative => "modality-normative",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DimMode {
    D2,
    D3,
    D4,
}

impl DimMode {
    /// Identifier.
    pub fn id(self) -> &'static str {
        match self {
            Self::D2 => "2D",
            Self::D3 => "3D",
            Self::D4 => "4D",
        }
    }

    /// CSS class.
    pub fn css(self) -> &'static str {
        match self {
            Self::D2 => "",
            Self::D3 => "mode-3d",
            Self::D4 => "mode-4d",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockPos {
    Left,
    Top,
    Right,
    Bottom,
}

impl DockPos {
    /// Identifier.
    pub fn id(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Top => "top",
            Self::Right => "right",
            Self::Bottom => "bottom",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CanvasNode {
    pub id: String,
    pub kind: ContainerKind,
    pub title: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub z: f64,
    pub d: f64,
    pub strata: Strata,
    pub epistemic: Epistemic,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Wire {
    pub id: String,
    pub from: String,
    pub to: String,
    pub kind: String,
    pub label: String,
}

#[derive(Clone, Copy, Debug)]
pub struct ToolSpec {
    pub label: &'static str,
    pub places: Option<ContainerKind>,
    pub honesty: &'static str,
}

#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub struct ContainerInstance {
    pub id: String,
    pub on: ManifoldId,
    pub kind: ContainerKind,
    pub title: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hypercanvas_ids_match_nlp_registry() {
        assert_eq!(ManifoldId::Research.id(), "manifold-research-01");
        assert_eq!(ContainerKind::Mesh3d.id(), "3d");
        assert_eq!(ToolboxId::Communication.icon(), "📞");
        assert_eq!(ContainerKind::Code.honesty(), "live");
        assert_eq!(ContainerKind::WebRtc.honesty(), "present");
        assert_eq!(ContainerKind::Deck.id(), "deck");
        assert_eq!(ContainerKind::Pdf.id(), "pdf");
        assert_eq!(ContainerKind::Vector.id(), "vector");
        assert_eq!(ContainerKind::Deck.honesty(), "live");
        assert_eq!(ContainerKind::SemanticInstrument.id(), "instrument");
        assert_eq!(ContainerKind::SemanticInstrument.honesty(), "live");
    }
}
