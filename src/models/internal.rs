use chrono::NaiveDateTime;
use sqlx::FromRow;

#[derive(Clone, Debug)]
pub struct Station {
    pub id: String,
    pub name: String,
    pub provider: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct Dio {
    pub provider: String,
    pub provider_id: String,
    pub line: String,
    pub direction: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct Lio {
    pub id: String,
    pub provider: String,
    pub line: String,
    pub verified: bool,
}

#[derive(Debug, Clone, FromRow)]
pub struct SpotifyUserView {
    pub display_name: String,
    pub scopes: String,
    pub authorization_revoked: bool,
}

#[derive(Debug, Clone, FromRow)]
pub struct SpotifyTokenView {
    pub user_id: String,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: NaiveDateTime,
    pub scopes: String,
    pub authorization_revoked: bool,
}
