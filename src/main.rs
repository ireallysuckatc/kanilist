use reqwest;
use serde::Serialize;
use serde_json::Value;
use std::io::{Write, stdin, stdout};
use std::fs;

#[derive(Serialize)]
struct Variables {
    name: String,
    mode: String,
}

#[derive(Serialize)]
struct Request {
    query: String,
    variables: Variables,
}

fn main() {
    let mut username = String::new();
    let mut mode = String::new();

    print!("Please enter your anilist usename: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut username).expect("couldnt read!");
    
    print!("Please enter the content that you want to export[ANIME(a)/MANGA(m)]: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut mode).expect("couldnt read!");
    
    let username = username.trim();
    let mode = mode.trim();
    let final_mode = if mode == "a" {
        "ANIME"
    } else if mode == "m" {
        "MANGA"
    } else {
        println!("Invalid mode selected! Defaulting to ANIME.");
        "ANIME"
    };
    
    let request = Request {
        query: "query ($name: String, $mode: MediaType) {
          MediaListCollection(userName: $name, type: $mode) {
            lists {
              name
              entries {
                media {
                  title {
                    english
                    romaji
                  }
                }
              }
            }
          }
        }"
        .to_string(),
        variables: Variables {
            name: username.to_string(),
            mode: final_mode.to_string(),
        },
    };
    let client = reqwest::blocking::Client::new();
    let json: Value = client
        .post("https://graphql.anilist.co")
        .json(&request)
        .send()
        .expect("Something went wrong")
        .json()
        .expect("Failed to parse JSON");

    if let Some(lists) = json["data"]["MediaListCollection"]["lists"].as_array() {
        let mut file = fs::File::create("list.txt").expect("coudlnt create lists.txt!");
        
        for list in lists {
            let list_name = list["name"].as_str().unwrap_or("Unknown");
            writeln!(file, "\n=== {} ===", list_name).expect("couldnt write to file!");

            if let Some(entries) = list["entries"].as_array() {
                for entry in entries {
                    let title = entry["media"]["title"]["english"]
                        .as_str()
                        .or(entry["media"]["title"]["romaji"].as_str())
                        .unwrap_or("???");

                    writeln!(file, "- {}", title).expect("couldnt write to file!");
                }
            }
        }
    } else {
        println!("Could not find lists. Is the user valid?");
        println!("Debug: {:?}", json);
    }
}
