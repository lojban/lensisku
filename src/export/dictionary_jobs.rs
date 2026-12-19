//! Coordinate interactive dictionary exports across Actix workers in this process.
//! The database holds the finished bytes. Only active keys and brief failures live here.
use super::models::ExportFormat;
use parking_lot::Mutex;
use std::{
    collections::HashMap,
    sync::LazyLock,
    time::{Duration, Instant},
};

const MAX_RUNNING: usize = 2;
const FAILURE_TTL: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Key {
    pub source: String,
    pub target: String,
    pub format: ExportFormat,
    pub positive_only: bool,
}

enum State {
    Running,
    Failed(Instant),
}

#[derive(Default)]
pub(super) struct Jobs(Mutex<HashMap<Key, State>>);
pub(super) static JOBS: LazyLock<Jobs> = LazyLock::new(Jobs::default);

pub(super) enum Admission<'a> {
    Start(Render<'a>),
    Pending,
    Failed,
}

impl Jobs {
    pub fn admit(&self, key: Key) -> Admission<'_> {
        let mut jobs = self.0.lock();
        jobs.retain(|_, state| match state {
            State::Running => true,
            State::Failed(at) => at.elapsed() < FAILURE_TTL,
        });
        if let Some(state) = jobs.get(&key) {
            return match state {
                State::Running => Admission::Pending,
                State::Failed(_) => Admission::Failed,
            };
        }
        if jobs
            .values()
            .filter(|s| matches!(s, State::Running))
            .count()
            >= MAX_RUNNING
        {
            return Admission::Pending;
        }
        jobs.insert(key.clone(), State::Running);
        Admission::Start(Render {
            jobs: self,
            key,
            success: false,
        })
    }
}

pub(super) struct Render<'a> {
    jobs: &'a Jobs,
    key: Key,
    success: bool,
}

impl Render<'_> {
    pub fn complete(mut self) {
        self.success = true;
    }
}

// Cancellation and failed publication must release capacity and stop automatic retries.
impl Drop for Render<'_> {
    fn drop(&mut self) {
        let mut jobs = self.jobs.0.lock();
        if self.success {
            jobs.remove(&self.key);
        } else {
            jobs.insert(self.key.clone(), State::Failed(Instant::now()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_format_has_independent_work_and_failures() {
        let jobs = Jobs::default();
        for format in [
            ExportFormat::Pdf,
            ExportFormat::LaTeX,
            ExportFormat::Xml,
            ExportFormat::Json,
            ExportFormat::Tsv,
        ] {
            let key = Key {
                source: "en".into(),
                target: "art-picture".into(),
                format,
                positive_only: true,
            };
            let Admission::Start(job) = jobs.admit(key.clone()) else {
                panic!("could not start {format}")
            };
            assert!(matches!(jobs.admit(key.clone()), Admission::Pending));
            drop(job);
            assert!(matches!(jobs.admit(key), Admission::Failed));
        }
    }

    #[test]
    fn polls_share_work_and_failure_does_not_restart_the_render() {
        let jobs = Jobs::default();
        let key = Key {
            source: "en".into(),
            target: "art-picture".into(),
            format: ExportFormat::Pdf,
            positive_only: true,
        };
        let other = Key {
            positive_only: false,
            ..key.clone()
        };
        let third = Key {
            source: "jbo".into(),
            ..key.clone()
        };
        let Admission::Start(first) = jobs.admit(key.clone()) else {
            panic!()
        };
        assert!(matches!(jobs.admit(key.clone()), Admission::Pending));
        let Admission::Start(second) = jobs.admit(other.clone()) else {
            panic!()
        };
        assert!(matches!(jobs.admit(third.clone()), Admission::Pending));
        first.complete();
        assert!(matches!(jobs.admit(third), Admission::Start(_)));
        drop(second);
        assert!(matches!(jobs.admit(other), Admission::Failed));
        assert!(matches!(jobs.admit(key), Admission::Start(_)));
    }
}
