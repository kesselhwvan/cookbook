# Contributing

This is a personal cookbook, but suggestions are welcome. Open an issue to suggest a recipe or report a mistake, or open a pull request to add or change a recipe yourself.

## Adding a recipe

1. Copy `recipes-eng/template/template.md` into the folder of the chapter where the recipe belongs, for example `recipes-eng/soups/`.
2. Name the file after the recipe, in lowercase with hyphens, for example `red-lentil-soup.md`. Every file name must be unique across all chapters.
3. Fill in the fields at the top and the sections below them. Remove the fields and lines you don't need. The field names follow [schema.org/Recipe](https://schema.org/Recipe), and the template explains each one.
4. Set `recipeCategory:` to the name of the chapter folder, or to a subheading within the chapter, such as `pasta` in the dinner chapter. The folder itself decides the chapter.
5. Write in English and leave out special characters such as accents (`pina colada`, not `piña colada`).
6. Build the book locally and check that the recipe looks right (see [Building the book locally](#building-the-book-locally)).
7. Open a pull request.

Recipes are sorted automatically by category and title, so their order in the book does not depend on the file name.

## Translating into Dutch

The English recipes in `recipes-eng/` are the source. Their Dutch translations live in `recipes-nl/`, at the same path and with the same file name, for example `recipes-nl/soups/red-lentil-soup.md`. A translation keeps the same fields and translates the text: name, category, cuisine, tools, yield, ingredients and the sections (Beschrijving, Bereiding, Tips, Variaties). Its last field, `sourceFingerprint`, records which version of the English file it was translated from.

To see which recipes still need a translation, or changed in English since they were translated:

```bash
cargo run -- diff
```

It lists each missing or outdated recipe with the fingerprint of its current English file. After translating or updating a recipe, set its `sourceFingerprint` to that value. The draft recipes are not checked.

## Reviewing draft recipes

`recipes-eng/draft/` holds recipes that are written but not yet reviewed, in the same chapter folders as the book, for example `recipes-eng/draft/soups/`. They are left out of the book. To accept one, check it, fill in `author:`, and move the file to the same chapter folder in `recipes-eng/`.

To see all draft recipes as a PDF of their own:

```bash
cargo run -- draft  # build draft.pdf
```

## Development

The cookbook is built by a small Rust program that reads the Markdown recipes in `recipes-eng/` and `recipes-nl/` and turns them into two PDFs, in English and Dutch, with clickable tables of contents.

### Setup

Install Rust with [rustup](https://rustup.rs). The code uses the 2024 edition, so Rust 1.85 or newer is needed.

Clone the repository and go into it:

```bash
git clone https://github.com/kesselhwvan/cookbook.git
cd cookbook
```

### Building the book locally

```bash
cargo run -- make                   # make cookbook.pdf (English) and kookboek.pdf (Dutch)
cargo run -- make -o ~/Desktop      # make both somewhere else
cargo run -- diff                   # list recipes not yet translated into Dutch
cargo run -- draft                  # build draft.pdf from recipes-eng/draft/
cargo run -- list                   # list all recipes
cargo run -- show red-lentil-soup   # show one recipe, by file name
cargo run -- jsonld                 # write schema.org JSON-LD files to jsonld/en/ and jsonld/nl/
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

Each release commits and tags the new version. A GitHub workflow then builds both PDFs and the JSON-LD files and publishes them as a release with generated release notes.

### Project layout

- `recipes-eng/`: one folder per chapter with the English recipes. `recipes-eng/template/` holds the template and `recipes-eng/draft/` the recipes still to review; both are left out of the book.
- `recipes-nl/`: the Dutch translations, in the same folders.
- `src/lang.rs`: the fixed wording of the book in English and Dutch, such as chapter titles and labels.
- `src/main.rs`: the command-line interface.
- `src/commands.rs`: the `make`, `diff`, `draft`, `list`, `show` and `jsonld` commands.
- `src/source.rs`: reads and parses the recipe files.
- `src/format.rs`: turns a recipe into formatted text.
- `src/jsonld.rs`: turns a recipe into schema.org JSON-LD.
- `src/book.rs`: groups the recipes into chapters, in a fixed chapter order.
- `src/pdf/`: renders the PDF, including the front page, tables of contents, links and file size reduction.
- `fonts/`: the Inter font, under the SIL Open Font License.
- `release.toml`: settings for cargo-release.
