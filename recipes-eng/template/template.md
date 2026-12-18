---
# Field names follow https://schema.org/Recipe. The chapter is the folder
# this file is in, e.g. recipes-eng/dinner/.
name: recipe name
author: Hugo van Kessel
recipeCategory: dinner  # same as the folder: no heading; otherwise e.g. pasta
recipeCuisine: italian
dateCreated: YYYY-MM-DD
dateModified: YYYY-MM-DD
image:

tool:
  - first tool
  - second tool

totalTime: PT30M  # ISO 8601 duration: PT10M = 10 minutes, PT1H30M = 1.5 hours
recipeYield: 4 servings  # e.g. 1 serving, 4 servings (250 ml)

# Only these schema.org diets: GlutenFreeDiet, LowLactoseDiet, VeganDiet,
# VegetarianDiet, HalalDiet, KosherDiet, HinduDiet, LowSaltDiet, LowFatDiet,
# LowCalorieDiet, DiabeticDiet. Remove the list if none apply.
suitableForDiet:
  - VegetarianDiet

recipeIngredient:
  - 150 g ingredient with an amount
  - 1 onion
  - 1 tbsp ingredient (optional)
  - Salt (adjust to taste)
---

# Recipe Name

## Description

One sentence that describes the dish and its main ingredients.

## Instructions

1. First step.
2. Second step.
3. Third step.

## Notes

- Tip that makes the recipe succeed.
- Tip on consistency, storage or serving.

## Variations

- Ingredient swap.
- Lighter or richer version.
