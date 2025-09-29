use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    let mut recursive = false;
    let mut overwrite = false;
    let mut paths = Vec::new();

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-r" => recursive = true,
            "-o" | "--overwrite" => overwrite = true,
            path => paths.push(path.to_string()),
        }
        i += 1;
    }

    if paths.is_empty() {
        if let Err(e) = process_stdin() {
            eprintln!("trailfix: stdin: {e}");
            process::exit(1);
        }
    } else {
        for path in paths {
            if let Err(e) = process_path(&path, recursive, overwrite) {
                eprintln!("trailfix: {path}: {e}");
                process::exit(1);
            }
        }
    }
}

fn process_path(path: &str, recursive: bool, overwrite: bool) -> io::Result<()> {
    let path_obj = Path::new(path);

    if path_obj.is_file() {
        process_file(path_obj, overwrite)
    } else if path_obj.is_dir() {
        process_directory(path_obj, recursive, overwrite)
    } else {
        Err(io::Error::new(io::ErrorKind::NotFound, "not found"))
    }
}

fn process_directory(dir: &Path, recursive: bool, overwrite: bool) -> io::Result<()> {
    let entries = fs::read_dir(dir)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            process_file(&path, overwrite)?;
        } else if recursive && path.is_dir() {
            process_directory(&path, recursive, overwrite)?;
        }
    }

    Ok(())
}

fn process_file(path: &Path, overwrite: bool) -> io::Result<()> {
    let content = fs::read_to_string(path)?;
    let fixed = fix_content(&content);

    if overwrite {
        fs::write(path, fixed)?;
    } else {
        io::stdout().write_all(fixed.as_bytes())?;
    }

    Ok(())
}

fn process_stdin() -> io::Result<()> {
    let mut content = String::new();
    io::stdin().read_to_string(&mut content)?;
    let fixed = fix_content(&content);
    io::stdout().write_all(fixed.as_bytes())?;
    Ok(())
}

fn fix_content(content: &str) -> String {
    let mut lines: Vec<&str> = content.lines().collect();

    while let Some(last) = lines.last() {
        if last.trim().is_empty() {
            lines.pop();
        } else {
            break;
        }
    }

    let trimmed_lines: Vec<String> = lines.iter().map(|line| {
        let trimmed = line.trim_end();
        trimmed.to_string()
    }).collect();

    let mut result = trimmed_lines.join("\n");
    if !result.is_empty() {
        result.push('\n');
    }
    result
}