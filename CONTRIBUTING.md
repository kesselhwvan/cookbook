# Contributing

This is a personal cookbook, but suggestions are welcome. Open an issue to suggest a recipe or report a mistake, or open a pull request to add or change a recipe yourself.

## Adding a recipe

1. Copy `recipes/template/template.md` into the folder of the chapter where the recipe belongs, for example `recipes/soups/`.
2. Name the file after the recipe, in lowercase with hyphens, for example `red-lentil-soup.md`. Every file name must be unique across all chapters.
3. Fill in the fields at the top and the sections below them. Remove the fields and lines you don't need.
4. Set `chapter:` to the name of the chapter folder. Set `category:` to the same name, or to a subheading within the chapter, such as `pasta` in the dinner chapter.
5. Write in English and leave out special characters such as accents (`pina colada`, not `piña colada`).
6. Build the book locally and check that the recipe looks right (see [DEVELOPMENT.md](DEVELOPMENT.md)).
7. Open a pull request.

Recipes are sorted automatically by category and title, so their order in the book does not depend on the file name.

## Changing the code

See [DEVELOPMENT.md](DEVELOPMENT.md) for how to build, check and release the cookbook.
