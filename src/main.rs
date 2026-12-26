use reqwest::blocking::Client;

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
        Ok(true) => println!("Steam profile exists."),
        Ok(false) => println!("Steam profile was not found."),
        Err(e) => println!("Error checking Steam profile: {}", e),
    }
}

fn is_steam_id64(input: &str) -> bool {
    input.len() == 17
        && input.starts_with("7656")
        && input.chars().all(|c| c.is_ascii_digit())
}

fn is_steam_profile_url(input: &str) -> bool {
    input.starts_with("https://steamcommunity.com/profiles/") || input.starts_with("https://steamcommunity.com/id/")
}

fn check_steam_account(steam_id: &str) -> Result<bool, Box<dyn std::error::Error>> {
    let url = format!("https://steamcommunity.com/profiles/{}/?xml=1", steam_id);
    let client = Client::builder().user_agent("SteamExporter/1.0").build()?;
    let response = client.get(&url).send()?;

    if response.status().as_u16() == 404 {
        return Ok(false);
    }

    if !response.status().is_success() {
        return Err(format!("Steam returned HTTP status {}", response.status()).into());
    }

    let body = response.text()?;

    if body.contains("<steamID64>") {
        Ok(true)
    } else {
        Ok(false)
    }
}
