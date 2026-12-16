use std::{env, fs, process};

#[derive(Clone)]
enum Value { Str(String), Int(String), Bool(String) }

fn ident(s: &str) -> bool {
    let mut c = s.chars();
    matches!(c.next(), Some(x) if x.is_ascii_alphabetic() || x == '_')
        && c.all(|x| x.is_ascii_alphanumeric() || x == '_')
}
fn py_str(s: &str) -> String { format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'")) }
fn rust_str(s: &str) -> String { format!("{:?}", s) }
fn cpp_str(s: &str) -> String { format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")) }

fn compile(source: &str, target: &str) -> Result<String, String> {
    let mut vars: Vec<(String, Value)> = Vec::new();
    let mut out = String::new();
    let mut cpp_started = false;
    for (idx, raw) in source.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') { continue; }

        if let Some(rest) = line.strip_prefix("p,") {
            let value = rest.trim();
            if value.starts_with('"') && value.ends_with('"') && value.len() >= 2 {
                let s = &value[1..value.len()-1];
                match target {
                    "rust" => out.push_str(&format!("println!({});\n", rust_str(s))),
                    "cpp" => { if !cpp_started { out.push_str("#include <iostream>\n#include <string>\n\nint main() {\n"); cpp_started = true; } out.push_str(&format!("    std::cout << {} << std::endl;\n", cpp_str(s))); },
                    "python" => out.push_str(&format!("print({})\n", py_str(s))),
                    _ => return Err("Unknown target. Choose rust, cpp, or python.".into()),
                }
                continue;
            }
            if ident(value) {
                let found = vars.iter().rev().find(|(n,_)| n == value).map(|(_,v)| v.clone())
                    .ok_or_else(|| format!("Line {}: unknown variable '{}'.", line_no, value))?;
                match target {
                    "rust" => out.push_str(&format!("println!(\"{{}}\", {});\n", value)),
                    "cpp" => { if !cpp_started { out.push_str("#include <iostream>\n#include <string>\n\nint main() {\n"); cpp_started = true; } out.push_str(&format!("    std::cout << {} << std::endl;\n", value)); },
                    "python" => out.push_str(&format!("print({})\n", value)),
                    _ => return Err("Unknown target. Choose rust, cpp, or python.".into()),
                }
                let _ = found;
                continue;
            }
            return Err(format!("Line {}: expected a quoted string or variable after 'p,'.", line_no));
        }

        if let Some((name, rhs)) = line.split_once('=') {
            let name = name.trim();
            let rhs = rhs.trim();
            if !ident(name) { return Err(format!("Line {}: invalid variable name '{}'.", line_no, name)); }
            let value = if rhs.starts_with('"') && rhs.ends_with('"') && rhs.len() >= 2 {
                Value::Str(rhs[1..rhs.len()-1].to_string())
            } else if rhs == "true" || rhs == "false" {
                Value::Bool(rhs.to_string())
            } else if rhs.parse::<i64>().is_ok() || rhs.parse::<f64>().is_ok() {
                Value::Int(rhs.to_string())
            } else { return Err(format!("Line {}: unsupported value '{}'. Use a string, number, or boolean.", line_no, rhs)); };

            match (&value, target) {
                (Value::Str(s), "rust") => out.push_str(&format!("let mut {} = String::from({});\n", name, rust_str(s))),
                (Value::Int(n), "rust") | (Value::Bool(n), "rust") => out.push_str(&format!("let mut {} = {};\n", name, n)),
                (Value::Str(s), "cpp") => { if !cpp_started { out.push_str("#include <iostream>\n#include <string>\n\nint main() {\n"); cpp_started = true; } out.push_str(&format!("    std::string {} = {};\n", name, cpp_str(s))); },
                (Value::Int(n), "cpp") | (Value::Bool(n), "cpp") => { if !cpp_started { out.push_str("#include <iostream>\n#include <string>\n\nint main() {\n"); cpp_started = true; } out.push_str(&format!("    auto {} = {};\n", name, n)); },
                (Value::Str(s), "python") => out.push_str(&format!("{} = {}\n", name, py_str(s))),
                (Value::Int(n), "python") | (Value::Bool(n), "python") => out.push_str(&format!("{} = {}\n", name, n)),
                _ => return Err("Unknown target. Choose rust, cpp, or python.".into()),
            }
            vars.push((name.to_string(), value));
            continue;
        }

        return Err(format!("Line {}: unsupported statement in MVP compiler: '{}'. See SPECIFICATION.md for planned syntax.", line_no, line));
    }
    if target == "cpp" && cpp_started { out.push_str("    return 0;\n}\n"); }
    if out.is_empty() { return Err("No supported statements found.".into()); }
    Ok(out)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 4 || args[1] != "build" {
        eprintln!("Zyron compiler (early MVP)\nUsage: zyron build <file.zy> --target <rust|cpp|python> [-o output]");
        process::exit(2);
    }
    let input = &args[2];
    let target_pos = args.iter().position(|x| x == "--target");
    let target = target_pos.and_then(|i| args.get(i+1)).map(String::as_str).unwrap_or("python");
    let source = fs::read_to_string(input).unwrap_or_else(|e| { eprintln!("Cannot read {}: {}", input, e); process::exit(1) });
    match compile(&source, target) {
        Ok(code) => {
            if let Some(i) = args.iter().position(|x| x == "-o") {
                if let Some(path) = args.get(i+1) {
                    fs::write(path, code).unwrap_or_else(|e| { eprintln!("Cannot write {}: {}", path, e); process::exit(1) });
                    println!("Generated {}", path);
                    return;
                }
            }
            print!("{}", code);
        }
        Err(e) => { eprintln!("Zyron error: {}", e); process::exit(1); }
    }
}
