use std::io::Stdin;

struct TodoItem{
    id: u8,
    title: String,
    finished: bool,
}

impl std::fmt::Display for TodoItem  {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Item description:\nid: {}\ntitle: {}", self.id, self.title)   
    }
}


pub fn handle_add(stdin: Stdin) {
    println!("handling add");
    println!("Todo name:");
    let mut todo_title = String::new();
    stdin.read_line(&mut todo_title).unwrap_or_default();

    let new_todo_item = TodoItem {
        id: 0,
        title: todo_title,
        finished: false
    };

    println!("{0}", new_todo_item);

}

pub fn handle_rm(stdin: Stdin) {
    println!("Handling remove");
    let mut input = String::new();
    stdin.read_line(&mut input).unwrap_or_default();
}

pub fn handle_view() {
    println!("Handling view");
}
