//! The change seam's answers.

use serde::{Deserialize, Serialize};

/// One task of a change, ticked when done, and the task group it is in,
/// as an index into its change's `groups`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub text: String,
    pub ticked: bool,
    #[serde(default)]
    pub group: Option<usize>,
}

/// One task group of a change, with its number and title as the change
/// gives them. A group holding the tasks above every heading has
/// neither.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskGroup {
    #[serde(default)]
    pub number: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
}

/// read-change at a revision: whether the change exists, whether its
/// planning is complete, its tasks, its task groups, and whether it is
/// archived.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeFacts {
    pub exists: bool,
    pub planning_complete: bool,
    pub tasks: Vec<Task>,
    pub archived: bool,
    #[serde(default)]
    pub groups: Vec<TaskGroup>,
}

impl ChangeFacts {
    pub fn ticked(&self) -> usize {
        self.tasks.iter().filter(|task| task.ticked).count()
    }

    /// The first group, by its index in `groups`, holding a task
    /// unticked; none when every task in a group is ticked. A task in
    /// no group is in none of them
    /// (a-repeating-stage-works-one-task-group-at-a-time).
    pub fn first_unticked_group(&self) -> Option<usize> {
        (0..self.groups.len()).find(|&group| self.tasks_of(group).any(|task| !task.ticked))
    }

    /// The tasks of the group at `group` in `groups`, in order.
    pub fn tasks_of(&self, group: usize) -> impl Iterator<Item = &Task> {
        self.tasks
            .iter()
            .filter(move |task| task.group == Some(group))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeRead {
    Read { facts: ChangeFacts },
    CouldNotRead { reason: String },
}

/// The change seam. The same revision always gives the same answer, and
/// reading writes nothing
/// (the-change-seam-reads-a-change-at-a-revision-and-writes-nothing).
pub trait Change: Send + Sync {
    /// The change by its name at `revision`.
    fn read_change(&self, repository: &str, revision: &crate::Revision, name: &str) -> ChangeRead;

    /// Where the change by its name lives in a place, relative to it: the
    /// prompt's change part, and the path whose newest commit a change
    /// written or tasks ticked is read by
    /// (each-deliverable-is-one-of-seven-forms-read-where-it-lives).
    fn path(&self, name: &str) -> String;
}
