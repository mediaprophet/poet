// Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0

//! Poet Infosphere Studio (`WP-V19-05`) — Native Aether RSX authoring surface
//! for `qctx:InfosphereLayer`, `qctx:UtteranceContextFrame`,
//! `qctx:LexicalFossilization`, `qjur:JurisdictionalLayer`,
//! `poiesis:HolisticPraxisConcept`, `poiesis:CreativeWork`, and
//! `qtool:PurposeLimitationCharter` / `qtool:disclosedAgentInvolvement`.

pub mod model;
mod n3_emit;
pub mod view;

#[cfg(test)]
mod tests;

pub use model::{
    ArtisticCraftForm, CreativeWorkMeta, EpistemicModality, HolisticPraxisConcept,
    InfosphereStudioState, InfosphereStudioTab, InfosphereValidationIssue,
    InfosphereValidationReport, JudicialInterpretation, JurisdictionalLayer,
    LegislativeEnactment, LexicalFossilization, NarrativeGenre, ToolDisclosureState,
    UtteranceContextFrame,
};
pub use view::InfosphereStudioView;
