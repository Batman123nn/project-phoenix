use phoenix_voice::connection::ConnStats;
use phoenix_model::Id;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VoiceStatus {
    #[default]
    Idle,
    AwaitingEndpoint,
    Connecting,
    Connected,
    Reconnecting,
    NoRoute,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Connecting,
    Connected,
    Error,
}

impl VoiceStatus {
    pub fn label(self, video: bool) -> (&'static str, StatusKind) {
        match self {
            VoiceStatus::Connected if video => ("voice.video_connected", StatusKind::Connected),
            VoiceStatus::Connected => ("voice.connected", StatusKind::Connected),
            VoiceStatus::AwaitingEndpoint => ("voice.waiting_server", StatusKind::Connecting),
            VoiceStatus::Reconnecting => ("voice.connecting", StatusKind::Connecting),
            VoiceStatus::Connecting => ("voice.rtc_connecting", StatusKind::Connecting),
            VoiceStatus::NoRoute => ("voice.no_route", StatusKind::Error),
            VoiceStatus::Failed => ("voice.rtc_disconnected", StatusKind::Error),
            VoiceStatus::Idle => ("voice.disconnected", StatusKind::Error),
        }
    }

    pub fn from_disconnect(reason: &str) -> Self {
        if reason.contains("ip discovery") { VoiceStatus::NoRoute } else { VoiceStatus::Failed }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum VoiceUiEvent {
    Status(VoiceStatus),
    Ping(u32),
    Speaking { user: Id, speaking: bool },
    SpeakingFlags { user: Id, flags: u32 },
    Clients { users: Vec<Id>, connected: bool },
    Encryption(bool),
    PrivacyCode(Option<String>),
    Stats(ConnStats),
    Server { endpoint: String, mode: String },
    Error(String),
    Stream(StreamUiEvent),
    CameraFailed(MediaFailure),
    ScreenFailed(MediaFailure),
    InputDetected(bool),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MediaFailure {
    NoDevice,
    NoFfmpeg,
    Other(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum StreamUiEvent {
    Live(Option<String>),
    Watching { key: String, on: bool },
    Preview { key: String, thumbnail: String },
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamSource {
    TestPattern,
    Portal(super::stream::SourceKind),
    #[cfg(windows)]
    Camera(String),
    #[cfg(windows)]
    Selected { target: phoenix_voice::media::desktop::Target, size: Option<(u32, u32)> },
}

impl StreamSource {
    pub fn is_camera(&self) -> bool {
        #[cfg(windows)]
        if matches!(self, StreamSource::Camera(_)) {
            return true;
        }
        false
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum VoiceControl {
    SetMute(bool),
    SetDeaf(bool),
    SetInputDevice(Option<String>),
    SetOutputDevice(Option<String>),
    SetSensitivity(Option<f32>),
    SetInputVolume(f32),
    SetOutputVolume(f32),
    SetUserVolume(Id, f32),
    SetNoiseSuppression(bool),
    SetNoiseCancellation(bool),
    SetVadKrisp(bool),
    SetEchoCancellation(bool),
    SetAgc(bool),
    SetPushToTalk(bool),
    SetPttKey(Option<String>),
    SetGlobalKeybinds(Vec<(String, String, String)>),
    SetPttPressed(bool),
    SetPriority(bool),
    SetPrioritySpeaker(Id, bool),
    SetPttDelay(u32),
    SetCamera(bool),
    SetCameraDevice(Option<String>),
    StartStream { source: StreamSource, resolution: u32, fps: u32, sound: bool },
    UpdateStreamQuality { resolution: u32, fps: u32, sound: bool },
    StopStream,
    WatchStream(String),
    WatchAfterJoin(String),
    StopWatching(String),
    SetStreamVolume(Id, f32),
    SetStreamMute(Id, bool),
}
