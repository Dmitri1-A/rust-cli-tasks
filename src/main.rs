use core::fmt;
use std::collections::HashMap;
use std::collections::hash_map::Entry;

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

    match process_command("done egg", &mut tasks) {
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
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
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
    let (command, name) = parse_command(input)?;

    match command {
        "list" => {
            if tasks.is_empty() {
                return Ok("Tasks: (empty)".to_string());
            }

            let result = tasks
                .iter()
                .map(|(k, v)| format!("- {} [{}]", k, if v.done { "done" } else { "todo" }))
                .collect::<Vec<_>>()
                .join("\n");

            Ok(format!("Tasks:\n{}", result))
        }
        _ => {
            let name = name.ok_or(AppError::InvalidInput("Empty name".to_string()))?;
            match command {
                "add" => match tasks.entry(name.to_string()) {
                    Entry::Vacant(e) => {
                        e.insert(Task { done: false });
                        Ok(format!("Added: {}", name))
                    }
                    Entry::Occupied(_) => Err(AppError::AlreadyExists(name.to_string())),
                },
                "done" => match tasks.get_mut(name) {
                    Some(task) => {
                        task.done = true;
                        Ok(format!("Done: {}", name))
                    }
                    None => Err(AppError::NotFound(name.to_string())),
                },
                "remove" => {
                    if tasks.remove(name).is_some() {
                        Ok(format!("Removed: {}", name))
                    } else {
                        Err(AppError::NotFound(name.to_string()))
                    }
                }
                _ => unreachable!(),
            }
        }
    }
}

fn parse_command(input: &str) -> Result<(&str, Option<&str>), AppError> {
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
            Ok((command, None))
        }
        "add" | "done" | "remove" => {
            let name = parts
                .next()
                .ok_or(AppError::InvalidInput("Missing item".to_string()))?;

            if parts.next().is_some() {
                return Err(AppError::InvalidInput("Too many arguments".to_string()));
            }

            Ok((command, Some(name)))
        }
        _ => Err(AppError::InvalidInput("Unknown command".to_string())),
    }
}
