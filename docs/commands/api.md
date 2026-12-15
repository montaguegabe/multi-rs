# api

Print project inspection data as JSON for other local tools.

## Usage

```bash
multi api repo-names [PATH]
multi api subrepos [PATH]
multi api project-status [PATH]
multi api repo-diff [PATH]
multi api project-detail [PATH]
multi api projects-summary PATH...
```

`PATH` defaults to the current directory. Every subcommand prints one JSON value on stdout and nothing else, so the output can be piped straight into `jq` or parsed by a program.

## Description

`multi api` exposes the inspection functions that Multi Desktop and `multi service` use, without a running service. Tools that need to know which repos a workspace declares, or whether a project has uncommitted work, call it instead of parsing `multi.json` and running `git status` themselves, so they follow the same rules as Multi (configured `path` values, install sets, worktree-aware status).

## Subcommands

| Subcommand | Output |
|------------|--------|
| `repo-names` | `["api", "web"]`: the names of the repos declared by `PATH/multi.json`. `[]` when `PATH` has no `multi.json`. Parent directories are never searched, so any directory can be probed safely. |
| `subrepos` | `[{"name": "api", "path": "/abs/ws/api"}, ...]`: name and absolute path of each declared repo. `[]` when `PATH` is not a workspace. |
| `project-status` | One of `"clean"`, `"dirty"`, `"out-of-sync"`, `"no_git"`, `"missing"` or `"unknown"`: the worst status across the root (ignoring untracked files there) and every sub-repo. A plain repository reports its own status. |
| `repo-diff` | A string holding the unified diff of tracked changes against `HEAD` plus a diff of each untracked file. `""` when `PATH` is not the root of a git repository. |
| `project-detail` | An object with `repositories` (per-repo diffs), `historyGroups`, `syncStatesByRepoPath`, `subRepos` and `branches`. |
| `projects-summary` | An array with one object per path: `status`, `branches`, `doctorResult`, `subRepos`, `lastCommitMs`, `lastModifiedMs` and, for a workspace with worktrees, `worktrees`. |

## Examples

```bash
# Is anything uncommitted in this workspace or its sub-repos?
multi api project-status .

# Paths of every sub-repo, one per line
multi api subrepos | jq -r '.[].path'

# Find the workspace root of a directory by probing upward
dir=$PWD
until [ "$(multi api repo-names "$dir")" != "[]" ] || [ "$dir" = / ]; do dir=$(dirname "$dir"); done
```
