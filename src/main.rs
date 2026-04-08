mod app;
mod command;
mod error;

use crate::app::{App, AppClock, get_task_names};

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
