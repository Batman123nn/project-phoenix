use gpui::SharedString;
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Favorite,
    Current,
    WantToPlay,
    Played,
}

impl Kind {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "favorite_games" => Self::Favorite,
            "current_games" => Self::Current,
            "want_to_play_games" => Self::WantToPlay,
            "played_games" => Self::Played,
            _ => return None,
        })
    }
    pub fn cap(self) -> usize {
        match self {
            Self::Favorite => 1,
            Self::Current => 5,
            _ => 20,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Game {
    pub id: u64,
    pub name: SharedString,
    pub cover: Option<SharedString>,
    pub icon: Option<SharedString>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameWidget {
    pub kind: Kind,
    pub games: Vec<Game>,
    pub order: usize,
}

pub fn widget_ids(widgets: &[Value]) -> Vec<(usize, Kind, Vec<u64>)> {
    widgets
        .iter()
        .enumerate()
        .filter_map(|(order, w)| {
            let d = w.get("data")?;
            let kind = Kind::parse(d.get("type")?.as_str()?)?;
            let ids = d
                .get("games")?
                .as_array()?
                .iter()
                .filter_map(|g| g.get("game_id")?.as_str()?.parse().ok())
                .take(kind.cap())
                .collect();
            Some((order, kind, ids))
        })
        .collect()
}

pub fn parse_game(id: u64, v: &Value) -> Game {
    let cover = v
        .get("media")
        .and_then(|m| m.get("cover_url").or_else(|| m.get("cover").and_then(|c| c.get("value"))))
        .and_then(Value::as_str)
        .filter(|u| !u.is_empty())
        .map(|u| if u.starts_with("//") { format!("https:{u}") } else { u.to_owned() })
        .map(Into::into);
    let name = v.get("name").and_then(Value::as_str).unwrap_or_default().to_owned();
    let icon = v
        .get("icon_hash")
        .and_then(Value::as_str)
        .filter(|h| !h.is_empty())
        .map(|h| format!("https://cdn.discordapp.com/app-icons/{id}/{h}.png?size=48").into());
    Game { id, name: name.into(), cover, icon }
}
