//! `multi api`: project inspection results as JSON on stdout, for other
//! local tools (editors, agents, the Openbase Coder CLI) that would otherwise
//! have to reimplement multi.json and git-status rules.

use std::path::{Path, PathBuf};

use clap::Subcommand;
use multi_core::app_api::{
    get_project_detail, get_project_status, get_project_subrepos, get_repo_diff,
    list_project_repo_names, refresh_projects_summary,
};
use multi_core::error::Result;
use serde::Serialize;

#[derive(Debug, Subcommand)]
pub enum ApiCommand {
    /// Names of the repos declared by PATH's own multi.json (`[]` when it has
    /// none). Parent directories are never searched.
    RepoNames {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Name and absolute path of every repo declared by PATH's own multi.json.
    Subrepos {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Worst git status across PATH and its sub-repos: "clean", "dirty",
    /// "out-of-sync", "no_git", "missing" or "unknown".
    ProjectStatus {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Tracked and untracked changes of one repository as a unified diff
    /// (an empty string when PATH is not a git repository root).
    RepoDiff {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Diffs, grouped history, sync states, sub-repos and branches of a project.
    ProjectDetail {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Status, branches, doctor result and sub-repos of each project,
    /// computed fresh (projects that take longer than 12 seconds report
    /// placeholder values).
    ProjectsSummary {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
    },
}

fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

fn print_json<T: Serialize>(value: &T) -> Result<()> {
    println!("{}", serde_json::to_string(value)?);
    Ok(())
}

pub fn run_api(command: &ApiCommand) -> Result<()> {
    match command {
        ApiCommand::RepoNames { path } => print_json(&list_project_repo_names(&absolute(path))),
        ApiCommand::Subrepos { path } => print_json(&get_project_subrepos(&absolute(path))),
        ApiCommand::ProjectStatus { path } => print_json(&get_project_status(&absolute(path))),
        ApiCommand::RepoDiff { path } => print_json(&get_repo_diff(&absolute(path))),
        ApiCommand::ProjectDetail { path } => print_json(&get_project_detail(&absolute(path))),
        ApiCommand::ProjectsSummary { paths } => {
            let paths: Vec<String> = paths
                .iter()
                .map(|path| absolute(path).display().to_string())
                .collect();
            print_json(&refresh_projects_summary(&paths))
        }
    }
}
