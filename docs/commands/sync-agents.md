# sync agents

Generate `AGENTS.md` from optional Markdown part files.

## Usage

```bash
multi sync agents
```

## Description

The `sync agents` command is disabled unless `agentInstructions.enabled` is set to `true` in `multi.json`.

When enabled, it concatenates tracked Markdown files from `AGENTS.parts/*.md` and writes a matching `AGENTS.md` file. Codex and Claude Code both read `AGENTS.md`, so no separate `CLAUDE.md` is written; a `CLAUDE.md` copy left behind by an earlier version of Multi is removed (symlinks and hand-written files are left alone). Generated files are added to Multi-managed `.gitignore` blocks when generation applies.

## How It Works

1. Reads `agentInstructions` settings from `multi.json`.
2. Reads `AGENTS.parts/*.md` files in lexicographic order from the workspace root and each sub-repo.
3. Prepends root repository descriptions when `includeRepoDescriptions` is enabled.
4. Writes the generated `AGENTS.md` beside the source parts directory.

## Configuration

Agent generation is opt-in:

```json
{
  "agentInstructions": {
    "enabled": true,
    "partsDir": "AGENTS.parts",
    "includeRepoDescriptions": true
  },
  "repos": [
    {
      "url": "https://github.com/user/api-repo",
      "description": "Django REST API with authentication and data models"
    },
    {
      "url": "https://github.com/user/web-repo",
      "description": "React frontend application"
    }
  ]
}
```

Descriptions remain stored in `multi.json` and can be included in the root generated files.

## Example

Given this structure:

```
my-workspace/
├── AGENTS.parts/
│   ├── 10-project-context.md
│   └── 20-workflow.md
├── api-repo/
│   └── AGENTS.parts/
│       └── api-guidelines.md
└── web-repo/
    └── AGENTS.parts/
        └── frontend.md
```

Running `multi sync agents` generates:

```
my-workspace/
├── AGENTS.md                     # Generated from root AGENTS.parts
├── api-repo/
│   └── AGENTS.md                 # Generated from api-repo/AGENTS.parts
└── web-repo/
    └── AGENTS.md                 # Generated from web-repo/AGENTS.parts
```

## Why Use This?

- **Composable instructions**: Split large agent guidance into ordered, focused files
- **Tool compatibility**: One `AGENTS.md` that Codex and Claude Code both read
- **Team consistency**: Share AI context across different tools
- **Repository documentation**: Reuse repo descriptions from `multi.json`

## Claude Code And Codex Hooks

Use `AGENTS.parts/*.md` for tracked Claude Code and Codex hook instructions that should be visible to agents in a Multi workspace. For example, add a file such as `AGENTS.parts/30-hooks.md` with concise instructions like "after editing this repo, run the install command" or "before committing, run the project test command."

Both tools read the same `AGENTS.md`, so keep shared hook instructions tool-neutral where possible. If a hook is specific to one tool, label it clearly in the Markdown, for example "Claude Code only" or "Codex only."

Root and subrepo instructions are generated independently:

- Put workspace-wide hook instructions in the root `AGENTS.parts/` directory.
- Put repo-specific hook instructions in that subrepo's `AGENTS.parts/` directory.
- Do not assume root parts are inherited into subrepo outputs; duplicate or template any hook instruction that must appear in multiple generated files.

Multi does not manage executable Claude Code or Codex runtime hook configuration files. If a project needs tool runtime hooks outside Markdown instructions, keep that config in the owning root repo or subrepo and document the expected behavior in the relevant `AGENTS.parts/*.md` file.

## Notes

- The VS Code extension automatically runs this when `AGENTS.parts/*.md` files change
- An existing `AGENTS.md` is overwritten only when generation is enabled and source content exists
- If `agentInstructions.enabled` is false, Multi leaves manual `AGENTS.md` files alone
