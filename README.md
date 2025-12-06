# spotify-rs 🎵

a lightweight rust wrapper for the spotify web api. async, type-safe, no bullshit.

## install

add this to your `Cargo.toml`:

```toml
[dependencies]
spotify-rs = { git = "https://github.com/ege0x77czz/spotify-rs" }
tokio = { version = "1.0", features = ["full"] }
```

## quick start

```rust
use spotify_rs::SpotifyClient;

#[tokio::main]
async fn main() {
    let client = SpotifyClient::with_token("your_access_token");
    
    let me = client.get_me().await.unwrap();
    println!("sup {}", me.display_name.unwrap_or_default());
}
```

## what you can do

### user stuff

```rust
let me = client.get_me().await?;

let saved_tracks = client.get_my_saved_tracks(Some(20), Some(0)).await?;

client.add_to_my_saved_tracks(&["track_id_1", "track_id_2"]).await?;

let top_artists = client.get_my_top_artists(Some("medium_term"), Some(10), None).await?;

let top_tracks = client.get_my_top_tracks(Some("short_term"), Some(50), None).await?;

let recent = client.get_my_recently_played_tracks(Some(20), None, None).await?;
```

### search

```rust
use spotify_rs::SearchType;

let results = client.search("daft punk", &[SearchType::Artist, SearchType::Track], None, Some(10), None).await?;

let albums = client.search_albums("random access memories", None, Some(5), None).await?;

let tracks = client.search_tracks("get lucky", None, Some(10), None).await?;
```

### artists, albums, tracks

```rust
let artist = client.get_artist("artist_id").await?;

let artist_albums = client.get_artist_albums("artist_id", None, None, Some(20), None).await?;

let top_tracks = client.get_artist_top_tracks("artist_id", "US").await?;

let related = client.get_artist_related_artists("artist_id").await?;

let album = client.get_album("album_id", None).await?;

let album_tracks = client.get_album_tracks("album_id", Some(50), None, None).await?;

let track = client.get_track("track_id", None).await?;

let features = client.get_audio_features_for_track("track_id").await?;
```

### playlists

```rust
let my_playlists = client.get_user_playlists(None, Some(50), None).await?;

let playlist = client.get_playlist("playlist_id", None).await?;

let tracks = client.get_playlist_tracks("playlist_id", None, Some(100), None).await?;

let new_playlist = client.create_playlist("user_id", "my sick playlist", Some(true), Some(false), Some("fire tracks only")).await?;

client.add_tracks_to_playlist("playlist_id", &["spotify:track:xxx", "spotify:track:yyy"], None).await?;

client.change_playlist_details("playlist_id", Some("new name"), Some(false), None, None).await?;
```

### player control

```rust
use spotify_rs::{PlayOptions, RepeatState};

let devices = client.get_my_devices().await?;

let playback = client.get_my_current_playback_state(None).await?;

let current = client.get_my_current_playing_track(None).await?;

client.play(None).await?;

let opts = PlayOptions {
    context_uri: Some("spotify:album:xxx".to_string()),
    ..Default::default()
};
client.play(Some(&opts)).await?;

client.pause(None).await?;

client.skip_to_next(None).await?;

client.skip_to_previous(None).await?;

client.seek(30000, None).await?;

client.set_volume(50, None).await?;

client.set_shuffle(true, None).await?;

client.set_repeat(RepeatState::Track, None).await?;

client.queue("spotify:track:xxx", None).await?;
```

### follow stuff

```rust
client.follow_artists(&["artist_id_1", "artist_id_2"]).await?;

client.follow_users(&["user_id"]).await?;

client.follow_playlist("playlist_id", Some(true)).await?;

let following = client.is_following_artists(&["artist_id"]).await?;

let followed = client.get_followed_artists(None, Some(20)).await?;
```

### browse & recommendations

```rust
let featured = client.get_featured_playlists(None, None, None, Some(20), None).await?;

let new_releases = client.get_new_releases(None, Some(20), None).await?;

let categories = client.get_categories(None, None, Some(20), None).await?;

let genres = client.get_available_genre_seeds().await?;

let recs = client.get_recommendations(
    Some(&["artist_id"]),
    Some(&["pop", "rock"]),
    Some(&["track_id"]),
    Some(20),
    None
).await?;
```

### podcasts

```rust
let show = client.get_show("show_id", None).await?;

let episodes = client.get_show_episodes("show_id", None, Some(20), None).await?;

let episode = client.get_episode("episode_id", None).await?;

let saved_shows = client.get_my_saved_shows(Some(20), None).await?;

client.add_to_my_saved_shows(&["show_id"]).await?;
```

## error handling

```rust
use spotify_rs::{SpotifyClient, SpotifyError};

async fn do_stuff(client: &SpotifyClient) -> Result<(), SpotifyError> {
    match client.get_me().await {
        Ok(user) => println!("logged in as: {:?}", user.display_name),
        Err(SpotifyError::NoToken) => println!("bruh set your token first"),
        Err(SpotifyError::Api { status, message }) => println!("api said no: {} - {}", status, message),
        Err(e) => println!("something went wrong: {}", e),
    }
    Ok(())
}
```

## getting an access token

this lib doesn't handle auth. you gotta get a token yourself from spotify.

check out:
- https://developer.spotify.com/documentation/web-api/concepts/authorization
- use authorization code flow or implicit grant
- don't forget the scopes you need

## available methods

basically everything from the spotify web api:

- **user**: `get_me`, `get_user`
- **library**: `get_my_saved_tracks`, `add_to_my_saved_tracks`, `remove_from_my_saved_tracks`, `contains_my_saved_tracks`, same for albums and shows
- **personalization**: `get_my_top_artists`, `get_my_top_tracks`, `get_my_recently_played_tracks`
- **follow**: `follow_users`, `follow_artists`, `follow_playlist`, `unfollow_*`, `is_following_*`, `get_followed_artists`
- **playlists**: `get_user_playlists`, `get_playlist`, `get_playlist_tracks`, `create_playlist`, `change_playlist_details`, `add_tracks_to_playlist`, `remove_tracks_from_playlist`, `reorder_tracks_in_playlist`, `replace_tracks_in_playlist`, `upload_playlist_cover_image`
- **albums**: `get_album`, `get_albums`, `get_album_tracks`
- **artists**: `get_artist`, `get_artists`, `get_artist_albums`, `get_artist_top_tracks`, `get_artist_related_artists`
- **tracks**: `get_track`, `get_tracks`, `get_audio_features_for_track`, `get_audio_features_for_tracks`, `get_audio_analysis_for_track`
- **search**: `search`, `search_albums`, `search_artists`, `search_tracks`, `search_playlists`, `search_shows`, `search_episodes`
- **browse**: `get_featured_playlists`, `get_new_releases`, `get_categories`, `get_category`, `get_category_playlists`, `get_recommendations`, `get_available_genre_seeds`
- **player**: `get_my_devices`, `get_my_current_playback_state`, `get_my_current_playing_track`, `transfer_my_playback`, `play`, `pause`, `skip_to_next`, `skip_to_previous`, `seek`, `set_repeat`, `set_volume`, `set_shuffle`, `queue`
- **shows/episodes**: `get_show`, `get_shows`, `get_show_episodes`, `get_episode`, `get_episodes`, `get_my_saved_shows`, `add_to_my_saved_shows`, `remove_from_my_saved_shows`, `contains_my_saved_shows`

## license

mit - do whatever you want

## author

[ege0x77czz](https://github.com/ege0x77czz)

