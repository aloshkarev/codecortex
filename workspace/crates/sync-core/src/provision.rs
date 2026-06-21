use std::path::Path;

use crate::config::{AppliedMode, AppliedOperation, ApplyState, ProvisionStrategy};
use crate::error::Result;
use crate::fs::FileSystem;
use crate::path_util::normalize_path_for_state;
use crate::planner::{PlannedOperation, SyncPlan};

pub fn apply_plan(fs: &dyn FileSystem, plan: &SyncPlan) -> Result<ApplyState> {
    let mut state = ApplyState::default();
    for operation in &plan.operations {
        apply_single(fs, operation, &mut state)?;
    }
    Ok(state)
}

pub fn diff_plan(fs: &dyn FileSystem, plan: &SyncPlan) -> Result<Vec<String>> {
    let mut diffs = Vec::new();
    for operation in &plan.operations {
        match fs.read_to_string(&operation.destination) {
            Ok(existing) => {
                if let Some(new_content) = &operation.content
                    && existing != *new_content
                {
                    diffs.push(format!("~ {}", operation.destination.display()));
                }
            }
            Err(_) => diffs.push(format!("+ {}", operation.destination.display())),
        }
    }
    Ok(diffs)
}

pub fn doctor(fs: &dyn FileSystem, plan: &SyncPlan) -> Result<Vec<String>> {
    let mut findings = Vec::new();
    for operation in &plan.operations {
        if !fs.exists(&operation.destination) {
            findings.push(format!("missing {}", operation.destination.display()));
            continue;
        }
        let metadata = fs.symlink_metadata(&operation.destination)?;
        if metadata.file_type().is_symlink() {
            findings.push(format!("ok symlink {}", operation.destination.display()));
        } else {
            findings.push(format!("ok file {}", operation.destination.display()));
        }
    }
    Ok(findings)
}

pub fn rollback(fs: &dyn FileSystem, project_root: &Path, state: &ApplyState) -> Result<()> {
    for operation in &state.operations {
        let destination = project_root.join(&operation.destination);
        if let Some(original) = state.backups.get(&operation.destination) {
            if let Some(parent) = destination.parent() {
                fs.create_dir_all(parent)?;
            }
            fs.write(&destination, original)?;
            continue;
        }
        if fs.exists(&destination) {
            fs.remove_file(&destination)?;
        }
    }
    Ok(())
}

fn apply_single(
    fs: &dyn FileSystem,
    operation: &PlannedOperation,
    state: &mut ApplyState,
) -> Result<()> {
    if let Some(parent) = operation.destination.parent() {
        fs.create_dir_all(parent)?;
    }

    if fs.exists(&operation.destination) {
        if let Ok(existing) = fs.read_to_string(&operation.destination) {
            state
                .backups
                .insert(normalize_path_for_state(&operation.destination), existing);
        } else {
            fs.remove_file(&operation.destination)?;
        }
    }

    let mut applied_mode = AppliedMode::Copy;
    if operation.strategy != ProvisionStrategy::Copy
        && let Some(source) = &operation.preferred_source
        && fs.exists(source)
    {
        match fs.try_symlink(source, &operation.destination) {
            Ok(()) => applied_mode = AppliedMode::Symlink,
            Err(_) if operation.strategy == ProvisionStrategy::Hybrid => {
                write_content(fs, operation)?;
            }
            Err(err) => return Err(err),
        }
    } else {
        write_content(fs, operation)?;
    }

    state.operations.push(AppliedOperation {
        destination: normalize_path_for_state(&operation.destination),
        mode: applied_mode,
    });
    Ok(())
}

fn write_content(fs: &dyn FileSystem, operation: &PlannedOperation) -> Result<()> {
    let content = operation.content.as_ref().ok_or_else(|| {
        crate::error::SyncError::InvalidConfig("missing generated content".to_string())
    })?;
    fs.write(&operation.destination, content)
}
