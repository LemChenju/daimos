use ratatui::*;
use crossterm::*;


// This App is a Markdown viewer
// Idea: ssh into server, app is executed by shell and shows the markdown files in terminal
// To display session notes from my shadowrun game
fn main() {
    // Setup terminal
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen).unwrap();
    crossterm::terminal::enable_raw_mode().unwrap();

    // Create app and run it
    let app = App::new();
    let res = run_app(app);

    // Restore terminal
    crossterm::terminal::disable_raw_mode().unwrap();
    execute!(stdout, LeaveAlternateScreen).unwrap();

    if let Err(err) = res {
        println!("{:?}", err)
    };
}

struct App {
    current_users: Vec<String>,
    current_file: String,
}

// impl App {
//     fn new() -> App {
//         App {
//             current_users: vec!["Alice".to_string(), "Bob".to_string(), "Charlie".to_string()],
//             current_file: "notes.md".to_string(),
//         }
//     }
// }

struct UserData {
    name: String,
    password: String,
    
}
