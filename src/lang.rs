//! The fixed wording of the book in each language: titles, labels, chapter
//! names, diet labels and month names. Recipe text comes from the recipe
//! files themselves.

pub struct Lang {
    /// ISO 639-1 code, for JSON-LD `inLanguage`.
    pub code: &'static str,
    /// Book title on the front page.
    pub title: &'static str,
    /// File name of the PDF.
    pub file: &'static str,
    pub version: &'static str,
    pub contents: &'static str,
    pub recipes: &'static str,
    pub chapter: &'static str,
    pub ingredients: &'static str,
    pub equipment: &'static str,
    /// "By" before the author's name.
    pub by: &'static str,
    /// Singular and plural.
    pub minute: (&'static str, &'static str),
    pub hour: (&'static str, &'static str),
    /// Markdown headings that hold the description and the steps.
    pub description: &'static str,
    pub instructions: &'static str,
    pub months: [&'static str; 12],
    /// Chapter titles by folder name. Other chapters use the folder name.
    pub chapters: &'static [(&'static str, &'static str)],
    /// Labels for the schema.org diets.
    pub diets: &'static [(&'static str, &'static str)],
}

impl Lang {
    /// Title of the chapter in folder `slug`, e.g. `dinner` -> "Dinner".
    pub fn chapter_title(&self, slug: &str) -> String {
        self.chapters
            .iter()
            .find(|(s, _)| *s == slug)
            .map(|(_, t)| t.to_string())
            .unwrap_or_else(|| crate::format::capitalize(&slug.replace(['-', '_'], " ")))
    }

    pub fn diet(&self, name: &str) -> Option<&'static str> {
        self.diets.iter().find(|(d, _)| *d == name).map(|(_, label)| *label)
    }
}

pub const ENGLISH: Lang = Lang {
    code: "en",
    title: "Cookbook",
    file: "cookbook.pdf",
    version: "Version",
    contents: "Contents",
    recipes: "Recipes",
    chapter: "Chapter",
    ingredients: "Ingredients",
    equipment: "Equipment",
    by: "By",
    minute: ("minute", "minutes"),
    hour: ("hour", "hours"),
    description: "Description",
    instructions: "Instructions",
    months: [
        "January", "February", "March", "April", "May", "June", "July", "August", "September", "October",
        "November", "December",
    ],
    chapters: &[("sauces-dressings-dips", "Sauces, Dressings and Dips")],
    diets: &[
        ("DiabeticDiet", "Diabetic"),
        ("GlutenFreeDiet", "Gluten-free"),
        ("HalalDiet", "Halal"),
        ("HinduDiet", "Hindu"),
        ("KosherDiet", "Kosher"),
        ("LowCalorieDiet", "Low-calorie"),
        ("LowFatDiet", "Low-fat"),
        ("LowLactoseDiet", "Low-lactose"),
        ("LowSaltDiet", "Low-salt"),
        ("VeganDiet", "Vegan"),
        ("VegetarianDiet", "Vegetarian"),
    ],
};

pub const DUTCH: Lang = Lang {
    code: "nl",
    title: "Kookboek",
    file: "kookboek.pdf",
    version: "Versie",
    contents: "Inhoud",
    recipes: "Recepten",
    chapter: "Hoofdstuk",
    ingredients: "Ingrediënten",
    equipment: "Benodigdheden",
    by: "Door",
    minute: ("minuut", "minuten"),
    hour: ("uur", "uur"),
    description: "Beschrijving",
    instructions: "Bereiding",
    months: [
        "januari", "februari", "maart", "april", "mei", "juni", "juli", "augustus", "september", "oktober",
        "november", "december",
    ],
    chapters: &[
        ("breakfast", "Ontbijt"),
        ("lunch", "Lunch"),
        ("dinner", "Diner"),
        ("desserts", "Desserts"),
        ("salads", "Salades"),
        ("soups", "Soepen"),
        ("drinks", "Dranken"),
        ("baking", "Bakken"),
        ("sauces-dressings-dips", "Sauzen, dressings en dips"),
        ("basics", "Basisrecepten"),
    ],
    diets: &[
        ("DiabeticDiet", "Diabetisch"),
        ("GlutenFreeDiet", "Glutenvrij"),
        ("HalalDiet", "Halal"),
        ("HinduDiet", "Hindoeïstisch"),
        ("KosherDiet", "Koosjer"),
        ("LowCalorieDiet", "Caloriearm"),
        ("LowFatDiet", "Vetarm"),
        ("LowLactoseDiet", "Lactosearm"),
        ("LowSaltDiet", "Zoutarm"),
        ("VeganDiet", "Veganistisch"),
        ("VegetarianDiet", "Vegetarisch"),
    ],
};
