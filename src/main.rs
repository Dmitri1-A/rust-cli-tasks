use core::fmt;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::str::SplitWhitespace;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let mut app = App::new();

    app.execute_command("add milk");
    app.execute_command("done milk");
    app.execute_command("add egg");
    app.execute_command("add orange");
    app.execute_command("done egg orange");
    app.execute_command("list");
    app.execute_command("remove milk");
}

struct App {
    tasks: HashMap<String, Task>,
}

impl App {
    fn new() -> Self {
        Self {
            tasks: HashMap::new(),
        }
    }

    fn process_command(&mut self, input: &str) -> Result<String, AppError> {
        let (command, mut names) = parse_command(input)?;

        match command {
            "list" => {
                if self.tasks.is_empty() {
                    return Ok("Tasks: (empty)".to_string());
                }

                let mut items: Vec<_> = self.tasks.iter().collect();
                items.sort_by_key(|(k, _)| *k);

                let result = items
                    .iter()
                    .map(|(_, v)| {
                        format!(
                            "- {} [{}] - {}",
                            v.name,
                            if v.done { "done" } else { "todo" },
                            v.created_at
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n");

                Ok(format!("self.tasks:\n{}", result))
            }
            _ => match command {
                "add" => {
                    let name = names
                        .pop()
                        .ok_or(AppError::InvalidInput("Empty name".to_string()))?;

                    let created_at = match SystemTime::now().duration_since(UNIX_EPOCH) {
                        Ok(n) => n.as_secs(),
                        Err(e) => return Err(AppError::SystemError(e.to_string())),
                    };

                    match self.tasks.entry(name.to_string()) {
                        Entry::Vacant(e) => {
                            e.insert(Task {
                                done: false,
                                name: name.to_string(),
                                created_at,
                            });
                            Ok(format!("Added: {}", name))
                        }
                        Entry::Occupied(_) => Err(AppError::AlreadyExists(name.to_string())),
                    }
                }
                "done" => {
                    for name in &names {
                        if !self.tasks.contains_key(*name) {
                            return Err(AppError::NotFound((*name).to_string()));
                        }
                    }

                    let mut messages = Vec::new();

                    for name in names {
                        match self.tasks.get_mut(name) {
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

                    if self.tasks.remove(name).is_some() {
                        Ok(format!("Removed: {}", name))
                    } else {
                        Err(AppError::NotFound(name.to_string()))
                    }
                }
                _ => unreachable!(),
            },
        }
    }

    fn execute_command(&mut self, input: &str) -> () {
        match self.process_command(input) {
            Ok(mes) => println!("{}", mes),
            Err(e) => println!("{}", e),
        }
    }
}

enum AppError {
    NotFound(String),
    AlreadyExists(String),
    InvalidInput(String),
    SystemError(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::NotFound(e) => write!(f, "Cannot find item with name: {e}"),
            AppError::AlreadyExists(name) => write!(f, "Already exists: {name}"),
            AppError::InvalidInput(e) => write!(f, "{e}"),
            AppError::SystemError(e) => write!(f, "{e}"),
        }
    }
}

#[derive(Debug)]
struct Task {
    name: String,
    done: bool,
    created_at: u64,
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
