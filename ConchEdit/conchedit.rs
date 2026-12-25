use std::{
    fs, io,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    collections::HashMap
};
use jiff::Zoned;

use serde::{Deserialize, Serialize};

// Set Up/Boilerplate for version history/version controll

#[derive(Serialize, Deserialize, Debug)]
struct CommitInfo {
    commit: String,
    date: String,
    content: String,
}


// Outer Map = "filepath" -> Inner Map = "version" -> CommitInfo
type VersionHistory = HashMap<String, HashMap<String, CommitInfo>>;

// settings/CONFIG file

static CONFIG: &str = fs::read_to_string("settings.json");

// start up screen

fn bootup() -> Result<(), Box<dyn std::error::Error>> {
    let start_screen = fs::read_to_string("startscreen.txt")?;
    println!("{start_screen}");
    Ok(())
}

// command executer for terminal 

fn execute(command: str&) {

      let status = Command::new("sh").arg("-c").arg(command).status();
      if !status.success() {
                eprintln!("Command exited with {status}");
      }
      
}

// path parsing 

fn path(path: &Path) {

   command(vec!["cd ", String::new(path)]);

   if path.is_file() {

       let editor_key = fs::read_to_string("config.json").split_once("\"editor\"").ok_or("Key not found")?.1; 
        
       let editor_value = editor_key.split_once(':').ok_or("Missing colon")?.1.trim_start().strip_prefix('"').ok_or("Expected string value")?.split_once('"').ok_or("Unclosed quote")?.0;

       command(vec![editor_value, " ", String::new(path)]);

       fs::write("./history.json", "{{\n    \"file\": \"{String::new(path)}\",\n    \"datetime\": \"{Zoned::now().strftime("%Y-%m-%d %H:%M:%S").to_string()}\",\n    \"content\": \"{fs::read_to_string(path)?}\"\n  }}");
      
   } else if path.is_dir() {

     println!("\nSelect File (just type it)\n");

     command("ls ./");

      let mut user_path = String::new();
      io::stdin().read_line(&mut input).expect("Failed to read line");
      user_path(Path::new(user_path));

   } else {

      println!("No file/folder exists.");
      
   }
}


fn parse_args(input: &str) -> io::Result<()> {
    let mut args = input.split_whitespace();

    match args.next() {
        Some("conchedit") => match args.next() {
            Some("--help" | "-h") => {
                println!("{}", fs::read_to_string("guide.txt")?);
                std::thread::sleep(std::time::Duration::from_secs(2));
                main();
            }

            Some("code") => {
                println!("\nSelect a folder or file (cd {path to item})")
                let mut user_path = String::new();
                io::stdin().read_line(&mut input).expect("Failed to read line");
                user_path(Path::new(user_path));
            }
    
            _ => {
                println!("{}", fs::read_to_string("guide.txt")?);
            }
        },
        Some("restore") => {

            // Checks if the input has a provided path, if not, 
            // the input is checked if it exists in the current directory, else error is thrown
            if !args.next().contains(std::path::is_separator) {

                if Path::new(args.next()).is_file() {

                    let history_data = std::fs::read_to_string("history.json").unwrap();
                    let mut history: Vec<String> = serde_json::from_str(&history_data).unwrap();


                    


                }
            }
           
        }
        Some("exit") => std::process::exit(0),
        Some(_) => {
            execute(input.trim());
        }
        None => {}
    }

    Ok(())
}

fn main() {
    if let Err(error) = bootup() {
        eprintln!("Could not start ConchEdit: {error}");
        std::process::exit(1);
    }

    let mut input = String::new();
    if let Err(error) = io::stdin().read_line(&mut input) {
        eprintln!("Could not read command: {error}");
        std::process::exit(1);
    }

    if let Err(error) = parse_args(&input) {
        eprintln!("ConchEdit error: {error}");
        std::process::exit(1);
    }
}
