pub mod content;
#[cfg(target_os = "linux")]
pub mod dbus;
pub mod restricted;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Target {
    Channel(u64),
    Message(u64, u64),
    Voice(u64),
    Event(u64, u64),
    Pending(u64),
    Dm(u64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    pub tag: u64,
    pub title: String,
    pub body: String,
    pub icon: Option<String>,
    pub round: bool,
    pub target: Target,
}
