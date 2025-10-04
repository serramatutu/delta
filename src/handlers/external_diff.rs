use crate::delta::StateMachine;

#[derive(PartialEq, Debug)]
pub enum ChangeKind {
    Unchanged,
    Changed,
    Created,
    Deleted,
}

#[derive(PartialEq, Debug)]
pub struct FileRef {
    pub line_number: u32,
    pub start: u32,
    pub end: u32,
}

#[derive(PartialEq, Debug)]
pub struct Change {
    pub lhs: FileRef,
    pub rhs: FileRef,
}

#[derive(PartialEq, Debug)]
pub struct Diff {
    pub kind: ChangeKind,
    pub file_path: String,
    pub changes: Vec<Change>,
}

impl StateMachine<'_> {
    pub fn handle_external_diff_line(&mut self) -> std::io::Result<bool> {
        self.painter.emit()?;
        Ok(false)
    }
}

