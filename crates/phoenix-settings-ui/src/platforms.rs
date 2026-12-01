pub fn platform_label(kind: &str) -> &'static str {
    match kind {
        "riotgames" => "Riot Games",
        "battlenet" => "Battle.net",
        "bluesky" => "Bluesky",
        "letterboxd" => "Letterboxd",
        "paypal" => "PayPal",
        "reddit" => "Reddit",
        "steam" => "Steam",
        "twitter" | "x" => "X",
        "ebay" => "eBay",
        "crunchyroll" => "Crunchyroll",
        "playstation" => "PlayStation Network",
        "spotify" => "Spotify",
        "xbox" => "Xbox",
        "amazonmusic" | "amazon-music" => "Amazon Music",
        "bungie" => "Bungie.net",
        "domain" => "Domain",
        "epicgames" => "Epic Games",
        "facebook" => "Facebook",
        "github" => "GitHub",
        "roblox" => "Roblox",
        "twitch" => "Twitch",
        "youtube" => "YouTube",
        "instagram" => "Instagram",
        "tiktok" => "TikTok",
        "leagueoflegends" => "League of Legends",
        "skype" => "Skype",
        _ => "Connection",
    }
}

pub fn shows_activity(kind: &str) -> bool {
    matches!(kind, "spotify" | "xbox" | "playstation" | "playstation-stg" | "crunchyroll")
}

pub fn syncs_friends(kind: &str) -> bool {
    matches!(kind, "facebook" | "contacts")
}

pub fn has_metadata(kind: &str) -> bool {
    matches!(kind, "reddit" | "steam" | "letterboxd" | "bluesky" | "twitter" | "mastodon" | "ebay" | "paypal" | "tiktok")
}
