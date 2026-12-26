use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    println!("Steam Exporter");
    println!("--------------");
    println!("A tool for exporting Steam account data.");

    if args.len() < 2 {
        println!("Usage: steam-exporter <steam-profile-url>");
        return;
    }

    let steam_input = &args[1];

    if is_steam_id64(steam_input) {
        println!("Valid SteamID64: {}", steam_input);
    } else if is_steam_profile_url(steam_input) {
        println!("Valid Steam profile URL: {}", steam_input);
    } else {
        println!("Invalid Steam Account input.");
    }
}

fn is_steam_id64(input: &str) -> bool {
    input.len() == 17 && input.chars().all(|c| c.is_ascii_digit())
}

fn is_steam_profile_url(input: &str) -> bool {
    input.starts_with("https://steamcommunity.com/profiles/") || input.starts_with("https://steamcommunity.com/id/")
}