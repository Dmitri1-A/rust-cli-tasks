use crate::error::AppError;
use std::str::SplitWhitespace;

pub enum Command {
    Add(String),
    Done(Vec<String>),
    Remove(String),
    List,
}

pub fn parse_command(input: &str) -> Result<Command, AppError> {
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
