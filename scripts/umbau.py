import pathlib
p = pathlib.Path('src-tauri/src/pipeline.rs')
s = p.read_text()
old = '"makesmdh", "-s", &p.project.display_name, "-l", &p.project.description,\n        "-p", &p.project.author,'
new = '"makesmdh", "-s", &p.project.display_name,\n        "-l", or(&p.project.description, &p.project.display_name),\n        "-p", or(&p.project.author, "Unbekannt"),'
assert old in s
s = s.replace(old, new)
s = s.replace('fn package(\n', '/// bannertool lehnt leere Texte ab.\nfn or<\'a>(value: &\'a str, fallback: &\'a str) -> &\'a str {\n    if value.trim().is_empty() { fallback } else { value }\n}\n\nfn package(\n', 1)
p.write_text(s)
