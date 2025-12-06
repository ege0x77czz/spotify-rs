use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Image {
    pub url: String,
    pub height: Option<u32>,
    pub width: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalUrls {
    pub spotify: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalIds {
    pub isrc: Option<String>,
    pub ean: Option<String>,
    pub upc: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Followers {
    pub href: Option<String>,
    pub total: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub external_urls: Option<ExternalUrls>,
    pub followers: Option<Followers>,
    pub href: Option<String>,
    pub images: Option<Vec<Image>>,
    pub country: Option<String>,
    pub product: Option<String>,
    #[serde(rename = "type")]
    pub user_type: Option<String>,
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artist {
    pub id: String,
    pub name: String,
    pub external_urls: Option<ExternalUrls>,
    pub followers: Option<Followers>,
    pub genres: Option<Vec<String>>,
    pub href: Option<String>,
    pub images: Option<Vec<Image>>,
    pub popularity: Option<u32>,
    #[serde(rename = "type")]
    pub artist_type: Option<String>,
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimplifiedArtist {
    pub id: String,
    pub name: String,
    pub external_urls: Option<ExternalUrls>,
    pub href: Option<String>,
    #[serde(rename = "type")]
    pub artist_type: Option<String>,
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Album {
    pub id: String,
    pub name: String,
    pub album_type: Option<String>,
    pub artists: Option<Vec<SimplifiedArtist>>,
    pub available_markets: Option<Vec<String>>,
    pub external_urls: Option<ExternalUrls>,
    pub href: Option<String>,
    pub images: Option<Vec<Image>>,
    pub release_date: Option<String>,
    pub release_date_precision: Option<String>,
    pub total_tracks: Option<u32>,
    #[serde(rename = "type")]
    pub album_object_type: Option<String>,
    pub uri: Option<String>,
    pub tracks: Option<Paging<SimplifiedTrack>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimplifiedAlbum {
    pub id: String,
    pub name: String,
    pub album_type: Option<String>,
    pub artists: Option<Vec<SimplifiedArtist>>,
    pub available_markets: Option<Vec<String>>,
    pub external_urls: Option<ExternalUrls>,
    pub href: Option<String>,
    pub images: Option<Vec<Image>>,
    pub release_date: Option<String>,
    pub release_date_precision: Option<String>,
    pub total_tracks: Option<u32>,
    #[serde(rename = "type")]
    pub album_object_type: Option<String>,
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    pub name: String,
    pub album: Option<SimplifiedAlbum>,
    pub artists: Option<Vec<SimplifiedArtist>>,
    pub available_markets: Option<Vec<String>>,
    pub disc_number: Option<u32>,
    pub duration_ms: Option<u32>,
    pub explicit: Option<bool>,
    pub external_ids: Option<ExternalIds>,
    pub external_urls: Option<ExternalUrls>,
    pub href: Option<String>,
    pub is_local: Option<bool>,
    pub is_playable: Option<bool>,
    pub popularity: Option<u32>,
    pub preview_url: Option<String>,
    pub track_number: Option<u32>,
    #[serde(rename = "type")]
    pub track_type: Option<String>,
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimplifiedTrack {
    pub id: String,
    pub name: String,
    pub artists: Option<Vec<SimplifiedArtist>>,
    pub available_markets: Option<Vec<String>>,
    pub disc_number: Option<u32>,
    pub duration_ms: Option<u32>,
    pub explicit: Option<bool>,
    pub external_urls: Option<ExternalUrls>,
    pub href: Option<String>,
    pub is_local: Option<bool>,
    pub is_playable: Option<bool>,
    pub preview_url: Option<String>,
    pub track_number: Option<u32>,
    #[serde(rename = "type")]
    pub track_type: Option<String>,
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Paging<T> {
    pub href: Option<String>,
    pub items: Vec<T>,
    pub limit: Option<u32>,
    pub next: Option<String>,
    pub offset: Option<u32>,
    pub previous: Option<String>,
    pub total: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CursorPaging<T> {
    pub href: Option<String>,
    pub items: Vec<T>,
    pub limit: Option<u32>,
    pub next: Option<String>,
    pub cursors: Option<Cursors>,
    pub total: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cursors {
    pub after: Option<String>,
    pub before: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub collaborative: Option<bool>,
    pub description: Option<String>,
    pub external_urls: Option<ExternalUrls>,
    pub followers: Option<Followers>,
    pub href: Option<String>,
    pub images: Option<Vec<Image>>,
    pub owner: Option<User>,
    pub public: Option<bool>,
    pub snapshot_id: Option<String>,
    pub tracks: Option<Paging<PlaylistTrack>>,
    #[serde(rename = "type")]
    pub playlist_type: Option<String>,
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimplifiedPlaylist {
    pub id: String,
    pub name: String,
    pub collaborative: Option<bool>,
    pub description: Option<String>,
    pub external_urls: Option<ExternalUrls>,
    pub href: Option<String>,
    pub images: Option<Vec<Image>>,
    pub owner: Option<User>,
    pub public: Option<bool>,
    pub snapshot_id: Option<String>,
    pub tracks: Option<PlaylistTracksRef>,
    #[serde(rename = "type")]
    pub playlist_type: Option<String>,
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistTracksRef {
    pub href: Option<String>,
    pub total: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistTrack {
    pub added_at: Option<String>,
    pub added_by: Option<User>,
    pub is_local: Option<bool>,
    pub track: Option<Track>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedTrack {
    pub added_at: Option<String>,
    pub track: Track,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedAlbum {
    pub added_at: Option<String>,
    pub album: Album,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedShow {
    pub added_at: Option<String>,
    pub show: Show,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub href: Option<String>,
    pub icons: Option<Vec<Image>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Categories {
    pub categories: Paging<Category>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeaturedPlaylists {
    pub message: Option<String>,
    pub playlists: Paging<SimplifiedPlaylist>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewReleases {
    pub albums: Paging<SimplifiedAlbum>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryPlaylists {
    pub playlists: Paging<SimplifiedPlaylist>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub albums: Option<Paging<SimplifiedAlbum>>,
    pub artists: Option<Paging<Artist>>,
    pub tracks: Option<Paging<Track>>,
    pub playlists: Option<Paging<SimplifiedPlaylist>>,
    pub shows: Option<Paging<SimplifiedShow>>,
    pub episodes: Option<Paging<SimplifiedEpisode>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioFeatures {
    pub id: String,
    pub acousticness: Option<f32>,
    pub analysis_url: Option<String>,
    pub danceability: Option<f32>,
    pub duration_ms: Option<u32>,
    pub energy: Option<f32>,
    pub instrumentalness: Option<f32>,
    pub key: Option<i32>,
    pub liveness: Option<f32>,
    pub loudness: Option<f32>,
    pub mode: Option<i32>,
    pub speechiness: Option<f32>,
    pub tempo: Option<f32>,
    pub time_signature: Option<i32>,
    pub track_href: Option<String>,
    #[serde(rename = "type")]
    pub feature_type: Option<String>,
    pub uri: Option<String>,
    pub valence: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioFeaturesResponse {
    pub audio_features: Vec<Option<AudioFeatures>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioAnalysis {
    pub bars: Option<Vec<TimeInterval>>,
    pub beats: Option<Vec<TimeInterval>>,
    pub sections: Option<Vec<Section>>,
    pub segments: Option<Vec<Segment>>,
    pub tatums: Option<Vec<TimeInterval>>,
    pub track: Option<AudioAnalysisTrack>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeInterval {
    pub start: Option<f32>,
    pub duration: Option<f32>,
    pub confidence: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Section {
    pub start: Option<f32>,
    pub duration: Option<f32>,
    pub confidence: Option<f32>,
    pub loudness: Option<f32>,
    pub tempo: Option<f32>,
    pub tempo_confidence: Option<f32>,
    pub key: Option<i32>,
    pub key_confidence: Option<f32>,
    pub mode: Option<i32>,
    pub mode_confidence: Option<f32>,
    pub time_signature: Option<i32>,
    pub time_signature_confidence: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Segment {
    pub start: Option<f32>,
    pub duration: Option<f32>,
    pub confidence: Option<f32>,
    pub loudness_start: Option<f32>,
    pub loudness_max: Option<f32>,
    pub loudness_max_time: Option<f32>,
    pub loudness_end: Option<f32>,
    pub pitches: Option<Vec<f32>>,
    pub timbre: Option<Vec<f32>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioAnalysisTrack {
    pub duration: Option<f32>,
    pub sample_md5: Option<String>,
    pub offset_seconds: Option<i32>,
    pub window_seconds: Option<i32>,
    pub analysis_sample_rate: Option<i32>,
    pub analysis_channels: Option<i32>,
    pub end_of_fade_in: Option<f32>,
    pub start_of_fade_out: Option<f32>,
    pub loudness: Option<f32>,
    pub tempo: Option<f32>,
    pub tempo_confidence: Option<f32>,
    pub time_signature: Option<i32>,
    pub time_signature_confidence: Option<f32>,
    pub key: Option<i32>,
    pub key_confidence: Option<f32>,
    pub mode: Option<i32>,
    pub mode_confidence: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendations {
    pub seeds: Vec<RecommendationSeed>,
    pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationSeed {
    pub after_filtering_size: Option<u32>,
    pub after_relinking_size: Option<u32>,
    pub href: Option<String>,
    pub id: Option<String>,
    pub initial_pool_size: Option<u32>,
    #[serde(rename = "type")]
    pub seed_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvailableGenreSeeds {
    pub genres: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: Option<String>,
    pub is_active: Option<bool>,
    pub is_private_session: Option<bool>,
    pub is_restricted: Option<bool>,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub device_type: Option<String>,
    pub volume_percent: Option<u32>,
    pub supports_volume: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Devices {
    pub devices: Vec<Device>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrentPlayback {
    pub device: Option<Device>,
    pub repeat_state: Option<String>,
    pub shuffle_state: Option<bool>,
    pub context: Option<Context>,
    pub timestamp: Option<u64>,
    pub progress_ms: Option<u64>,
    pub is_playing: Option<bool>,
    pub item: Option<Track>,
    pub currently_playing_type: Option<String>,
    pub actions: Option<Actions>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrentlyPlaying {
    pub context: Option<Context>,
    pub timestamp: Option<u64>,
    pub progress_ms: Option<u64>,
    pub is_playing: Option<bool>,
    pub item: Option<Track>,
    pub currently_playing_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Context {
    #[serde(rename = "type")]
    pub context_type: Option<String>,
    pub href: Option<String>,
    pub external_urls: Option<ExternalUrls>,
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Actions {
    pub disallows: Option<Disallows>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Disallows {
    pub interrupting_playback: Option<bool>,
    pub pausing: Option<bool>,
    pub resuming: Option<bool>,
    pub seeking: Option<bool>,
    pub skipping_next: Option<bool>,
    pub skipping_prev: Option<bool>,
    pub toggling_repeat_context: Option<bool>,
    pub toggling_shuffle: Option<bool>,
    pub toggling_repeat_track: Option<bool>,
    pub transferring_playback: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayHistory {
    pub track: SimplifiedTrack,
    pub played_at: String,
    pub context: Option<Context>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Show {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub explicit: Option<bool>,
    pub external_urls: Option<ExternalUrls>,
    pub href: Option<String>,
    pub html_description: Option<String>,
    pub images: Option<Vec<Image>>,
    pub is_externally_hosted: Option<bool>,
    pub languages: Option<Vec<String>>,
    pub media_type: Option<String>,
    pub publisher: Option<String>,
    pub total_episodes: Option<u32>,
    #[serde(rename = "type")]
    pub show_type: Option<String>,
    pub uri: Option<String>,
    pub episodes: Option<Paging<SimplifiedEpisode>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimplifiedShow {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub explicit: Option<bool>,
    pub external_urls: Option<ExternalUrls>,
    pub href: Option<String>,
    pub html_description: Option<String>,
    pub images: Option<Vec<Image>>,
    pub is_externally_hosted: Option<bool>,
    pub languages: Option<Vec<String>>,
    pub media_type: Option<String>,
    pub publisher: Option<String>,
    pub total_episodes: Option<u32>,
    #[serde(rename = "type")]
    pub show_type: Option<String>,
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Episode {
    pub id: String,
    pub name: String,
    pub audio_preview_url: Option<String>,
    pub description: Option<String>,
    pub duration_ms: Option<u32>,
    pub explicit: Option<bool>,
    pub external_urls: Option<ExternalUrls>,
    pub href: Option<String>,
    pub html_description: Option<String>,
    pub images: Option<Vec<Image>>,
    pub is_externally_hosted: Option<bool>,
    pub is_playable: Option<bool>,
    pub language: Option<String>,
    pub languages: Option<Vec<String>>,
    pub release_date: Option<String>,
    pub release_date_precision: Option<String>,
    pub resume_point: Option<ResumePoint>,
    pub show: Option<SimplifiedShow>,
    #[serde(rename = "type")]
    pub episode_type: Option<String>,
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimplifiedEpisode {
    pub id: String,
    pub name: String,
    pub audio_preview_url: Option<String>,
    pub description: Option<String>,
    pub duration_ms: Option<u32>,
    pub explicit: Option<bool>,
    pub external_urls: Option<ExternalUrls>,
    pub href: Option<String>,
    pub html_description: Option<String>,
    pub images: Option<Vec<Image>>,
    pub is_externally_hosted: Option<bool>,
    pub is_playable: Option<bool>,
    pub language: Option<String>,
    pub languages: Option<Vec<String>>,
    pub release_date: Option<String>,
    pub release_date_precision: Option<String>,
    pub resume_point: Option<ResumePoint>,
    #[serde(rename = "type")]
    pub episode_type: Option<String>,
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumePoint {
    pub fully_played: Option<bool>,
    pub resume_position_ms: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistsResponse {
    pub artists: Vec<Artist>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlbumsResponse {
    pub albums: Vec<Album>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TracksResponse {
    pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShowsResponse {
    pub shows: Vec<Show>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpisodesResponse {
    pub episodes: Vec<Episode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistsTopTracksResponse {
    pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelatedArtistsResponse {
    pub artists: Vec<Artist>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FollowedArtistsResponse {
    pub artists: CursorPaging<Artist>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotResponse {
    pub snapshot_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiError {
    pub error: ApiErrorDetails,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorDetails {
    pub status: u16,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlayOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_uri: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uris: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<PlayOffset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayOffset {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackUri {
    pub uri: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub positions: Option<Vec<u32>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepeatState {
    Track,
    Context,
    Off,
}

impl std::fmt::Display for RepeatState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RepeatState::Track => write!(f, "track"),
            RepeatState::Context => write!(f, "context"),
            RepeatState::Off => write!(f, "off"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchType {
    Album,
    Artist,
    Playlist,
    Track,
    Show,
    Episode,
}

impl std::fmt::Display for SearchType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SearchType::Album => write!(f, "album"),
            SearchType::Artist => write!(f, "artist"),
            SearchType::Playlist => write!(f, "playlist"),
            SearchType::Track => write!(f, "track"),
            SearchType::Show => write!(f, "show"),
            SearchType::Episode => write!(f, "episode"),
        }
    }
}

