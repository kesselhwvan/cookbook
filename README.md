# Cookbook

**[Download the latest cookbook (PDF)](https://github.com/kesselhwvan/cookbook/releases/latest/download/cookbook.pdf)**

## How to use

Every entry in the contents is clickable: chapters in the main contents, recipes in each chapter's contents. On a recipe page, click the chapter number at the top left to go back to the main contents, or the chapter name at the top right to go back to that chapter's contents.

## Making a release

Each command below updates the version in `Cargo.toml` (if needed), commits it, tags it and pushes it. GitHub then builds the PDF, with the new version on the front page, and publishes it as a release.

```bash
cargo release --execute          # releases the current version, e.g. 1.2.3 stays 1.2.3
cargo release patch --execute    # bumps the version from 1.2.3 to 1.2.4
cargo release minor --execute    # bumps the version from 1.2.3 to 1.3.0
cargo release major --execute    # bumps the version from 1.2.3 to 2.0.0
```

Leave out `--execute` to see what a command would do without changing anything.
