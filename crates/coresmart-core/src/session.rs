//! Guided thinking session steps over the read-only cockpit (M7.2).

use crate::cockpit::{CockpitView, Slot};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionStep {
    pub id: String,
    pub prompt_key: String,
    pub focus_slot: Option<String>,
}

fn focus(slots: &[Slot], id: &str) -> Option<String> {
    slots
        .iter()
        .find(|slot| slot.id == id)
        .map(|slot| slot.id.clone())
}

/// Four steps that turn cockpit observations into a human decision.
pub fn build(cockpit: &CockpitView) -> Vec<SessionStep> {
    let anomaly = cockpit
        .slots
        .iter()
        .find(|slot| !slot.anomalies.is_empty())
        .map(|slot| slot.id.clone());
    vec![
        SessionStep {
            id: "observe".to_string(),
            prompt_key: "session-observe".to_string(),
            focus_slot: None,
        },
        SessionStep {
            id: "orient".to_string(),
            prompt_key: "session-orient".to_string(),
            focus_slot: anomaly.or_else(|| focus(&cockpit.slots, "current-point")),
        },
        SessionStep {
            id: "decide".to_string(),
            prompt_key: "session-decide".to_string(),
            focus_slot: focus(&cockpit.slots, "decisions"),
        },
        SessionStep {
            id: "verify".to_string(),
            prompt_key: "session-verify".to_string(),
            focus_slot: focus(&cockpit.slots, "reports"),
        },
    ]
}
