use crate::form::{FieldSnapshot, ValidationError};
use gfx_ui::{
    ids::ElementId,
    var::{State, StateCell},
};
use std::{
    path::{Path, PathBuf},
    rc::Rc,
};

pub type FileChangeHandler = Rc<dyn Fn(&[PathBuf]) -> anyhow::Result<()>>;

/// Selection owned by a file input. Applications can read or clear the picked files.
#[derive(Clone, Default)]
pub struct FileInputState {
    pub(super) files: State<Vec<PathBuf>>,
    pub disabled: StateCell<bool>,
    pub required: StateCell<bool>,
    pub invalid: StateCell<bool>,
}

impl FileInputState {
    pub fn files(&self) -> Vec<PathBuf> {
        self.files.get_ref().clone()
    }

    /// Clear the input without dispatching a user change, as when resetting its form.
    pub fn clear(&self) {
        self.files.set_if_changed(Vec::new());
    }
}

pub(super) struct Model {
    pub state: FileInputState,
    pub disabled: StateCell<bool>,
    pub multiple: bool,
    pub on_change: Option<FileChangeHandler>,
}

impl Model {
    /// The chooser's cancellation and repeated selection never publish a change.
    pub fn picked(&self, result: Option<Vec<PathBuf>>) -> anyhow::Result<()> {
        let Some(files) = result else {
            return Ok(());
        };
        if self.disabled.get_val() {
            return Ok(());
        }
        anyhow::ensure!(
            !files.is_empty(),
            "The file chooser returned an empty selection"
        );
        anyhow::ensure!(
            self.multiple || files.len() == 1,
            "The file chooser returned multiple files for a single selection",
        );
        anyhow::ensure!(
            files
                .iter()
                .all(|path| path.is_absolute() && path.file_name().is_some()),
            "The file chooser returned an invalid file path",
        );
        if *self.state.files.get_ref() != files {
            self.state.files.set(files.clone());
            if let Some(change) = &self.on_change {
                change(&files)?;
            }
        }
        Ok(())
    }

    pub fn snapshot(&self, name: Option<&str>, owner: ElementId) -> FieldSnapshot {
        if self.disabled.get_val() {
            return FieldSnapshot::default();
        }
        let files = self.state.files.get_ref();
        let error = (self.state.required.get_val() && files.is_empty())
            .then_some(ValidationError::ValueMissing);
        let mut entries = Vec::new();
        if let Some(name) = name.filter(|name| !name.is_empty()) {
            if files.is_empty() {
                // An empty enabled file control contributes one empty file entry.
                entries.push((name.to_owned(), String::new()));
            } else {
                entries.extend(files.iter().map(|path| (name.to_owned(), filename(path))));
            }
        }
        FieldSnapshot {
            entries,
            error,
            focus_target: Some(owner),
        }
    }
}

pub(super) fn filename(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn selection_change_excludes_cancel_repeat_clear_and_disabled_results() {
        let changes = Rc::new(RefCell::new(Vec::new()));
        let output = changes.clone();
        let model = Model {
            state: FileInputState::default(),
            disabled: StateCell::new(false),
            multiple: true,
            on_change: Some(Rc::new(move |files| {
                output.borrow_mut().push(files.to_vec());
                Ok(())
            })),
        };
        let paths = ["Lighthouse.png", "雨.jpg"].map(|file| std::env::temp_dir().join(file));
        model.picked(Some(paths.to_vec())).unwrap();
        model.picked(None).unwrap();
        model.picked(Some(paths.to_vec())).unwrap();
        assert_eq!(model.state.files(), paths);
        assert_eq!(&*changes.borrow(), &[paths.to_vec()]);
        model.state.clear();
        model.disabled.set(true);
        model.picked(Some(paths.to_vec())).unwrap();
        assert!(model.state.files().is_empty());
        assert_eq!(changes.borrow().len(), 1);
    }

    #[test]
    fn invalid_selection_leaves_the_existing_file_unchanged() {
        let model = Model {
            state: FileInputState::default(),
            disabled: StateCell::new(false),
            multiple: false,
            on_change: None,
        };
        let file = std::env::temp_dir().join("existing.txt");
        model.picked(Some(vec![file.clone()])).unwrap();
        assert!(model.picked(Some(vec![])).is_err());
        assert!(model.picked(Some(vec!["relative.txt".into()])).is_err());
        assert!(
            model
                .picked(Some(vec![file.clone(), file.clone()]))
                .is_err()
        );
        assert_eq!(model.state.files(), vec![file]);
    }
}
