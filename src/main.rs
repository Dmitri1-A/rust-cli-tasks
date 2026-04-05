fn main() {
    let mut tasks = Vec::new();

    match process_command("add milk", &mut tasks) {
        Ok(mes) => println!("{}", mes),
        Err(e) => println!("{}", e),
    }

    match process_command("done milk", &mut tasks) {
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

    println!("end of programm: {:?}", tasks)
}

#[derive(Debug)]
struct Task {
    name: String,
    done: bool,
}

fn process_command(input: &str, tasks: &mut Vec<Task>) -> Result<String, String> {
    let (command, name) = parse_command(input)?;

    match command {
        "list" => {
            if tasks.is_empty() {
                return Ok("Tasks: (empty)".to_string());
            }

            let result = tasks
                .iter()
                .map(|t| format!("- {} [{}]", t.name, if t.done { "done" } else { "todo" }))
                .collect::<Vec<_>>()
                .join("\n");

            Ok(format!("Tasks:\n{}", result))
        }

        "add" => {
            let name = name.ok_or("Empty name")?;

            if tasks.iter().any(|x| x.name == name) {
                return Err(format!("Already exists: {}", name));
            }
            tasks.push(Task {
                name: name.to_string(),
                done: false,
            });
            Ok(format!("{} {}", command, name))
        }
        "done" => {
            let name = name.ok_or("Empty name")?;

            let task =
                find_task(tasks, name).ok_or(format!("Cannot find item with name {}", name))?;

            task.done = true;

            Ok(format!("{} {}", command, name))
        }
        "remove" => {
            let name = name.ok_or("Empty name")?;
            let before = tasks.len();
            tasks.retain(|x| x.name != name);

            if tasks.len() == before {
                Err(format!("Cannot find item with name {}", name))
            } else {
                Ok(format!("Removed: {}", name))
            }
        }
        _ => unreachable!(),
    }
}

fn parse_command(input: &str) -> Result<(&str, Option<&str>), &'static str> {
    let mut parts = input.split_whitespace();

    let command = parts.next().ok_or("Missing command")?;

    match command {
        "list" => {
            if parts.next().is_some() {
                return Err("Too many arguments for list");
            }
            Ok((command, None))
        }
        "add" | "done" | "remove" => {
            let name = parts.next().ok_or("Missing item")?;

            if parts.next().is_some() {
                return Err("Too many arguments");
            }

            Ok((command, Some(name)))
        }
        _ => Err("Unknown command"),
    }
}

fn find_task<'a>(tasks: &'a mut [Task], name: &str) -> Option<&'a mut Task> {
    tasks.iter_mut().find(|x| x.name == name)
}
