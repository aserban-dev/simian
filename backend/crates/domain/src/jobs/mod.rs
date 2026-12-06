//! Deferred-job rules (AD-7, ADR 0032): per-kind delivery semantics and the state
//! transitions that follow a handler outcome or a stuck claim. Pure; no I/O.

use std::time::Duration;

/// A job kind. `semantics` is the only place that knows how each one is delivered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JobKind {
    PushStage,
    MarkerExpire,
    FirebaseDeleteUser,
}

/// Delivery guarantee of a kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    /// A failure or a stuck claim ends the job as `failed`; it is never claimed again.
    AtMostOnce,
    /// A failure or a stuck claim puts the job back with a backoff; no attempt cap.
    AtLeastOnce,
}

impl JobKind {
    /// The value stored in `jobs.kind`.
    pub fn as_str(self) -> &'static str {
        match self {
            JobKind::PushStage => "push_stage",
            JobKind::MarkerExpire => "marker_expire",
            JobKind::FirebaseDeleteUser => "firebase_delete_user",
        }
    }

    pub fn parse(s: &str) -> Option<JobKind> {
        match s {
            "push_stage" => Some(JobKind::PushStage),
            "marker_expire" => Some(JobKind::MarkerExpire),
            "firebase_delete_user" => Some(JobKind::FirebaseDeleteUser),
            _ => None,
        }
    }
}

/// The delivery semantics of `kind`.
pub fn semantics(kind: JobKind) -> Delivery {
    match kind {
        JobKind::PushStage => Delivery::AtMostOnce,
        JobKind::MarkerExpire | JobKind::FirebaseDeleteUser => Delivery::AtLeastOnce,
    }
}

/// How often the runner and the reaper poll.
pub const POLL_INTERVAL: Duration = Duration::from_secs(30);
/// A `sending` job claimed longer ago than this is stuck.
pub const STUCK_AFTER: Duration = Duration::from_secs(10 * 60);
/// Throttle events older than this are deleted.
pub const THROTTLE_RETENTION: Duration = Duration::from_secs(24 * 60 * 60);
/// First backoff step.
pub const BACKOFF_BASE: Duration = Duration::from_secs(30);
/// Upper bound of any backoff.
pub const BACKOFF_CAP: Duration = Duration::from_secs(60 * 60);

/// What a handler reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Finished; the job is deleted.
    Done,
    /// The attempt failed.
    Failed { retry_after: Option<Duration> },
    /// The external system is unavailable; not the job's fault.
    Unavailable { retry_after: Option<Duration> },
}

/// What to do with the claimed row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transition {
    Delete,
    MarkFailed,
    /// Back to `pending`, due after `delay`; `count_attempt` adds one to `attempts`.
    Reschedule {
        delay: Duration,
        count_attempt: bool,
    },
}

/// Full-jitter backoff: `jitter * min(cap, base * 2^attempts)`, with `jitter` in `[0, 1]`.
/// Saturates, so a huge `attempts` stays at the cap.
pub fn backoff(attempts: u32, jitter: f64) -> Duration {
    let factor = 1u64.checked_shl(attempts).unwrap_or(u64::MAX);
    let ceiling = BACKOFF_BASE
        .as_secs()
        .saturating_mul(factor)
        .min(BACKOFF_CAP.as_secs());
    let jitter = if jitter.is_nan() {
        1.0
    } else {
        jitter.clamp(0.0, 1.0)
    };
    // Seconds are at most 3600, so the float conversion is exact enough.
    Duration::from_secs_f64(ceiling as f64 * jitter)
}

fn attempts_u32(attempts: i32) -> u32 {
    u32::try_from(attempts).unwrap_or(0)
}

/// The transition after a handler returned `outcome` for a job of `kind`.
pub fn decide(kind: JobKind, outcome: Outcome, attempts: i32, jitter: f64) -> Transition {
    match outcome {
        Outcome::Done => Transition::Delete,
        Outcome::Unavailable { retry_after } => Transition::Reschedule {
            delay: retry_after.unwrap_or(Duration::ZERO),
            count_attempt: false,
        },
        Outcome::Failed { retry_after } => match semantics(kind) {
            Delivery::AtMostOnce => Transition::MarkFailed,
            Delivery::AtLeastOnce => Transition::Reschedule {
                delay: retry_after.map_or_else(
                    || backoff(attempts_u32(attempts), jitter),
                    |d| d.min(BACKOFF_CAP),
                ),
                count_attempt: true,
            },
        },
    }
}

