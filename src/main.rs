use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::io::{Write, stdin, stdout};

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

    print!("Please enter your anilist username: ");
    stdout().flush().unwrap();
    stdin()
        .read_line(&mut username)
        .expect("Couldn't read input!");

    print!("Please enter the content that you want to export [ANIME(a)/MANGA(m)]: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut mode).expect("Couldn't read input!");

    let username = username.trim();
    let mode = mode.trim();

    if username.is_empty() {
        eprintln!("Username cannot be empty!");
        return;
    }

    let final_mode = match mode {
        "a" | "A" | "anime" | "ANIME" => "ANIME",
        "m" | "M" | "manga" | "MANGA" => "MANGA",
        _ => {
            println!("Invalid mode selected! Defaulting to ANIME.");
            "ANIME"
        }
    };

    let filename = if final_mode == "MANGA" {
        "mangalist.txt"
    } else {
        "animelist.txt"
    };

    let request = Request {
        query: r#"query ($name: String, $mode: MediaType) {
          MediaListCollection(userName: $name, type: $mode) {
            lists {
              name
              entries {
                score(format: POINT_10_DECIMAL)
                media {
                  title {
                    english
                    romaji
                  }
                }
              }
            }
          }
        }"#
        .to_string(),
        variables: Variables {
            name: username.to_string(),
            mode: final_mode.to_string(),
        },
    };

    let client = reqwest::blocking::Client::new();
    let response = client
        .post("https://graphql.anilist.co")
        .json(&request)
        .send();

    let json: Value = match response {
        Ok(resp) => match resp.json() {
            Ok(j) => j,
            Err(e) => {
                eprintln!("Failed to parse JSON response: {}", e);
                return;
            }
        },
        Err(e) => {
            eprintln!("Request failed: {}", e);
            return;
        }
    };

    if let Some(errors) = json.get("errors") {
        if let Some(errors_arr) = errors.as_array() {
            for err in errors_arr {
                let msg = err["message"].as_str().unwrap_or("Unknown error");
                eprintln!("API error: {}", msg);
            }
        }
        return;
    }

    let lists = match json["data"]["MediaListCollection"]["lists"].as_array() {
        Some(l) => l,
        None => {
            eprintln!(
                "Could not find lists. Is the username '{}' valid?",
                username
            );
            eprintln!("Debug: {:?}", json);
            return;
        }
    };

    let mut file = match fs::File::create(filename) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Couldn't create {}: {}", filename, e);
            return;
        }
    };

    let mut total_entries = 0usize;

    for list in lists {
        let list_name = list["name"].as_str().unwrap_or("Unknown");
        writeln!(file, "\n=== {} ===", list_name).expect("Couldn't write to file!");

        if let Some(entries) = list["entries"].as_array() {
            for entry in entries {
                let title = entry["media"]["title"]["english"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .or_else(|| entry["media"]["title"]["romaji"].as_str())
                    .unwrap_or("???");

                let score = entry["score"].as_f64().unwrap_or(0.0);

                if score > 0.0 {
                    writeln!(file, "- {} [Score: {}]", title, score)
                        .expect("Couldn't write to file!");
                } else {
                    writeln!(file, "- {}", title).expect("Couldn't write to file!");
                }

                total_entries += 1;
            }
        }
    }

    println!(
        "Successfully exported {} {} entries for '{}' to {}",
        total_entries,
        final_mode.to_lowercase(),
        username,
        filename
    );
}
