# Cookbook

My recipes, as one clickable PDF.

**[Download the latest cookbook (PDF)](https://github.com/kesselhwvan/cookbook/releases/latest/download/cookbook.pdf)**

All versions and what changed in each: [releases](https://github.com/kesselhwvan/cookbook/releases).

## Making a release

```bash
cargo release --execute          # release the current version
cargo release minor --execute    # or bump first: patch, minor or major
```

This tags the version and pushes it; GitHub then builds the PDF and publishes the release.
