use reqwest::Client;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::collections::HashMap;

use crate::error::{Result, SpotifyError};
use crate::models::*;

const BASE_URL: &str = "https://api.spotify.com/v1";

pub struct SpotifyClient {
    client: Client,
    access_token: Option<String>,
}

impl SpotifyClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            access_token: None,
        }
    }

    pub fn with_token(token: impl Into<String>) -> Self {
        Self {
            client: Client::new(),
            access_token: Some(token.into()),
        }
    }

    pub fn set_access_token(&mut self, token: impl Into<String>) {
        self.access_token = Some(token.into());
    }

    pub fn get_access_token(&self) -> Option<&str> {
        self.access_token.as_deref()
    }

    async fn get<T: DeserializeOwned>(&self, endpoint: &str) -> Result<T> {
        let token = self.access_token.as_ref().ok_or(SpotifyError::NoToken)?;
        let url = format!("{}{}", BASE_URL, endpoint);
        
        let response = self.client
            .get(&url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;

        self.handle_response(response).await
    }

    async fn get_with_params<T: DeserializeOwned>(&self, endpoint: &str, params: &[(&str, &str)]) -> Result<T> {
        let token = self.access_token.as_ref().ok_or(SpotifyError::NoToken)?;
        let url = format!("{}{}", BASE_URL, endpoint);
        
        let response = self.client
            .get(&url)
            .header("Authorization", format!("Bearer {}", token))
            .query(params)
            .send()
            .await?;

        self.handle_response(response).await
    }

    async fn post<T: DeserializeOwned, B: Serialize>(&self, endpoint: &str, body: Option<&B>) -> Result<T> {
        let token = self.access_token.as_ref().ok_or(SpotifyError::NoToken)?;
        let url = format!("{}{}", BASE_URL, endpoint);
        
        let mut request = self.client
            .post(&url)
            .header("Authorization", format!("Bearer {}", token));
        
        if let Some(b) = body {
            request = request.json(b);
        }
        
        let response = request.send().await?;
        self.handle_response(response).await
    }

    async fn post_no_response<B: Serialize>(&self, endpoint: &str, body: Option<&B>) -> Result<()> {
        let token = self.access_token.as_ref().ok_or(SpotifyError::NoToken)?;
        let url = format!("{}{}", BASE_URL, endpoint);
        
        let mut request = self.client
            .post(&url)
            .header("Authorization", format!("Bearer {}", token));
        
        if let Some(b) = body {
            request = request.json(b);
        }
        
        let response = request.send().await?;
        self.handle_empty_response(response).await
    }

    async fn post_with_params<B: Serialize>(&self, endpoint: &str, params: &[(&str, &str)], body: Option<&B>) -> Result<()> {
        let token = self.access_token.as_ref().ok_or(SpotifyError::NoToken)?;
        let url = format!("{}{}", BASE_URL, endpoint);
        
        let mut request = self.client
            .post(&url)
            .header("Authorization", format!("Bearer {}", token))
            .query(params);
        
        if let Some(b) = body {
            request = request.json(b);
        }
        
        let response = request.send().await?;
        self.handle_empty_response(response).await
    }

    async fn put<B: Serialize>(&self, endpoint: &str, body: Option<&B>) -> Result<()> {
        let token = self.access_token.as_ref().ok_or(SpotifyError::NoToken)?;
        let url = format!("{}{}", BASE_URL, endpoint);
        
        let mut request = self.client
            .put(&url)
            .header("Authorization", format!("Bearer {}", token));
        
        if let Some(b) = body {
            request = request.json(b);
        }
        
        let response = request.send().await?;
        self.handle_empty_response(response).await
    }

    async fn put_with_params<B: Serialize>(&self, endpoint: &str, params: &[(&str, &str)], body: Option<&B>) -> Result<()> {
        let token = self.access_token.as_ref().ok_or(SpotifyError::NoToken)?;
        let url = format!("{}{}", BASE_URL, endpoint);
        
        let mut request = self.client
            .put(&url)
            .header("Authorization", format!("Bearer {}", token))
            .query(params);
        
        if let Some(b) = body {
            request = request.json(b);
        }
        
        let response = request.send().await?;
        self.handle_empty_response(response).await
    }

    async fn put_with_response<T: DeserializeOwned, B: Serialize>(&self, endpoint: &str, body: Option<&B>) -> Result<T> {
        let token = self.access_token.as_ref().ok_or(SpotifyError::NoToken)?;
        let url = format!("{}{}", BASE_URL, endpoint);
        
        let mut request = self.client
            .put(&url)
            .header("Authorization", format!("Bearer {}", token));
        
        if let Some(b) = body {
            request = request.json(b);
        }
        
        let response = request.send().await?;
        self.handle_response(response).await
    }

    async fn put_image(&self, endpoint: &str, image_data: &str) -> Result<()> {
        let token = self.access_token.as_ref().ok_or(SpotifyError::NoToken)?;
        let url = format!("{}{}", BASE_URL, endpoint);
        
        let clean_data = image_data.replace("data:image/jpeg;base64,", "");
        
        let response = self.client
            .put(&url)
            .header("Authorization", format!("Bearer {}", token))
            .header("Content-Type", "image/jpeg")
            .body(clean_data)
            .send()
            .await?;

        self.handle_empty_response(response).await
    }

    async fn delete<B: Serialize>(&self, endpoint: &str, body: Option<&B>) -> Result<()> {
        let token = self.access_token.as_ref().ok_or(SpotifyError::NoToken)?;
        let url = format!("{}{}", BASE_URL, endpoint);
        
        let mut request = self.client
            .delete(&url)
            .header("Authorization", format!("Bearer {}", token));
        
        if let Some(b) = body {
            request = request.json(b);
        }
        
        let response = request.send().await?;
        self.handle_empty_response(response).await
    }

    async fn delete_with_params(&self, endpoint: &str, params: &[(&str, &str)]) -> Result<()> {
        let token = self.access_token.as_ref().ok_or(SpotifyError::NoToken)?;
        let url = format!("{}{}", BASE_URL, endpoint);
        
        let response = self.client
            .delete(&url)
            .header("Authorization", format!("Bearer {}", token))
            .query(params)
            .send()
            .await?;

        self.handle_empty_response(response).await
    }

    async fn delete_with_response<T: DeserializeOwned, B: Serialize>(&self, endpoint: &str, body: Option<&B>) -> Result<T> {
        let token = self.access_token.as_ref().ok_or(SpotifyError::NoToken)?;
        let url = format!("{}{}", BASE_URL, endpoint);
        
        let mut request = self.client
            .delete(&url)
            .header("Authorization", format!("Bearer {}", token));
        
        if let Some(b) = body {
            request = request.json(b);
        }
        
        let response = request.send().await?;
        self.handle_response(response).await
    }

    async fn handle_response<T: DeserializeOwned>(&self, response: reqwest::Response) -> Result<T> {
        let status = response.status();
        
        if status.is_success() {
            let text = response.text().await?;
            if text.is_empty() {
                return Err(SpotifyError::Json(serde_json::from_str::<T>("").unwrap_err()));
            }
            Ok(serde_json::from_str(&text)?)
        } else {
            let error_text = response.text().await.unwrap_or_default();
            if let Ok(api_error) = serde_json::from_str::<ApiError>(&error_text) {
                Err(SpotifyError::Api {
                    status: api_error.error.status,
                    message: api_error.error.message,
                })
            } else {
                Err(SpotifyError::Api {
                    status: status.as_u16(),
                    message: error_text,
                })
            }
        }
    }

    async fn handle_empty_response(&self, response: reqwest::Response) -> Result<()> {
        let status = response.status();
        
        if status.is_success() {
            Ok(())
        } else {
            let error_text = response.text().await.unwrap_or_default();
            if let Ok(api_error) = serde_json::from_str::<ApiError>(&error_text) {
                Err(SpotifyError::Api {
                    status: api_error.error.status,
                    message: api_error.error.message,
                })
            } else {
                Err(SpotifyError::Api {
                    status: status.as_u16(),
                    message: error_text,
                })
            }
        }
    }

    pub async fn get_me(&self) -> Result<User> {
        self.get("/me").await
    }

    pub async fn get_my_saved_tracks(&self, limit: Option<u32>, offset: Option<u32>) -> Result<Paging<SavedTrack>> {
        let mut params = Vec::new();
        let limit_str = limit.map(|l| l.to_string());
        let offset_str = offset.map(|o| o.to_string());
        
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(ref o) = offset_str {
            params.push(("offset", o.as_str()));
        }
        
        if params.is_empty() {
            self.get("/me/tracks").await
        } else {
            self.get_with_params("/me/tracks", &params).await
        }
    }

    pub async fn add_to_my_saved_tracks(&self, track_ids: &[&str]) -> Result<()> {
        let body: Vec<&str> = track_ids.to_vec();
        self.put("/me/tracks", Some(&body)).await
    }

    pub async fn remove_from_my_saved_tracks(&self, track_ids: &[&str]) -> Result<()> {
        let body: Vec<&str> = track_ids.to_vec();
        self.delete("/me/tracks", Some(&body)).await
    }

    pub async fn contains_my_saved_tracks(&self, track_ids: &[&str]) -> Result<Vec<bool>> {
        let ids = track_ids.join(",");
        self.get_with_params("/me/tracks/contains", &[("ids", &ids)]).await
    }

    pub async fn get_my_saved_albums(&self, limit: Option<u32>, offset: Option<u32>) -> Result<Paging<SavedAlbum>> {
        let mut params = Vec::new();
        let limit_str = limit.map(|l| l.to_string());
        let offset_str = offset.map(|o| o.to_string());
        
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(ref o) = offset_str {
            params.push(("offset", o.as_str()));
        }
        
        if params.is_empty() {
            self.get("/me/albums").await
        } else {
            self.get_with_params("/me/albums", &params).await
        }
    }

    pub async fn add_to_my_saved_albums(&self, album_ids: &[&str]) -> Result<()> {
        let body: Vec<&str> = album_ids.to_vec();
        self.put("/me/albums", Some(&body)).await
    }

    pub async fn remove_from_my_saved_albums(&self, album_ids: &[&str]) -> Result<()> {
        let body: Vec<&str> = album_ids.to_vec();
        self.delete("/me/albums", Some(&body)).await
    }

    pub async fn contains_my_saved_albums(&self, album_ids: &[&str]) -> Result<Vec<bool>> {
        let ids = album_ids.join(",");
        self.get_with_params("/me/albums/contains", &[("ids", &ids)]).await
    }

    pub async fn get_my_top_artists(&self, time_range: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<Paging<Artist>> {
        let mut params = Vec::new();
        let limit_str = limit.map(|l| l.to_string());
        let offset_str = offset.map(|o| o.to_string());
        
        if let Some(tr) = time_range {
            params.push(("time_range", tr));
        }
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(ref o) = offset_str {
            params.push(("offset", o.as_str()));
        }
        
        if params.is_empty() {
            self.get("/me/top/artists").await
        } else {
            self.get_with_params("/me/top/artists", &params).await
        }
    }

    pub async fn get_my_top_tracks(&self, time_range: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<Paging<Track>> {
        let mut params = Vec::new();
        let limit_str = limit.map(|l| l.to_string());
        let offset_str = offset.map(|o| o.to_string());
        
        if let Some(tr) = time_range {
            params.push(("time_range", tr));
        }
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(ref o) = offset_str {
            params.push(("offset", o.as_str()));
        }
        
        if params.is_empty() {
            self.get("/me/top/tracks").await
        } else {
            self.get_with_params("/me/top/tracks", &params).await
        }
    }

    pub async fn get_my_recently_played_tracks(&self, limit: Option<u32>, after: Option<u64>, before: Option<u64>) -> Result<CursorPaging<PlayHistory>> {
        let mut params = Vec::new();
        let limit_str = limit.map(|l| l.to_string());
        let after_str = after.map(|a| a.to_string());
        let before_str = before.map(|b| b.to_string());
        
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(ref a) = after_str {
            params.push(("after", a.as_str()));
        }
        if let Some(ref b) = before_str {
            params.push(("before", b.as_str()));
        }
        
        if params.is_empty() {
            self.get("/me/player/recently-played").await
        } else {
            self.get_with_params("/me/player/recently-played", &params).await
        }
    }

    pub async fn follow_users(&self, user_ids: &[&str]) -> Result<()> {
        let ids = user_ids.join(",");
        self.put_with_params("/me/following", &[("type", "user"), ("ids", &ids)], None::<&()>).await
    }

    pub async fn follow_artists(&self, artist_ids: &[&str]) -> Result<()> {
        let ids = artist_ids.join(",");
        self.put_with_params("/me/following", &[("type", "artist"), ("ids", &ids)], None::<&()>).await
    }

    pub async fn follow_playlist(&self, playlist_id: &str, public: Option<bool>) -> Result<()> {
        let mut body = HashMap::new();
        if let Some(p) = public {
            body.insert("public", p);
        }
        self.put(&format!("/playlists/{}/followers", playlist_id), Some(&body)).await
    }

    pub async fn unfollow_users(&self, user_ids: &[&str]) -> Result<()> {
        let ids = user_ids.join(",");
        self.delete_with_params("/me/following", &[("type", "user"), ("ids", &ids)]).await
    }

    pub async fn unfollow_artists(&self, artist_ids: &[&str]) -> Result<()> {
        let ids = artist_ids.join(",");
        self.delete_with_params("/me/following", &[("type", "artist"), ("ids", &ids)]).await
    }

    pub async fn unfollow_playlist(&self, playlist_id: &str) -> Result<()> {
        self.delete(&format!("/playlists/{}/followers", playlist_id), None::<&()>).await
    }

    pub async fn is_following_users(&self, user_ids: &[&str]) -> Result<Vec<bool>> {
        let ids = user_ids.join(",");
        self.get_with_params("/me/following/contains", &[("type", "user"), ("ids", &ids)]).await
    }

    pub async fn is_following_artists(&self, artist_ids: &[&str]) -> Result<Vec<bool>> {
        let ids = artist_ids.join(",");
        self.get_with_params("/me/following/contains", &[("type", "artist"), ("ids", &ids)]).await
    }

    pub async fn are_following_playlist(&self, playlist_id: &str, user_ids: &[&str]) -> Result<Vec<bool>> {
        let ids = user_ids.join(",");
        self.get_with_params(&format!("/playlists/{}/followers/contains", playlist_id), &[("ids", &ids)]).await
    }

    pub async fn get_followed_artists(&self, after: Option<&str>, limit: Option<u32>) -> Result<FollowedArtistsResponse> {
        let mut params = vec![("type", "artist")];
        let limit_str = limit.map(|l| l.to_string());
        
        if let Some(a) = after {
            params.push(("after", a));
        }
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        
        self.get_with_params("/me/following", &params).await
    }

    pub async fn get_user(&self, user_id: &str) -> Result<User> {
        self.get(&format!("/users/{}", urlencoding::encode(user_id))).await
    }

    pub async fn get_user_playlists(&self, user_id: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<Paging<SimplifiedPlaylist>> {
        let mut params = Vec::new();
        let limit_str = limit.map(|l| l.to_string());
        let offset_str = offset.map(|o| o.to_string());
        
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(ref o) = offset_str {
            params.push(("offset", o.as_str()));
        }
        
        let endpoint = match user_id {
            Some(id) => format!("/users/{}/playlists", urlencoding::encode(id)),
            None => "/me/playlists".to_string(),
        };
        
        if params.is_empty() {
            self.get(&endpoint).await
        } else {
            self.get_with_params(&endpoint, &params).await
        }
    }

    pub async fn get_playlist(&self, playlist_id: &str, fields: Option<&str>) -> Result<Playlist> {
        if let Some(f) = fields {
            self.get_with_params(&format!("/playlists/{}", playlist_id), &[("fields", f)]).await
        } else {
            self.get(&format!("/playlists/{}", playlist_id)).await
        }
    }

    pub async fn get_playlist_tracks(&self, playlist_id: &str, fields: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<Paging<PlaylistTrack>> {
        let mut params = Vec::new();
        let limit_str = limit.map(|l| l.to_string());
        let offset_str = offset.map(|o| o.to_string());
        
        if let Some(f) = fields {
            params.push(("fields", f));
        }
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(ref o) = offset_str {
            params.push(("offset", o.as_str()));
        }
        
        if params.is_empty() {
            self.get(&format!("/playlists/{}/tracks", playlist_id)).await
        } else {
            self.get_with_params(&format!("/playlists/{}/tracks", playlist_id), &params).await
        }
    }

    pub async fn get_playlist_cover_image(&self, playlist_id: &str) -> Result<Vec<Image>> {
        self.get(&format!("/playlists/{}/images", playlist_id)).await
    }

    pub async fn create_playlist(&self, user_id: &str, name: &str, public: Option<bool>, collaborative: Option<bool>, description: Option<&str>) -> Result<Playlist> {
        let mut body = HashMap::new();
        body.insert("name", serde_json::Value::String(name.to_string()));
        
        if let Some(p) = public {
            body.insert("public", serde_json::Value::Bool(p));
        }
        if let Some(c) = collaborative {
            body.insert("collaborative", serde_json::Value::Bool(c));
        }
        if let Some(d) = description {
            body.insert("description", serde_json::Value::String(d.to_string()));
        }
        
        self.post(&format!("/users/{}/playlists", urlencoding::encode(user_id)), Some(&body)).await
    }

    pub async fn change_playlist_details(&self, playlist_id: &str, name: Option<&str>, public: Option<bool>, collaborative: Option<bool>, description: Option<&str>) -> Result<()> {
        let mut body = HashMap::new();
        
        if let Some(n) = name {
            body.insert("name", serde_json::Value::String(n.to_string()));
        }
        if let Some(p) = public {
            body.insert("public", serde_json::Value::Bool(p));
        }
        if let Some(c) = collaborative {
            body.insert("collaborative", serde_json::Value::Bool(c));
        }
        if let Some(d) = description {
            body.insert("description", serde_json::Value::String(d.to_string()));
        }
        
        self.put(&format!("/playlists/{}", playlist_id), Some(&body)).await
    }

    pub async fn add_tracks_to_playlist(&self, playlist_id: &str, uris: &[&str], position: Option<u32>) -> Result<SnapshotResponse> {
        let mut body = HashMap::new();
        body.insert("uris", serde_json::to_value(uris).unwrap());
        
        if let Some(p) = position {
            body.insert("position", serde_json::Value::Number(p.into()));
        }
        
        self.post(&format!("/playlists/{}/tracks", playlist_id), Some(&body)).await
    }

    pub async fn replace_tracks_in_playlist(&self, playlist_id: &str, uris: &[&str]) -> Result<()> {
        let mut body = HashMap::new();
        body.insert("uris", uris);
        
        self.put(&format!("/playlists/{}/tracks", playlist_id), Some(&body)).await
    }

    pub async fn reorder_tracks_in_playlist(&self, playlist_id: &str, range_start: u32, insert_before: u32, range_length: Option<u32>, snapshot_id: Option<&str>) -> Result<SnapshotResponse> {
        let mut body = HashMap::new();
        body.insert("range_start", serde_json::Value::Number(range_start.into()));
        body.insert("insert_before", serde_json::Value::Number(insert_before.into()));
        
        if let Some(rl) = range_length {
            body.insert("range_length", serde_json::Value::Number(rl.into()));
        }
        if let Some(si) = snapshot_id {
            body.insert("snapshot_id", serde_json::Value::String(si.to_string()));
        }
        
        self.put_with_response(&format!("/playlists/{}/tracks", playlist_id), Some(&body)).await
    }

    pub async fn remove_tracks_from_playlist(&self, playlist_id: &str, tracks: &[TrackUri]) -> Result<SnapshotResponse> {
        let mut body = HashMap::new();
        body.insert("tracks", tracks);
        
        self.delete_with_response(&format!("/playlists/{}/tracks", playlist_id), Some(&body)).await
    }

    pub async fn remove_tracks_from_playlist_with_snapshot(&self, playlist_id: &str, tracks: &[TrackUri], snapshot_id: &str) -> Result<SnapshotResponse> {
        let mut body = HashMap::new();
        body.insert("tracks", serde_json::to_value(tracks).unwrap());
        body.insert("snapshot_id", serde_json::Value::String(snapshot_id.to_string()));
        
        self.delete_with_response(&format!("/playlists/{}/tracks", playlist_id), Some(&body)).await
    }

    pub async fn upload_playlist_cover_image(&self, playlist_id: &str, image_data: &str) -> Result<()> {
        self.put_image(&format!("/playlists/{}/images", playlist_id), image_data).await
    }

    pub async fn get_album(&self, album_id: &str, market: Option<&str>) -> Result<Album> {
        if let Some(m) = market {
            self.get_with_params(&format!("/albums/{}", album_id), &[("market", m)]).await
        } else {
            self.get(&format!("/albums/{}", album_id)).await
        }
    }

    pub async fn get_album_tracks(&self, album_id: &str, limit: Option<u32>, offset: Option<u32>, market: Option<&str>) -> Result<Paging<SimplifiedTrack>> {
        let mut params = Vec::new();
        let limit_str = limit.map(|l| l.to_string());
        let offset_str = offset.map(|o| o.to_string());
        
        if let Some(m) = market {
            params.push(("market", m));
        }
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(ref o) = offset_str {
            params.push(("offset", o.as_str()));
        }
        
        if params.is_empty() {
            self.get(&format!("/albums/{}/tracks", album_id)).await
        } else {
            self.get_with_params(&format!("/albums/{}/tracks", album_id), &params).await
        }
    }

    pub async fn get_albums(&self, album_ids: &[&str], market: Option<&str>) -> Result<AlbumsResponse> {
        let ids = album_ids.join(",");
        let mut params = vec![("ids", ids.as_str())];
        
        if let Some(m) = market {
            params.push(("market", m));
        }
        
        self.get_with_params("/albums", &params).await
    }

    pub async fn get_track(&self, track_id: &str, market: Option<&str>) -> Result<Track> {
        if let Some(m) = market {
            self.get_with_params(&format!("/tracks/{}", track_id), &[("market", m)]).await
        } else {
            self.get(&format!("/tracks/{}", track_id)).await
        }
    }

    pub async fn get_tracks(&self, track_ids: &[&str], market: Option<&str>) -> Result<TracksResponse> {
        let ids = track_ids.join(",");
        let mut params = vec![("ids", ids.as_str())];
        
        if let Some(m) = market {
            params.push(("market", m));
        }
        
        self.get_with_params("/tracks", &params).await
    }

    pub async fn get_artist(&self, artist_id: &str) -> Result<Artist> {
        self.get(&format!("/artists/{}", artist_id)).await
    }

    pub async fn get_artists(&self, artist_ids: &[&str]) -> Result<ArtistsResponse> {
        let ids = artist_ids.join(",");
        self.get_with_params("/artists", &[("ids", &ids)]).await
    }

    pub async fn get_artist_albums(&self, artist_id: &str, include_groups: Option<&str>, market: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<Paging<SimplifiedAlbum>> {
        let mut params = Vec::new();
        let limit_str = limit.map(|l| l.to_string());
        let offset_str = offset.map(|o| o.to_string());
        
        if let Some(ig) = include_groups {
            params.push(("include_groups", ig));
        }
        if let Some(m) = market {
            params.push(("market", m));
        }
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(ref o) = offset_str {
            params.push(("offset", o.as_str()));
        }
        
        if params.is_empty() {
            self.get(&format!("/artists/{}/albums", artist_id)).await
        } else {
            self.get_with_params(&format!("/artists/{}/albums", artist_id), &params).await
        }
    }

    pub async fn get_artist_top_tracks(&self, artist_id: &str, market: &str) -> Result<ArtistsTopTracksResponse> {
        self.get_with_params(&format!("/artists/{}/top-tracks", artist_id), &[("market", market)]).await
    }

    pub async fn get_artist_related_artists(&self, artist_id: &str) -> Result<RelatedArtistsResponse> {
        self.get(&format!("/artists/{}/related-artists", artist_id)).await
    }

    pub async fn get_featured_playlists(&self, country: Option<&str>, locale: Option<&str>, timestamp: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<FeaturedPlaylists> {
        let mut params = Vec::new();
        let limit_str = limit.map(|l| l.to_string());
        let offset_str = offset.map(|o| o.to_string());
        
        if let Some(c) = country {
            params.push(("country", c));
        }
        if let Some(l) = locale {
            params.push(("locale", l));
        }
        if let Some(t) = timestamp {
            params.push(("timestamp", t));
        }
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(ref o) = offset_str {
            params.push(("offset", o.as_str()));
        }
        
        if params.is_empty() {
            self.get("/browse/featured-playlists").await
        } else {
            self.get_with_params("/browse/featured-playlists", &params).await
        }
    }

    pub async fn get_new_releases(&self, country: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<NewReleases> {
        let mut params = Vec::new();
        let limit_str = limit.map(|l| l.to_string());
        let offset_str = offset.map(|o| o.to_string());
        
        if let Some(c) = country {
            params.push(("country", c));
        }
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(ref o) = offset_str {
            params.push(("offset", o.as_str()));
        }
        
        if params.is_empty() {
            self.get("/browse/new-releases").await
        } else {
            self.get_with_params("/browse/new-releases", &params).await
        }
    }

    pub async fn get_categories(&self, country: Option<&str>, locale: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<Categories> {
        let mut params = Vec::new();
        let limit_str = limit.map(|l| l.to_string());
        let offset_str = offset.map(|o| o.to_string());
        
        if let Some(c) = country {
            params.push(("country", c));
        }
        if let Some(l) = locale {
            params.push(("locale", l));
        }
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(ref o) = offset_str {
            params.push(("offset", o.as_str()));
        }
        
        if params.is_empty() {
            self.get("/browse/categories").await
        } else {
            self.get_with_params("/browse/categories", &params).await
        }
    }

    pub async fn get_category(&self, category_id: &str, country: Option<&str>, locale: Option<&str>) -> Result<Category> {
        let mut params = Vec::new();
        
        if let Some(c) = country {
            params.push(("country", c));
        }
        if let Some(l) = locale {
            params.push(("locale", l));
        }
        
        if params.is_empty() {
            self.get(&format!("/browse/categories/{}", category_id)).await
        } else {
            self.get_with_params(&format!("/browse/categories/{}", category_id), &params).await
        }
    }

    pub async fn get_category_playlists(&self, category_id: &str, country: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<CategoryPlaylists> {
        let mut params = Vec::new();
        let limit_str = limit.map(|l| l.to_string());
        let offset_str = offset.map(|o| o.to_string());
        
        if let Some(c) = country {
            params.push(("country", c));
        }
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(ref o) = offset_str {
            params.push(("offset", o.as_str()));
        }
        
        if params.is_empty() {
            self.get(&format!("/browse/categories/{}/playlists", category_id)).await
        } else {
            self.get_with_params(&format!("/browse/categories/{}/playlists", category_id), &params).await
        }
    }

    pub async fn search(&self, query: &str, types: &[SearchType], market: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<SearchResult> {
        let types_str: Vec<String> = types.iter().map(|t| t.to_string()).collect();
        let types_joined = types_str.join(",");
        
        let mut params = vec![
            ("q", query),
            ("type", &types_joined),
        ];
        
        let limit_str = limit.map(|l| l.to_string());
        let offset_str = offset.map(|o| o.to_string());
        
        if let Some(m) = market {
            params.push(("market", m));
        }
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(ref o) = offset_str {
            params.push(("offset", o.as_str()));
        }
        
        self.get_with_params("/search", &params).await
    }

    pub async fn search_albums(&self, query: &str, market: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<SearchResult> {
        self.search(query, &[SearchType::Album], market, limit, offset).await
    }

    pub async fn search_artists(&self, query: &str, market: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<SearchResult> {
        self.search(query, &[SearchType::Artist], market, limit, offset).await
    }

    pub async fn search_tracks(&self, query: &str, market: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<SearchResult> {
        self.search(query, &[SearchType::Track], market, limit, offset).await
    }

    pub async fn search_playlists(&self, query: &str, market: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<SearchResult> {
        self.search(query, &[SearchType::Playlist], market, limit, offset).await
    }

    pub async fn search_shows(&self, query: &str, market: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<SearchResult> {
        self.search(query, &[SearchType::Show], market, limit, offset).await
    }

    pub async fn search_episodes(&self, query: &str, market: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<SearchResult> {
        self.search(query, &[SearchType::Episode], market, limit, offset).await
    }

    pub async fn get_audio_features_for_track(&self, track_id: &str) -> Result<AudioFeatures> {
        self.get(&format!("/audio-features/{}", track_id)).await
    }

    pub async fn get_audio_features_for_tracks(&self, track_ids: &[&str]) -> Result<AudioFeaturesResponse> {
        let ids = track_ids.join(",");
        self.get_with_params("/audio-features", &[("ids", &ids)]).await
    }

    pub async fn get_audio_analysis_for_track(&self, track_id: &str) -> Result<AudioAnalysis> {
        self.get(&format!("/audio-analysis/{}", track_id)).await
    }

    pub async fn get_recommendations(&self, seed_artists: Option<&[&str]>, seed_genres: Option<&[&str]>, seed_tracks: Option<&[&str]>, limit: Option<u32>, market: Option<&str>) -> Result<Recommendations> {
        let mut params = Vec::new();
        let limit_str = limit.map(|l| l.to_string());
        
        let seed_artists_str = seed_artists.map(|s| s.join(","));
        let seed_genres_str = seed_genres.map(|s| s.join(","));
        let seed_tracks_str = seed_tracks.map(|s| s.join(","));
        
        if let Some(ref sa) = seed_artists_str {
            params.push(("seed_artists", sa.as_str()));
        }
        if let Some(ref sg) = seed_genres_str {
            params.push(("seed_genres", sg.as_str()));
        }
        if let Some(ref st) = seed_tracks_str {
            params.push(("seed_tracks", st.as_str()));
        }
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(m) = market {
            params.push(("market", m));
        }
        
        self.get_with_params("/recommendations", &params).await
    }

    pub async fn get_available_genre_seeds(&self) -> Result<AvailableGenreSeeds> {
        self.get("/recommendations/available-genre-seeds").await
    }

    pub async fn get_my_devices(&self) -> Result<Devices> {
        self.get("/me/player/devices").await
    }

    pub async fn get_my_current_playback_state(&self, market: Option<&str>) -> Result<CurrentPlayback> {
        if let Some(m) = market {
            self.get_with_params("/me/player", &[("market", m)]).await
        } else {
            self.get("/me/player").await
        }
    }

    pub async fn get_my_current_playing_track(&self, market: Option<&str>) -> Result<CurrentlyPlaying> {
        if let Some(m) = market {
            self.get_with_params("/me/player/currently-playing", &[("market", m)]).await
        } else {
            self.get("/me/player/currently-playing").await
        }
    }

    pub async fn transfer_my_playback(&self, device_ids: &[&str], play: Option<bool>) -> Result<()> {
        let mut body = HashMap::new();
        body.insert("device_ids", serde_json::to_value(device_ids).unwrap());
        
        if let Some(p) = play {
            body.insert("play", serde_json::Value::Bool(p));
        }
        
        self.put("/me/player", Some(&body)).await
    }

    pub async fn play(&self, options: Option<&PlayOptions>) -> Result<()> {
        if let Some(opts) = options {
            let device_id = opts.device_id.as_deref();
            
            let mut body = HashMap::new();
            if let Some(ref ctx) = opts.context_uri {
                body.insert("context_uri", serde_json::Value::String(ctx.clone()));
            }
            if let Some(ref u) = opts.uris {
                body.insert("uris", serde_json::to_value(u).unwrap());
            }
            if let Some(ref o) = opts.offset {
                body.insert("offset", serde_json::to_value(o).unwrap());
            }
            if let Some(pos) = opts.position_ms {
                body.insert("position_ms", serde_json::Value::Number(pos.into()));
            }
            
            if let Some(d) = device_id {
                self.put_with_params("/me/player/play", &[("device_id", d)], Some(&body)).await
            } else {
                self.put("/me/player/play", Some(&body)).await
            }
        } else {
            self.put("/me/player/play", None::<&()>).await
        }
    }

    pub async fn pause(&self, device_id: Option<&str>) -> Result<()> {
        if let Some(d) = device_id {
            self.put_with_params("/me/player/pause", &[("device_id", d)], None::<&()>).await
        } else {
            self.put("/me/player/pause", None::<&()>).await
        }
    }

    pub async fn skip_to_next(&self, device_id: Option<&str>) -> Result<()> {
        if let Some(d) = device_id {
            self.post_with_params("/me/player/next", &[("device_id", d)], None::<&()>).await
        } else {
            self.post_no_response("/me/player/next", None::<&()>).await
        }
    }

    pub async fn skip_to_previous(&self, device_id: Option<&str>) -> Result<()> {
        if let Some(d) = device_id {
            self.post_with_params("/me/player/previous", &[("device_id", d)], None::<&()>).await
        } else {
            self.post_no_response("/me/player/previous", None::<&()>).await
        }
    }

    pub async fn seek(&self, position_ms: u64, device_id: Option<&str>) -> Result<()> {
        let pos = position_ms.to_string();
        let mut params = vec![("position_ms", pos.as_str())];
        
        if let Some(d) = device_id {
            params.push(("device_id", d));
        }
        
        self.put_with_params("/me/player/seek", &params, None::<&()>).await
    }

    pub async fn set_repeat(&self, state: RepeatState, device_id: Option<&str>) -> Result<()> {
        let state_str = state.to_string();
        let mut params = vec![("state", state_str.as_str())];
        
        if let Some(d) = device_id {
            params.push(("device_id", d));
        }
        
        self.put_with_params("/me/player/repeat", &params, None::<&()>).await
    }

    pub async fn set_volume(&self, volume_percent: u32, device_id: Option<&str>) -> Result<()> {
        let vol = volume_percent.to_string();
        let mut params = vec![("volume_percent", vol.as_str())];
        
        if let Some(d) = device_id {
            params.push(("device_id", d));
        }
        
        self.put_with_params("/me/player/volume", &params, None::<&()>).await
    }

    pub async fn set_shuffle(&self, state: bool, device_id: Option<&str>) -> Result<()> {
        let state_str = state.to_string();
        let mut params = vec![("state", state_str.as_str())];
        
        if let Some(d) = device_id {
            params.push(("device_id", d));
        }
        
        self.put_with_params("/me/player/shuffle", &params, None::<&()>).await
    }

    pub async fn queue(&self, uri: &str, device_id: Option<&str>) -> Result<()> {
        let mut params = vec![("uri", uri)];
        
        if let Some(d) = device_id {
            params.push(("device_id", d));
        }
        
        self.post_with_params("/me/player/queue", &params, None::<&()>).await
    }

    pub async fn get_show(&self, show_id: &str, market: Option<&str>) -> Result<Show> {
        if let Some(m) = market {
            self.get_with_params(&format!("/shows/{}", show_id), &[("market", m)]).await
        } else {
            self.get(&format!("/shows/{}", show_id)).await
        }
    }

    pub async fn get_shows(&self, show_ids: &[&str], market: Option<&str>) -> Result<ShowsResponse> {
        let ids = show_ids.join(",");
        let mut params = vec![("ids", ids.as_str())];
        
        if let Some(m) = market {
            params.push(("market", m));
        }
        
        self.get_with_params("/shows", &params).await
    }

    pub async fn get_my_saved_shows(&self, limit: Option<u32>, offset: Option<u32>) -> Result<Paging<SavedShow>> {
        let mut params = Vec::new();
        let limit_str = limit.map(|l| l.to_string());
        let offset_str = offset.map(|o| o.to_string());
        
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(ref o) = offset_str {
            params.push(("offset", o.as_str()));
        }
        
        if params.is_empty() {
            self.get("/me/shows").await
        } else {
            self.get_with_params("/me/shows", &params).await
        }
    }

    pub async fn add_to_my_saved_shows(&self, show_ids: &[&str]) -> Result<()> {
        let body: Vec<&str> = show_ids.to_vec();
        self.put("/me/shows", Some(&body)).await
    }

    pub async fn remove_from_my_saved_shows(&self, show_ids: &[&str]) -> Result<()> {
        let body: Vec<&str> = show_ids.to_vec();
        self.delete("/me/shows", Some(&body)).await
    }

    pub async fn contains_my_saved_shows(&self, show_ids: &[&str]) -> Result<Vec<bool>> {
        let ids = show_ids.join(",");
        self.get_with_params("/me/shows/contains", &[("ids", &ids)]).await
    }

    pub async fn get_show_episodes(&self, show_id: &str, market: Option<&str>, limit: Option<u32>, offset: Option<u32>) -> Result<Paging<SimplifiedEpisode>> {
        let mut params = Vec::new();
        let limit_str = limit.map(|l| l.to_string());
        let offset_str = offset.map(|o| o.to_string());
        
        if let Some(m) = market {
            params.push(("market", m));
        }
        if let Some(ref l) = limit_str {
            params.push(("limit", l.as_str()));
        }
        if let Some(ref o) = offset_str {
            params.push(("offset", o.as_str()));
        }
        
        if params.is_empty() {
            self.get(&format!("/shows/{}/episodes", show_id)).await
        } else {
            self.get_with_params(&format!("/shows/{}/episodes", show_id), &params).await
        }
    }

    pub async fn get_episode(&self, episode_id: &str, market: Option<&str>) -> Result<Episode> {
        if let Some(m) = market {
            self.get_with_params(&format!("/episodes/{}", episode_id), &[("market", m)]).await
        } else {
            self.get(&format!("/episodes/{}", episode_id)).await
        }
    }

    pub async fn get_episodes(&self, episode_ids: &[&str], market: Option<&str>) -> Result<EpisodesResponse> {
        let ids = episode_ids.join(",");
        let mut params = vec![("ids", ids.as_str())];
        
        if let Some(m) = market {
            params.push(("market", m));
        }
        
        self.get_with_params("/episodes", &params).await
    }
}

impl Default for SpotifyClient {
    fn default() -> Self {
        Self::new()
    }
}

