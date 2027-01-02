use std::fs;
use reqwest::blocking::Client;
use quick_xml::Reader;
use quick_xml::events::Event;

#[derive(Debug)]
struct SteamProfile {
    steam_id: String,
    username: String,
    privacy: String,
}

fn main() {
    println!("Steam Exporter");
    println!("--------------");
    println!("A tool for exporting Steam account data.");

    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        println!("Usage: steam-exporter <steam-id64>");
        return;
    }

    let steam_id = &args[1];

    if !is_steam_id64(steam_id) {
        println!("Invalid Steam Account input.");
        return;
    }

    println!("Checking Steam account: {}", steam_id);

    match check_steam_account(steam_id) {
        Ok(profile) => {
            println!("\nProfile found!");
            println!("Username: {}", profile.username);
            println!("SteamID64: {}", profile.steam_id);
            println!("Privacy: {}", profile.privacy);
        }
        Err(e) => {
            println!("Error checking Steam profile: {}", e);
            return;
        }
    }

    // Success when validating Steam profile
    let url = format!("https://steamcommunity.com/profiles/{}/recommended/?xml=1", steam_id);
    let client = match Client::builder().user_agent("SteamExporter/1.0").build() {
        Ok(client) => client,
        Err(e) => {
            println!("Failed to create HTTP client: {}", e);
            return;
        }
    };
    let response = match client.get(&url).send() {
        Ok(response) => response,
        Err(e) => {
            println!("Failed to retrieve Steam reviews: {}", e);
            return;
        }
    };
    let body = match response.text() {
        Ok(body) => body,
        Err(e) => {
            println!("Failed to read Steam response: {}", e);
            return;
        }
    };
    match fs::write("output.txt", body) {
        Ok(_) => println!("Successfully saved response to output.txt"),
        Err(e) => println!("Failed to write output file: {}", e)
    };
}

fn is_steam_id64(input: &str) -> bool {
    input.len() == 17
        && input.starts_with("7656")
        && input.chars().all(|c| c.is_ascii_digit())
}

// fn is_steam_profile_url(input: &str) -> bool {
//     input.starts_with("https://steamcommunity.com/profiles/") || input.starts_with("https://steamcommunity.com/id/")
// }

fn check_steam_account(steam_id: &str) -> Result<SteamProfile, Box<dyn std::error::Error>> {
    let url = format!("https://steamcommunity.com/profiles/{}/?xml=1", steam_id);
    let client = Client::builder().user_agent("SteamExporter/1.0").build()?;
    let response = client.get(&url).send()?;
    let status = response.status();

    if status.as_u16() == 404 {
        return Err("Steam profile not found.".into());
    }

    if status.as_u16() == 403 || status.as_u16() == 429 {
        return Err(format!("Steam returned HTTP {}", status).into());
    }

    if !status.is_success() {
        return Err(format!("Unexpected HTTP status {}", status).into());
    }

    let body = response.text()?;

    // println!("\nDEBUG - Steam XML Response for {}:\n{}", url, body);

    let mut reader = Reader::from_str(&body);

    let mut steam_id_value = String::new();
    let mut username = String::new();
    let mut privacy = String::new();
    let mut current_tag = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                current_tag = e.name().to_string();
            }

            Ok(Event::Text(e)) => {
                let value = e.as_ref().to_string();

                match current_tag.as_str() {
                    "steamID64" => steam_id_value = value,
                    "steamID" => username = value,
                    "privacyState" => privacy = value,
                    _ => {}
                }
            }

            Ok(Event::CData(e)) => {
                let value = e.as_ref().to_string();

                match current_tag.as_str() {
                    "steamID64" => steam_id_value = value,
                    "steamID" => username = value,
                    "privacyState" => privacy = value,
                    _ => {}
                }
            }

            Ok(Event::End(_)) => {
                current_tag.clear();
            }

            Ok(Event::Eof) => break,

            Err(e) => return Err(e.into()),

            _ => {}
        }
    }

    if steam_id_value.is_empty() {
        return Err("Steam did not return a valid profile.".into());
    }

    if steam_id_value != steam_id {
        return Err("Steam returned a different account ID".into());
    }

    if username.is_empty() {
        username = "Unknown".to_string();
    }

    if privacy.is_empty() {
        privacy = "Unknown".to_string();
    }

    Ok(SteamProfile {steam_id: steam_id_value, username, privacy})
}
