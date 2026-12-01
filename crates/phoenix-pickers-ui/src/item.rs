use gpui::SharedString;
use phoenix_backend::types::pickers::GuildEmoji;
use phoenix_text::emoji_table as emoji;

#[derive(Clone, Debug, PartialEq)]
pub enum PickItem {
    Unicode(usize),
    Custom(GuildEmoji),
}

impl PickItem {
    pub fn name(&self) -> SharedString {
        match self {
            Self::Unicode(ix) => emoji::shortcode(*ix).into(),
            Self::Custom(e) => e.name.clone(),
        }
    }
}
