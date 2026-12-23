//! Every file under cases/ is a case: a module, and an arm of `case`, by the model its `state` is given.
use std::{env, fs, path::Path};

fn main() {
    println!("cargo::rerun-if-changed=cases");
    let root = env::var("CARGO_MANIFEST_DIR").unwrap();
    let (mut modules, mut arms) = (String::new(), String::new());
    for category in ["plane", "space", "assembly"] {
        let mut files: Vec<_> = fs::read_dir(Path::new(&root).join("cases").join(category)).unwrap()
            .map(|file| file.unwrap().path()).filter(|file| file.extension().is_some_and(|e| e == "rs")).collect();
        files.sort();
        for file in files {
            let name = file.file_stem().unwrap().to_str().unwrap();
            let text = fs::read_to_string(&file).unwrap();
            let model = ["Plane", "Space", "Assembly"].into_iter()
                .find(|model| text.contains(&format!("pub fn state(s: &mut {model})")))
                .unwrap_or_else(|| panic!("{name} has no `pub fn state(s: &mut Plane)`, or Space, or Assembly"));
            let module = format!("{category}_{name}");
            modules += &format!("#[path = {file:?}]\nmod {module};\n");
            arms += &format!("        \"{category}/{}\" => Case::{model}({module}::state),\n", name.replace('_', "-"));
        }
    }
    let text = format!("{modules}\npub fn case(id: &str) -> Option<Case> {{\n    Some(match id {{\n{arms}        \
                        _ => return None,\n    }})\n}}\n");
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("cases.rs"), text).unwrap();
}
