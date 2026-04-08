use crate::command::{Command, parse_command};
use crate::error::AppError;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::time::{SystemTime, UNIX_EPOCH};

pub trait Clock {
    fn now(&self) -> Result<u64, AppError>;
}

pub struct AppClock();

impl Clock for AppClock {
    fn now(&self) -> Result<u64, AppError> {
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(n) => Ok(n.as_secs()),
            Err(e) => Err(AppError::SystemError(e.to_string())),
        }
    }
}

#[derive(Debug)]
pub struct Task {
    name: String,
    pub done: bool,
    created_at: u64,
}

pub struct App<C: Clock> {
    tasks: HashMap<String, Task>,
    clock: C,
}

impl<C: Clock> App<C> {
    pub fn new(clock: C) -> Self {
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

    pub fn execute_command(&mut self, input: &str) {
        match self.process_command(input) {
            Ok(mes) => println!("{}", mes),
            Err(e) => println!("{}", e),
        }
    }

    pub fn with_two_tasks<F>(&mut self, a: &str, b: &str, f: F) -> Result<(), AppError>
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

pub fn get_task_names<C: Clock>(app: &App<C>) -> Vec<&str> {
    app.tasks.values().map(|t| t.name.as_str()).collect()
}