/// The transition for a job stuck in `sending`.
pub fn reap(kind: JobKind, attempts: i32, jitter: f64) -> Transition {
    match semantics(kind) {
        Delivery::AtMostOnce => Transition::MarkFailed,
        Delivery::AtLeastOnce => Transition::Reschedule {
            delay: backoff(attempts_u32(attempts), jitter),
            count_attempt: true,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: Duration = Duration::from_secs(1);

    #[test]
    fn ac2_kinds_round_trip_and_have_semantics() {
        for k in [
            JobKind::PushStage,
            JobKind::MarkerExpire,
            JobKind::FirebaseDeleteUser,
        ] {
            assert_eq!(JobKind::parse(k.as_str()), Some(k));
        }
        assert_eq!(JobKind::parse("nope"), None);
        assert_eq!(semantics(JobKind::PushStage), Delivery::AtMostOnce);
        assert_eq!(semantics(JobKind::MarkerExpire), Delivery::AtLeastOnce);
        assert_eq!(
            semantics(JobKind::FirebaseDeleteUser),
            Delivery::AtLeastOnce
        );
    }

    #[test]
    fn ac3_done_deletes() {
        assert_eq!(
            decide(JobKind::PushStage, Outcome::Done, 0, 0.5),
            Transition::Delete
        );
    }

    #[test]
    fn ac3_at_most_once_failure_is_final() {
        let f = Outcome::Failed {
            retry_after: Some(S),
        };
        assert_eq!(
            decide(JobKind::PushStage, f, 0, 0.5),
            Transition::MarkFailed
        );
    }

    #[test]
    fn ac3_at_least_once_failure_retries_with_hint_or_backoff() {
        let hint = Outcome::Failed {
            retry_after: Some(5 * S),
        };
        assert_eq!(
            decide(JobKind::MarkerExpire, hint, 3, 0.5),
            Transition::Reschedule {
                delay: 5 * S,
                count_attempt: true
            }
        );
        let huge = Outcome::Failed {
            retry_after: Some(Duration::MAX),
        };
        assert_eq!(
            decide(JobKind::MarkerExpire, huge, 0, 0.5),
            Transition::Reschedule {
                delay: BACKOFF_CAP,
                count_attempt: true
            }
        );
        let none = Outcome::Failed { retry_after: None };
        assert_eq!(
            decide(JobKind::FirebaseDeleteUser, none, 1, 0.5),
            Transition::Reschedule {
                delay: 30 * S,
                count_attempt: true
            }
        );
    }

    #[test]
    fn ac3_unavailable_keeps_attempts_for_every_kind() {
        let u = Outcome::Unavailable {
            retry_after: Some(7 * S),
        };
        for k in [JobKind::PushStage, JobKind::MarkerExpire] {
            assert_eq!(
                decide(k, u, 4, 0.5),
                Transition::Reschedule {
                    delay: 7 * S,
                    count_attempt: false
                }
            );
        }
        assert_eq!(
            decide(
                JobKind::PushStage,
                Outcome::Unavailable { retry_after: None },
                0,
                0.5
            ),
            Transition::Reschedule {
                delay: Duration::ZERO,
                count_attempt: false
            }
        );
    }

    #[test]
    fn ac4_reap_follows_semantics() {
        assert_eq!(reap(JobKind::PushStage, 0, 1.0), Transition::MarkFailed);
        assert_eq!(
            reap(JobKind::MarkerExpire, 0, 1.0),
            Transition::Reschedule {
                delay: 30 * S,
                count_attempt: true
            }
        );
    }

    #[test]
    fn ac3_backoff_is_full_jitter_and_capped() {
        assert_eq!(backoff(0, 1.0), 30 * S);
        assert_eq!(backoff(2, 1.0), 120 * S);
        assert_eq!(backoff(2, 0.5), 60 * S);
        assert_eq!(backoff(2, 0.0), Duration::ZERO);
        assert_eq!(backoff(7, 1.0), BACKOFF_CAP);
        assert_eq!(backoff(64, 1.0), BACKOFF_CAP);
        assert_eq!(backoff(u32::MAX, 1.0), BACKOFF_CAP);
        assert_eq!(backoff(1, 7.0), 60 * S);
        assert_eq!(backoff(1, -1.0), Duration::ZERO);
        assert_eq!(decide_negative_attempts(), 30 * S);
    }

    #[test]
    fn ac1_runner_polls_every_30_seconds() {
        assert_eq!(POLL_INTERVAL, 30 * S);
    }

    #[test]
    fn ac3_backoff_cap_is_one_hour() {
        assert_eq!(BACKOFF_CAP, 3600 * S);
        for attempts in [0, 1, 5, 6, 7, 31, 32, 63, 1000] {
            assert!(backoff(attempts, 1.0) <= BACKOFF_CAP, "attempts {attempts}");
        }
    }

    #[test]
    fn ac3_at_least_once_has_no_attempt_cap() {
        for k in [JobKind::MarkerExpire, JobKind::FirebaseDeleteUser] {
            for attempts in [10, 1_000, i32::MAX] {
                let t = decide(k, Outcome::Failed { retry_after: None }, attempts, 1.0);
                assert_eq!(
                    t,
                    Transition::Reschedule {
                        delay: BACKOFF_CAP,
                        count_attempt: true
                    },
                    "{k:?} attempts {attempts}"
                );
                assert_eq!(
                    reap(k, attempts, 1.0),
                    Transition::Reschedule {
                        delay: BACKOFF_CAP,
                        count_attempt: true
                    }
                );
            }
        }
    }

    #[test]
    fn ac3_unavailable_never_spends_an_attempt_even_with_failure_semantics() {
        for k in [
            JobKind::PushStage,
            JobKind::MarkerExpire,
            JobKind::FirebaseDeleteUser,
        ] {
            assert!(matches!(
                decide(k, Outcome::Unavailable { retry_after: None }, 0, 1.0),
                Transition::Reschedule {
                    count_attempt: false,
                    ..
                }
            ));
        }
    }

    #[test]
    fn ac4_stuck_after_10_minutes_and_throttle_retention_24_hours() {
        assert_eq!(STUCK_AFTER, 600 * S);
        assert_eq!(THROTTLE_RETENTION, 86_400 * S);
        assert_eq!(
            reap(JobKind::FirebaseDeleteUser, 2, 1.0),
            Transition::Reschedule {
                delay: 120 * S,
                count_attempt: true
            }
        );
    }

    fn decide_negative_attempts() -> Duration {
        match reap(JobKind::MarkerExpire, -5, 1.0) {
            Transition::Reschedule { delay, .. } => delay,
            _ => Duration::ZERO,
        }
    }
}
