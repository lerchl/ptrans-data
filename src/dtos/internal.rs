use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Clone, Debug, Serialize)]
pub struct VersionDto {
    pub version: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct ErrorDto {
    pub message: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DioViewDto {
    pub id: String,
    pub provider: String,
    pub station: String,
    pub line: String,
    pub direction: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct LioViewDto {
    pub id: String,
    pub provider: String,
    pub line: String,
    pub verified: bool,
}

#[derive(Debug, Deserialize)]
pub struct DioCreateDto {
    pub provider: String,
    pub station: String,
    pub line: String,
    pub direction: String,
}

#[derive(Debug, Deserialize)]
pub struct LioCreateDto {
    pub provider: String,
    pub line: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct TimetableDto {
    pub trips: Vec<TripDto>,
    pub remarks: Vec<RemarkDto>,
    pub message: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct TripDto {
    pub line: String,
    pub direction: String,
    pub departures: Vec<DepartureDto>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DepartureDto {
    pub direction: Option<String>,
    pub countdown: i32,
    pub real_time: bool,
    pub late: bool,
    pub traffic_jam: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct RemarkDto {
    pub lines: Vec<String>,
    pub kind: RemarkKind,
    pub title: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum RemarkKind {
    DisruptionShort,
    DisruptionLong,
}

#[derive(Clone, Debug, Serialize)]
pub struct SpotifyUserViewDto {
    #[serde(rename = "displayName")]
    pub display_name: String,
    #[serde(rename = "requiresReAuth")]
    pub requires_re_auth: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct CurrentlyPlayingDto {
    pub is_paused: bool,
    pub album_cover_url: Option<String>,
}
