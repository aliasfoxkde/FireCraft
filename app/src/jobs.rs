//! Bounded background job lifecycle (`CT-36`): explicit progress, cancellation before
//! commit, refusal to cancel once committed, and single-undo-step result application.

#![cfg_attr(not(test), allow(dead_code))]

use crate::app::FireCraft;

/// Lifecycle phase of a background operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobPhase {
    Running,
    Committing,
    Committed,
    Cancelled,
}

/// Typed cancellation error returned when a job can no longer be cancelled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JobCancelError {
    AlreadyCommitted,
    AlreadyCancelled,
}

impl std::fmt::Display for JobCancelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyCommitted => f.write_str("Cannot cancel job: result already committed"),
            Self::AlreadyCancelled => f.write_str("Job was already cancelled"),
        }
    }
}

/// Tracked background operation with progress, cancellation, and atomic single-undo commit.
#[derive(Clone, Debug)]
pub struct BackgroundJob {
    pub id: u64,
    pub label: String,
    pub phase: JobPhase,
    pub progress: f32,
}

impl BackgroundJob {
    pub fn start(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            label: label.into(),
            phase: JobPhase::Running,
            progress: 0.0,
        }
    }

    pub fn set_progress(&mut self, progress: f32) {
        if self.phase == JobPhase::Running {
            self.progress = progress.clamp(0.0, 1.0);
        }
    }

    /// Cancels the job if it has not yet committed. Returns an error once committed.
    pub fn try_cancel(&mut self) -> Result<(), JobCancelError> {
        match self.phase {
            JobPhase::Running => {
                self.phase = JobPhase::Cancelled;
                Ok(())
            }
            JobPhase::Committing | JobPhase::Committed => Err(JobCancelError::AlreadyCommitted),
            JobPhase::Cancelled => Err(JobCancelError::AlreadyCancelled),
        }
    }

    /// Commits the job's result onto `app` as a single undo step unless already cancelled.
    pub fn commit<F>(&mut self, app: &mut FireCraft, apply: F) -> Result<(), JobCancelError>
    where
        F: FnOnce(&mut FireCraft),
    {
        match self.phase {
            JobPhase::Cancelled => return Err(JobCancelError::AlreadyCancelled),
            JobPhase::Committing | JobPhase::Committed => {
                return Err(JobCancelError::AlreadyCommitted);
            }
            JobPhase::Running => {}
        }
        self.phase = JobPhase::Committing;
        app.push_undo(&self.label);
        apply(app);
        self.progress = 1.0;
        self.phase = JobPhase::Committed;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::expect_used,
        clippy::unwrap_used,
        clippy::panic,
        clippy::unreachable
    )]
    use super::*;
    use crate::doc::{Obj, Shape};
    use eframe::egui::{Color32, Vec2};

    #[test]
    fn cancel_before_commit_leaves_document_unchanged_and_no_undo_entry() {
        let mut app = FireCraft::new(None);
        let initial_count = app.doc().total_objects_on_page();
        let initial_undo_len = app.session().undo.len();

        let mut job = BackgroundJob::start(1, "Auto-Trace Bitmap");
        assert_eq!(job.id, 1);
        job.set_progress(0.45);
        assert_eq!(job.phase, JobPhase::Running);
        assert!(job.try_cancel().is_ok());
        assert_eq!(job.phase, JobPhase::Cancelled);

        assert_eq!(
            job.commit(&mut app, |a| {
                a.push_object(Obj::new(
                    Shape::Rect {
                        min: Vec2::ZERO,
                        max: Vec2::new(20.0, 20.0),
                        corner_radius: 0.0,
                        filled: true,
                    },
                    Some(Color32::RED),
                    None,
                ));
            }),
            Err(JobCancelError::AlreadyCancelled)
        );
        assert_eq!(app.doc().total_objects_on_page(), initial_count);
        assert_eq!(app.session().undo.len(), initial_undo_len);
    }

    #[test]
    fn refuse_cancel_after_commit_and_group_result_into_single_undo_step() {
        let mut app = FireCraft::new(None);
        let initial_count = app.doc().total_objects_on_page();
        let initial_undo_len = app.session().undo.len();

        let mut job = BackgroundJob::start(2, "Batch Vectorize");
        job.set_progress(0.9);
        job.commit(&mut app, |a| {
            for offset in [0.0, 30.0] {
                a.push_object(Obj::new(
                    Shape::Rect {
                        min: Vec2::splat(offset),
                        max: Vec2::splat(offset + 20.0),
                        corner_radius: 0.0,
                        filled: true,
                    },
                    Some(Color32::BLUE),
                    None,
                ));
            }
        })
        .expect("commit running job");

        assert_eq!(job.phase, JobPhase::Committed);
        assert_eq!(job.progress, 1.0);
        assert_eq!(app.doc().total_objects_on_page(), initial_count + 2);
        assert_eq!(app.session().undo.len(), initial_undo_len + 1);
        assert_eq!(job.try_cancel(), Err(JobCancelError::AlreadyCommitted));

        app.undo_action();
        assert_eq!(app.doc().total_objects_on_page(), initial_count);
    }
}
