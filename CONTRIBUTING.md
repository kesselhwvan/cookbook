# Contributing

This is a personal cookbook, but suggestions are welcome. Open an issue to suggest a recipe or report a mistake, or open a pull request to add or change a recipe yourself.

## Adding a recipe

1. Copy `recipes/template/template.md` into the folder of the chapter where the recipe belongs, for example `recipes/soups/`.
2. Name the file after the recipe, in lowercase with hyphens, for example `red-lentil-soup.md`. Every file name must be unique across all chapters.
3. Fill in the fields at the top and the sections below them. Remove the fields and lines you don't need.
4. Set `chapter:` to the name of the chapter folder. Set `category:` to the same name, or to a subheading within the chapter, such as `pasta` in the dinner chapter.
5. Write in English and leave out special characters such as accents (`pina colada`, not `piña colada`).
6. Build the book locally and check that the recipe looks right (see [Building the book locally](#building-the-book-locally)).
7. Open a pull request.

Recipes are sorted automatically by category and title, so their order in the book does not depend on the file name.

## Development

The cookbook is built by a small Rust program that reads the Markdown recipes in `recipes/` and turns them into one PDF with clickable tables of contents.

### Setup

Install Rust with [rustup](https://rustup.rs). The code uses the 2024 edition, so Rust 1.85 or newer is needed.

Clone the repository and go into it:

```bash
git clone https://github.com/kesselhwvan/cookbook.git
cd cookbook
```

### Building the book locally

Build the PDF. This writes `cookbook.pdf` in the repository folder:

```bash
cargo run -- pdf
```

Write the PDF somewhere else:

```bash
cargo run -- pdf -o ~/Desktop/cookbook.pdf
```

List all recipes:

```bash
cargo run -- list
```

Show one recipe, by its file name without `.md`:

```bash
cargo run -- show red-lentil-soup
```

Use another recipe folder with `-r`, for example to test a few recipes on their own:

```bash
cargo run -- -r my-test-recipes pdf
```

The first build downloads and compiles the dependencies, which takes a while. Later builds are fast. The generated PDF is ignored by git.

### Checking the code

Before opening a pull request, check that the code has no warnings:

```bash
cargo clippy
```

### Releasing

Releases use [cargo-release](https://github.com/crate-ci/cargo-release). Install it once:

```bash
cargo install cargo-release
```

Releases are made from an up-to-date `main` branch. Every command below first does a dry run that only shows what would happen; add `--execute` to really do it.

Release the current version in `Cargo.toml` as it is, without changing the number. Use this only when that version has not been released yet:

```bash
cargo release --execute
```

Release a patch version, for small changes such as fixing a typo or a quantity (0.1.0 becomes 0.1.1):

```bash
cargo release patch --execute
```

Release a minor version, for new recipes or new features (0.1.0 becomes 0.2.0):

```bash
cargo release minor --execute
```

Release a major version, for big changes such as a new layout or a reorganised book (0.1.0 becomes 1.0.0):

```bash
cargo release major --execute
```

Each release commits the new version as `Release X.Y.Z`, tags it `vX.Y.Z` and pushes both to GitHub. The tag starts the workflow in `.github/workflows/release.yml`, which builds the PDF and publishes it as a GitHub release with generated release notes. The download link in the README always points to the newest release.

The version number and the month and year of the build are printed on the front page of the PDF.

### Project layout

- `recipes/`: one folder per chapter with the Markdown recipes. `recipes/template/` holds the template and is left out of the book.
- `src/main.rs`: the command-line interface.
- `src/commands.rs`: the `list`, `show` and `pdf` commands.
- `src/source.rs`: reads and parses the recipe files.
- `src/format.rs`: turns a recipe into formatted text.
- `src/book.rs`: groups the recipes into chapters, in a fixed chapter order.
- `src/pdf/`: renders the PDF, including the front page, tables of contents, links and file size reduction.
- `fonts/`: the Inter font, under the SIL Open Font License.
- `release.toml`: settings for cargo-release.
