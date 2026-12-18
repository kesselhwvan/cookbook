# Contributing

This is a personal cookbook, but suggestions are welcome. Open an issue to suggest a recipe or report a mistake, or open a pull request to add or change a recipe yourself.

## Adding a recipe

1. Copy `recipes/template/template.md` into the folder of the chapter where the recipe belongs, for example `recipes/soups/`.
2. Name the file after the recipe, in lowercase with hyphens, for example `red-lentil-soup.md`. Every file name must be unique across all chapters.
3. Fill in the fields at the top and the sections below them. Remove the fields and lines you don't need. The field names follow [schema.org/Recipe](https://schema.org/Recipe), and the template explains each one.
4. Set `recipeCategory:` to the name of the chapter folder, or to a subheading within the chapter, such as `pasta` in the dinner chapter. The folder itself decides the chapter.
5. Write in English and leave out special characters such as accents (`pina colada`, not `piña colada`).
6. Build the book locally and check that the recipe looks right (see [Building the book locally](#building-the-book-locally)).
7. Open a pull request.

Recipes are sorted automatically by category and title, so their order in the book does not depend on the file name.

## Reviewing draft recipes

`recipes/draft/` holds recipes that are written but not yet reviewed, in the same chapter folders as the book, for example `recipes/draft/soups/`. They are left out of the book. To accept one, check it, fill in `author:`, and move the file to the same chapter folder in `recipes/`.

To see all draft recipes as a PDF of their own:

```bash
cargo run -- draft  # build draft.pdf
```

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

```bash
cargo run -- book                           # build cookbook.pdf in this folder
cargo run -- book -o ~/Desktop/cookbook.pdf # build the PDF somewhere else
cargo run -- draft                          # build draft.pdf from recipes/draft/
cargo run -- list                           # list all recipes
cargo run -- show red-lentil-soup           # show one recipe, by file name
cargo run -- -r my-test-recipes book        # use another recipe folder
cargo run -- jsonld                         # write one schema.org JSON-LD file per recipe to jsonld/
```

The first build takes a while; later builds are fast.

### Checking the code

```bash
cargo clippy  # check the code for warnings before opening a pull request
```

### Releasing

Releases use [cargo-release](https://github.com/crate-ci/cargo-release). Install it once:

```bash
cargo install cargo-release
```

Release from an up-to-date `main` branch. Each command below is a dry run that only shows what would happen; add `--execute` to really release.

```bash
cargo release        # release the current version, if not yet released
cargo release patch  # 0.1.0 -> 0.1.1, small fixes
cargo release minor  # 0.1.0 -> 0.2.0, new recipes or features
cargo release major  # 0.1.0 -> 1.0.0, big changes
```

Each release commits and tags the new version. A GitHub workflow then builds the PDF and the JSON-LD files and publishes them as a release with generated release notes.

### Project layout

- `recipes/`: one folder per chapter with the Markdown recipes. `recipes/template/` holds the template and `recipes/draft/` the recipes still to review; both are left out of the book.
- `src/main.rs`: the command-line interface.
- `src/commands.rs`: the `list`, `show`, `book`, `draft` and `jsonld` commands.
- `src/source.rs`: reads and parses the recipe files.
- `src/format.rs`: turns a recipe into formatted text.
- `src/jsonld.rs`: turns a recipe into schema.org JSON-LD.
- `src/book.rs`: groups the recipes into chapters, in a fixed chapter order.
- `src/pdf/`: renders the PDF, including the front page, tables of contents, links and file size reduction.
- `fonts/`: the Inter font, under the SIL Open Font License.
- `release.toml`: settings for cargo-release.
