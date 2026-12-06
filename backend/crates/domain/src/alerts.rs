//! The log events that Log Analytics alert rules mail the owner about (S-5, ADR 0041,
//! ADR 0043 item 9). The rules themselves are story 12-5.

/// An event the owner is flagged about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertEvent {
    ExternalSystemBlocked,
    ExternalSystemThrottled,
    JobStuck,
    FirebaseDeletionOverdue,
}

impl AlertEvent {
    pub const ALL: [AlertEvent; 4] = [
        AlertEvent::ExternalSystemBlocked,
        AlertEvent::ExternalSystemThrottled,
        AlertEvent::JobStuck,
        AlertEvent::FirebaseDeletionOverdue,
    ];

    /// The value of the `event` log field.
    pub fn name(self) -> &'static str {
        match self {
            AlertEvent::ExternalSystemBlocked => "external_system_blocked",
            AlertEvent::ExternalSystemThrottled => "external_system_throttled",
            AlertEvent::JobStuck => "job_stuck",
            AlertEvent::FirebaseDeletionOverdue => "firebase_deletion_overdue",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn story_2_4_ac3_event_names_are_distinct_and_stable() {
        let names: std::collections::BTreeSet<_> =
            AlertEvent::ALL.iter().map(|e| e.name()).collect();
        assert_eq!(names.len(), 4);
        assert_eq!(
            AlertEvent::ExternalSystemBlocked.name(),
            "external_system_blocked"
        );
        assert_eq!(
            AlertEvent::ExternalSystemThrottled.name(),
            "external_system_throttled"
        );
    }
}
