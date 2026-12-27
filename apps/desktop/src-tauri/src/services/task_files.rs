use std::{collections::HashMap, path::PathBuf, sync::Mutex};

// Files dropped while a task goes on: they join it at the end of its batch. The task itself takes them
// when it runs out of work, and closes in that same step, so none is ever left between both.
#[derive(Default)]
pub struct TaskFiles(Mutex<HashMap<String, Added>>);

#[derive(Default)]
struct Added {
    paths  : Vec<PathBuf>,
    closed : bool,
}

impl TaskFiles {
    fn with<T>(&self, change: impl FnOnce(&mut HashMap<String, Added>) -> T) -> T {
        let mut tasks = self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        change(&mut tasks)
    }

    // False when the task already had its last file: they need a batch of their own.
    pub fn add(&self, task: &str, paths: Vec<PathBuf>) -> bool {
        self.with(|tasks| {
            let added = tasks.entry(task.to_string()).or_default();
            if !added.closed {
                added.paths.extend(paths);
            }
            !added.closed
        })
    }

    // The files added since the last time, in the order they came; none left closes the batch.
    pub fn take(&self, task: Option<&str>) -> Vec<PathBuf> {
        let Some(task) = task else {
            return Vec::new();
        };

        self.with(|tasks| {
            let added = tasks.entry(task.to_string()).or_default();
            let paths = std::mem::take(&mut added.paths);
            added.closed = added.closed || paths.is_empty();
            paths
        })
    }

    // How many wait to be taken, for the count of the progress.
    pub fn waiting(&self, task: Option<&str>) -> usize {
        task.map_or(0, |task| self.with(|tasks| tasks.get(task).map_or(0, |added| added.paths.len())))
    }

    pub fn forget(&self, task: &str) {
        self.with(|tasks| tasks.remove(task));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn several_drops_join_in_the_order_they_came() {
        let files = TaskFiles::default();
        assert!(files.add("t", paths(&["b1", "b2"])));
        assert!(files.add("t", paths(&["a1"])));
        assert_eq!(files.waiting(Some("t")), 3);
        assert_eq!(files.take(Some("t")), paths(&["b1", "b2", "a1"]));
        assert_eq!(files.waiting(Some("t")), 0);

        // Still open: it took some, so it will ask again.
        assert!(files.add("t", paths(&["c1"])));
        assert_eq!(files.take(Some("t")), paths(&["c1"]));
    }

    #[test]
    fn a_batch_that_ran_out_of_files_takes_no_more() {
        let files = TaskFiles::default();
        assert!(files.take(Some("t")).is_empty());
        assert!(!files.add("t", paths(&["late"])));
        assert_eq!(files.waiting(Some("t")), 0);
        assert!(files.take(Some("t")).is_empty());

        files.forget("t");
        assert!(files.add("t", paths(&["again"])));
    }

    #[test]
    fn each_task_has_its_own_files_and_without_a_task_there_are_none() {
        let files = TaskFiles::default();
        files.add("one", paths(&["a"]));
        assert_eq!(files.waiting(Some("two")), 0);
        assert!(files.take(None).is_empty());
        assert_eq!(files.waiting(None), 0);
    }
}
