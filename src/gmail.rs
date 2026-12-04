//! A thin Gmail REST client: it builds requests and decodes responses, and decides nothing.

use laravel::http::client::{self, Error};
use serde::Deserialize;

const API: &str = "https://gmail.googleapis.com/gmail/v1/users/me";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const REVOKE_URL: &str = "https://oauth2.googleapis.com/revoke";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub history_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageRef {
    pub id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessagePage {
    #[serde(default)]
    pub messages: Vec<MessageRef>,
    pub next_page_token: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    pub id: String,
    pub thread_id: Option<String>,
    /// Milliseconds since the epoch, sent as a string.
    pub internal_date: String,
    pub payload: Payload,
}

#[derive(Debug, Deserialize)]
pub struct Payload {
    #[serde(default)]
    pub headers: Vec<Header>,
}

#[derive(Debug, Deserialize)]
pub struct Header {
    pub name: String,
    pub value: String,
}

impl Message {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.payload
            .headers
            .iter()
            .find(|header| header.name.eq_ignore_ascii_case(name))
            .map(|header| header.value.as_str())
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryPage {
    #[serde(default)]
    pub history: Vec<History>,
    pub history_id: Option<String>,
    pub next_page_token: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct History {
    #[serde(default)]
    pub messages_added: Vec<MessageAdded>,
}

#[derive(Debug, Deserialize)]
pub struct MessageAdded {
    pub message: MessageRef,
}

#[derive(Debug, Deserialize)]
pub struct RefreshedToken {
    pub access_token: String,
    pub expires_in: i64,
}

pub async fn get_profile(token: &str) -> Result<Profile, Error> {
    client::get(format!("{API}/profile"))
        .token(token)
        .ensure_successful()
        .await?
        .json()
}

pub async fn list_messages(token: &str, query: &str, page_token: Option<&str>) -> Result<MessagePage, Error> {
    client::get(format!("{API}/messages"))
        .token(token)
        .query([
            ("q", Some(query)),
            ("maxResults", Some("100")),
            ("pageToken", page_token),
        ])
        .ensure_successful()
        .await?
        .json()
}

pub async fn get_message_metadata(token: &str, id: &str) -> Result<Message, Error> {
    client::get(format!("{API}/messages/{id}"))
        .token(token)
        .query([
            ("format", "metadata"),
            ("metadataHeaders", "From"),
            ("metadataHeaders", "Subject"),
        ])
        .ensure_successful()
        .await?
        .json()
}

/// A `404` here means the saved history id is too old and a full resync is needed.
pub async fn list_history(token: &str, start_history_id: &str, page_token: Option<&str>) -> Result<HistoryPage, Error> {
    client::get(format!("{API}/history"))
        .token(token)
        .query([
            ("startHistoryId", Some(start_history_id)),
            ("historyTypes", Some("messageAdded")),
            ("pageToken", page_token),
        ])
        .ensure_successful()
        .await?
        .json()
}

pub async fn refresh_token(client_id: &str, client_secret: &str, refresh_token: &str) -> Result<RefreshedToken, Error> {
    client::post(TOKEN_URL)
        .form([
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("refresh_token", refresh_token),
            ("grant_type", "refresh_token"),
        ])
        .ensure_successful()
        .await?
        .json()
}

pub async fn revoke_token(token: &str) -> Result<(), Error> {
    client::post(REVOKE_URL)
        .form([("token", token)])
        .ensure_successful()
        .await?;
    Ok(())
}

/// Reads the address out of a `From` header like `BCA <bca@example.com>`.
pub fn sender_address(from: &str) -> String {
    let address = match (from.rfind('<'), from.rfind('>')) {
        (Some(start), Some(end)) if start < end => &from[start + 1..end],
        _ => from,
    };
    address.trim().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::sender_address;

    #[test]
    fn reads_the_address_from_a_from_header() {
        assert_eq!(sender_address("BCA <BCA@Example.com>"), "bca@example.com");
        assert_eq!(sender_address(" bca@example.com "), "bca@example.com");
    }
}
