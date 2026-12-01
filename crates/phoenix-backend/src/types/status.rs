use chrono::{Duration, Local};
use gpui::SharedString;
use phoenix_model::Id;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusEmoji {
    pub id: Option<Id>,
    pub name: SharedString,
    pub animated: bool,
}

impl StatusEmoji {
    pub fn token(&self) -> String {
        match self.id {
            Some(id) => format!("<{}:{}:{}>", if self.animated { "a" } else { "" }, self.name, id.0),
            None => self.name.to_string(),
        }
    }

    pub fn from_token(token: &str) -> Option<Self> {
        if let Some(e) = phoenix_text::emoji::parse_custom(token) {
            return Some(Self { id: Some(Id(e.id)), name: e.name, animated: e.animated });
        }
        let t = token.trim();
        (!t.is_empty()).then(|| Self { id: None, name: t.to_owned().into(), animated: false })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusDraft {
    pub text: String,
    pub emoji: Option<StatusEmoji>,
    pub expires_at_ms: u64,
    pub created_at_ms: u64,
}

pub const MAX_LEN: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClearAfter {
    Today,
    Hours4,
    Hours1,
    Minutes30,
    Never,
}

pub const EXPIRES_KEY: &str = "custom-status-expires";

pub const STEPS: [(ClearAfter, i64); 3] = [(ClearAfter::Minutes30, 1_800_000), (ClearAfter::Hours1, 3_600_000), (ClearAfter::Hours4, 14_400_000)];

pub fn default_clear_after(expires_ms: Option<u64>, now: chrono::DateTime<Local>) -> ClearAfter {
    use chrono::{Datelike, TimeZone};
    let Some(e) = expires_ms else { return ClearAfter::Today };
    if e == 0 {
        return ClearAfter::Never;
    }
    let Some(at) = Local.timestamp_millis_opt(e as i64).single() else { return ClearAfter::Today };
    if (at.year(), at.month(), at.day()) != (now.year(), now.month(), now.day()) {
        return ClearAfter::Today;
    }
    let left = e as i64 - now.timestamp_millis();
    STEPS.iter().find(|(_, ms)| left <= *ms).map_or(ClearAfter::Today, |(c, _)| *c)
}

pub const CHOICES: [ClearAfter; 5] = [ClearAfter::Today, ClearAfter::Hours4, ClearAfter::Hours1, ClearAfter::Minutes30, ClearAfter::Never];

impl ClearAfter {
    pub fn duration(self) -> Option<Duration> {
        match self {
            Self::Today => {
                let now = Local::now();
                let next = (now.date_naive() + chrono::Days::new(1)).and_time(now.time()).and_local_timezone(Local).earliest();
                Some(next.map(|t| t - now).unwrap_or_else(|| Duration::hours(24)))
            }
            Self::Hours4 => Some(Duration::hours(4)),
            Self::Hours1 => Some(Duration::hours(1)),
            Self::Minutes30 => Some(Duration::minutes(30)),
            Self::Never => None,
        }
    }
}

pub fn draft(text: &str, emoji: Option<StatusEmoji>, clear_after: ClearAfter, now_ms: u64) -> Option<StatusDraft> {
    let text: String = text.trim().chars().take(MAX_LEN).collect();
    if text.is_empty() && emoji.is_none() {
        return None;
    }
    let expires_at_ms = clear_after.duration().map(|d| now_ms.saturating_add(d.num_milliseconds().max(0) as u64)).unwrap_or(0);
    Some(StatusDraft { text, emoji, expires_at_ms, created_at_ms: now_ms })
}
