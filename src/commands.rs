use std::fs;

pub fn list_recipes() {
    for entry in fs::read_dir("recipes").expect("no recipes folder") {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "md") {
            println!("{}", path.file_stem().unwrap().to_string_lossy());
        }
    }
}

pub fn show_recipe(name: &str) {
    let text = fs::read_to_string(format!("recipes/{name}.md")).expect("recipe not found");
    println!("{text}");
}
