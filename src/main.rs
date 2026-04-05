use core::fmt;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::str::SplitWhitespace;

fn main() {
    let mut tasks = HashMap::new();

    match process_command("add milk", &mut tasks) {
        Ok(mes) => println!("{}", mes),
        Err(e) => println!("{}", e),
    }

    match process_command("done milk", &mut tasks) {
        Ok(mes) => println!("{}", mes),
        Err(e) => println!("{}", e),
    }

    match process_command("add egg", &mut tasks) {
        Ok(mes) => println!("{}", mes),
        Err(e) => println!("{}", e),
    }

    match process_command("add orange", &mut tasks) {
        Ok(mes) => println!("{}", mes),
        Err(e) => println!("{}", e),
    }

    match process_command("done egg orange", &mut tasks) {
        Ok(mes) => println!("{}", mes),
        Err(e) => println!("{}", e),
    }

    match process_command("list", &mut tasks) {
        Ok(mes) => println!("{}", mes),
        Err(e) => println!("{}", e),
    }

    match process_command("remove milk", &mut tasks) {
        Ok(mes) => println!("{}", mes),
        Err(e) => println!("{}", e),
    }
}

enum AppError {
    NotFound(String),
    AlreadyExists(String),
    InvalidInput(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::NotFound(e) => write!(f, "Cannot find item with name: {e}"),
            AppError::AlreadyExists(name) => write!(f, "Already exists: {name}"),
            AppError::InvalidInput(e) => write!(f, "{e}"),
        }
    }
}

#[derive(Debug)]
struct Task {
    done: bool,
}

fn process_command(input: &str, tasks: &mut HashMap<String, Task>) -> Result<String, AppError> {
    let (command, mut names) = parse_command(input)?;

    match command {
        "list" => {
            if tasks.is_empty() {
                return Ok("Tasks: (empty)".to_string());
            }

            let mut items: Vec<_> = tasks.iter().collect();
            items.sort_by_key(|(k, _)| *k);

            let result = items
                .iter()
                .map(|(k, v)| format!("- {} [{}]", k, if v.done { "done" } else { "todo" }))
                .collect::<Vec<_>>()
                .join("\n");

            Ok(format!("Tasks:\n{}", result))
        }
        _ => match command {
            "add" => {
                let name = names
                    .pop()
                    .ok_or(AppError::InvalidInput("Empty name".to_string()))?;

                match tasks.entry(name.to_string()) {
                    Entry::Vacant(e) => {
                        e.insert(Task { done: false });
                        Ok(format!("Added: {}", name))
                    }
                    Entry::Occupied(_) => Err(AppError::AlreadyExists(name.to_string())),
                }
            }
            "done" => {
                for name in &names {
                    if !tasks.contains_key(*name) {
                        return Err(AppError::NotFound((*name).to_string()));
                    }
                }

                let mut messages = Vec::new();

                for name in names {
                    match tasks.get_mut(name) {
                        Some(task) => {
                            task.done = true;
                            messages.push(format!("Done: {}", name));
                        }
                        None => return Err(AppError::NotFound(name.to_string())),
                    }
                }

                Ok(messages.join("\n"))
            }
            "remove" => {
                let name = names
                    .pop()
                    .ok_or(AppError::InvalidInput("Empty name".to_string()))?;

                if tasks.remove(name).is_some() {
                    Ok(format!("Removed: {}", name))
                } else {
                    Err(AppError::NotFound(name.to_string()))
                }
            }
            _ => unreachable!(),
        },
    }
}

fn parse_command(input: &str) -> Result<(&str, Vec<&str>), AppError> {
    let mut parts = input.split_whitespace();

    let command = parts
        .next()
        .ok_or(AppError::InvalidInput("Missing command".to_string()))?;

    match command {
        "list" => {
            if parts.next().is_some() {
                return Err(AppError::InvalidInput(
                    "Too many arguments for list".to_string(),
                ));
            }
            Ok((command, vec![]))
        }
        "done" => {
            let names: Vec<&str> = parts.collect();

            if names.is_empty() {
                return Err(AppError::InvalidInput("Missing item".to_string()));
            }

            Ok((command, names))
        }
        "add" | "remove" => {
            let name = read_name(&mut parts)?;

            if parts.next().is_some() {
                return Err(AppError::InvalidInput("Too many arguments".to_string()));
            }

            Ok((command, vec![name]))
        }
        _ => Err(AppError::InvalidInput(
            "Unknown command: ".to_string() + command,
        )),
    }
}

fn read_name<'a>(parts: &mut SplitWhitespace<'a>) -> Result<&'a str, AppError> {
    parts
        .next()
        .ok_or(AppError::InvalidInput("Missing item".to_string()))
}
