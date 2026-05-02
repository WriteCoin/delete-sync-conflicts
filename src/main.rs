use std::{env, fs, path::Path};

use walkdir::{DirEntry, WalkDir};

#[derive(Debug)]
enum Mode {
    Preview,
    Delete,
}

fn remove_entry(entry: &DirEntry) -> bool {
    if let Err(e) = fs::remove_file(&entry.path()) {
        if entry.path().is_dir() {
            if let Err(e) = fs::remove_dir_all(&entry.path()) {
                eprintln!(
                    "Не удалось удалить директорию {}: {}",
                    entry.path().display(),
                    e
                );
                return false;
            }
        } else {
            eprintln!("Не удалось удалить файл {}: {}", entry.path().display(), e);
            return false;
        }
    }
    return true;
}

fn print_entry(entry: &DirEntry) -> bool {
    if entry.path().is_dir() {
        println!("Папка к удалению: {}", entry.path().display());
    } else {
        println!("Файл к удалению: {}", entry.path().display());
    }
    false
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!(
            "Использование: {} <путь_к_папке> --preview/--delete",
            args[0]
        );
        std::process::exit(1);
    }

    let start_path = Path::new(&args[1]);

    if !start_path.exists() {
        eprintln!("Путь '{}' не существует", args[1]);
        std::process::exit(1);
    }

    if !start_path.is_dir() {
        eprintln!("'{}' не является директорией", args[1]);
        std::process::exit(1);
    }

    let mode = if args.len() < 3 {
        Mode::Preview
    } else {
        match args[2].as_str() {
            "--preview" => Mode::Preview,
            "--delete" => Mode::Delete,
            _ => Mode::Preview,
        }
    };

    let pattern = ".sync-conflict-2026";
    let mut count = 0;

    let walker = WalkDir::new(start_path).into_iter();
    for entry in walker {
        let entry = entry.unwrap();
        let file_name = entry.file_name().to_string_lossy();

        if file_name.contains(pattern) {
            if let Mode::Preview = mode {
                print_entry(&entry);
            } else {
                remove_entry(&entry);
                println!("Удалено: {}", entry.path().display());
            }
            count += 1;
        }
    }

    if let Mode::Delete = mode {
        println!("Всего удалено файлов/директорий: {}", count);
    } else {
        println!("Всего файлов/директорий: {}", count);
    }
}
