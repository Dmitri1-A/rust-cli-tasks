use core::fmt;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::str::SplitWhitespace;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let mut app = App::new(AppClock {});

    app.execute_command("add milk");
    app.execute_command("done milk");
    app.execute_command("add egg");
    app.execute_command("add orange");
    app.execute_command("done egg orange");
    app.execute_command("list");
    app.execute_command("remove milk");

    if let Err(e) = app.with_two_tasks("egg", "orange", |t_a, t_b| {
        t_a.done = true;
        t_b.done = true;
    }) {
        println!("{}", e);
    }

    println!("tasks: {:?}", get_task_names(&app));
}

trait Clock {
    fn now(&self) -> Result<u64, AppError>;
}

struct AppClock();

impl Clock for AppClock {
    fn now(&self) -> Result<u64, AppError> {
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(n) => Ok(n.as_secs()),
            Err(e) => Err(AppError::SystemError(e.to_string())),
        }
    }
}

struct App<C: Clock> {
    tasks: HashMap<String, Task>,
    clock: C,
}

impl<C: Clock> App<C> {
    fn new(clock: C) -> Self {
        Self {
            tasks: HashMap::new(),
            clock,
        }
    }

    fn process_command(&mut self, input: &str) -> Result<String, AppError> {
        let command = parse_command(input)?;

        match command {
            Command::List => {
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
                Command::Add(name) => {
                    let created_at = self.clock.now()?;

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
                Command::Done(names) => {
                    let mut messages = Vec::new();

                    for name in &names {
                        if !self.tasks.contains_key(name) {
                            return Err(AppError::NotFound(name.to_string()));
                        }
                    }

                    for name in names {
                        self.tasks.get_mut(&name).unwrap().done = true;
                        messages.push(format!("Done: {}", name));
                    }

                    Ok(messages.join("\n"))
                }
                Command::Remove(name) => {
                    if self.tasks.remove(&name).is_some() {
                        Ok(format!("Removed: {}", name))
                    } else {
                        Err(AppError::NotFound(name.to_string()))
                    }
                }
                _ => unreachable!(),
            },
        }
    }

    fn execute_command(&mut self, input: &str) {
        match self.process_command(input) {
            Ok(mes) => println!("{}", mes),
            Err(e) => println!("{}", e),
        }
    }

    fn with_two_tasks<F>(&mut self, a: &str, b: &str, f: F) -> Result<(), AppError>
    where
        F: FnOnce(&mut Task, &mut Task),
    {
        if a == b {
            return Err(AppError::InvalidInput("Same task".into()));
        }

        if !self.tasks.contains_key(a) {
            return Err(AppError::NotFound(a.to_string()));
        }

        if !self.tasks.contains_key(b) {
            return Err(AppError::NotFound(b.to_string()));
        }

        let mut task_a = self.tasks.remove(a).unwrap();
        let mut task_b = self.tasks.remove(b).unwrap();

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            f(&mut task_a, &mut task_b);
        }));

        self.tasks.insert(a.to_string(), task_a);
        self.tasks.insert(b.to_string(), task_b);

        if result.is_err() {
            return Err(AppError::SystemError("Panic in closure".into()));
        }

        Ok(())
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

enum Command {
    Add(String),
    Done(Vec<String>),
    Remove(String),
    List,
}

fn parse_command(input: &str) -> Result<Command, AppError> {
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
            Ok(Command::List)
        }
        "done" => {
            let names: Vec<String> = parts.map(|n| n.to_string()).collect();

            if names.is_empty() {
                return Err(AppError::InvalidInput("Missing item".to_string()));
            }

            Ok(Command::Done(names))
        }
        "add" | "remove" => {
            let name = read_name(&mut parts)?;

            if parts.next().is_some() {
                return Err(AppError::InvalidInput("Too many arguments".to_string()));
            }

            if command == "add" {
                Ok(Command::Add(name.to_string()))
            } else {
                Ok(Command::Remove(name.to_string()))
            }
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

fn get_task_names<C: Clock>(app: &App<C>) -> Vec<&str> {
    app.tasks.values().map(|t| t.name.as_str()).collect()
}
