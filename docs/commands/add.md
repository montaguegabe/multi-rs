# add

Add a repository to an existing multi workspace.

## Usage

```bash
multi add https://github.com/org/t-ide-cli
multi add https://github.com/org/t-ide-cli --name cli
```

## Description

The `add` command appends a repository to `multi.json` and runs `multi sync` so the repo is cloned and all generated workspace files are refreshed.

If the repo slug starts with the workspace directory name plus `-`, `multi add` automatically writes a short local `name` to `multi.json`. For example, in a workspace named `t-ide`, adding `https://github.com/org/t-ide-cli` will use local folder `cli`.

The new repo must end up on the workspace branch. When the remote's default branch differs (for example a `develop` repo added to a `main` workspace), the repo is still added and cloned, but `multi add` exits with an error telling you to either set `"fixedBranch"` on its `multi.json` entry and run `multi sync`, or create the workspace branch in that repo.

## Options

- `--name TEXT` — override the local directory name written to `multi.json`

## Examples

Add a product-prefixed repo and let `multi` shorten the local folder name:

```bash
multi add https://github.com/org/t-ide-cli
```

This writes:

```json
{
  "url": "https://github.com/org/t-ide-cli",
  "name": "cli"
}
```

Use an explicit local name when you want to override the default:

```bash
multi add https://github.com/org/t-ide-cli --name tools-cli
```
