//! M7.2-M7.4 read-only thinking companion command models.

use std::path::Path;

use coresmart_core::ai::{KeychainStore, Message, OpenAiCompatibleProvider, Provider};
use coresmart_core::{
    build_cockpit, build_decision_memory, build_session, load_settings, CompletionRequest, Result,
};
use serde::Serialize;
use ts_rs::TS;

use crate::workspace;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct SessionStep {
    pub id: String,
    pub prompt_key: String,
    pub focus_slot: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct SessionView {
    pub has_manifest: bool,
    pub steps: Vec<SessionStep>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct DecisionRecord {
    pub id: String,
    pub relative: String,
    pub title: String,
    pub detail: String,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct DecisionMemoryView {
    pub state: String,
    pub records: Vec<DecisionRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/generated/")]
pub struct CompanionAnswer {
    pub mode: String,
    pub text: String,
    pub citations: Vec<String>,
    pub can_apply: bool,
}

pub fn session(root: &Path) -> Result<SessionView> {
    let Some(manifest) = workspace::manifest_in_force(root, &workspace::data_dir())? else {
        return Ok(SessionView {
            has_manifest: false,
            steps: Vec::new(),
        });
    };
    let cockpit = build_cockpit(root, &manifest)?;
    Ok(SessionView {
        has_manifest: true,
        steps: build_session(&cockpit)
            .into_iter()
            .map(|step| SessionStep {
                id: step.id,
                prompt_key: step.prompt_key,
                focus_slot: step.focus_slot,
            })
            .collect(),
    })
}

pub fn memory(root: &Path) -> Result<DecisionMemoryView> {
    let Some(manifest) = workspace::manifest_in_force(root, &workspace::data_dir())? else {
        return Ok(DecisionMemoryView {
            state: "missing-binding".to_string(),
            records: Vec::new(),
        });
    };
    let built = build_decision_memory(root, &manifest)?;
    Ok(DecisionMemoryView {
        state: built.state,
        records: built
            .records
            .into_iter()
            .map(|record| DecisionRecord {
                id: record.id,
                relative: record.relative,
                title: record.title,
                detail: record.detail,
                line: record.line,
            })
            .collect(),
    })
}

/// Read, explain and propose only. Never applies a change (ADR-0008, ADR-0019).
pub fn companion(root: &Path, question: &str) -> Result<CompanionAnswer> {
    let Some(manifest) = workspace::manifest_in_force(root, &workspace::data_dir())? else {
        return Ok(CompanionAnswer {
            mode: "offline".to_string(),
            text: "No workspace manifest is available.".to_string(),
            citations: Vec::new(),
            can_apply: false,
        });
    };
    let cockpit = build_cockpit(root, &manifest)?;
    let citations: Vec<String> = cockpit
        .slots
        .iter()
        .filter(|slot| !slot.relative.is_empty())
        .map(|slot| slot.relative.clone())
        .collect();
    let summary = cockpit
        .slots
        .iter()
        .map(|slot| format!("{}:{}", slot.id, slot.freshness.as_str()))
        .collect::<Vec<_>>()
        .join(", ");

    if let Some(settings) = load_settings(&workspace::data_dir())? {
        let provider = OpenAiCompatibleProvider::with_default_transport(
            settings.provider,
            Box::new(KeychainStore::default_store()),
        );
        let request = CompletionRequest {
            messages: vec![
                Message::system(
                    "You are a read-only thinking companion. Cite relative file paths and lines. You may propose, never apply.",
                ),
                Message::user(format!("Question: {question}. Cockpit: {summary}")),
            ],
        };
        if let Ok(completion) = provider.complete(&request) {
            return Ok(CompanionAnswer {
                mode: "ai".to_string(),
                text: completion.text,
                citations,
                can_apply: false,
            });
        }
    }
    Ok(CompanionAnswer {
        mode: "offline".to_string(),
        text: format!("Offline cockpit summary: {summary}"),
        citations,
        can_apply: false,
    })
}
