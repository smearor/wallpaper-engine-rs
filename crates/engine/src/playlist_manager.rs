use std::collections::BTreeMap;
use wallpaper_engine_model::Playlist;
use wallpaper_engine_model::PlaylistId;

/// Registry of all playlists (`PlaylistId` -> `Playlist`).
///
/// The runtime-state counterpart of the `[[playlists]]` config
/// section; `UpsertPlaylist`/`RemovePlaylist` mutate it.
#[derive(Debug, Default)]
pub(crate) struct PlaylistManager {
    playlists: BTreeMap<PlaylistId, Playlist>,
}

impl PlaylistManager {
    /// Builds the registry from configured playlists.
    pub(crate) fn new(playlists: impl IntoIterator<Item = Playlist>) -> Self {
        Self {
            playlists: playlists.into_iter().map(|playlist| (playlist.id.clone(), playlist)).collect(),
        }
    }

    /// Looks up a playlist by id.
    pub(crate) fn get(&self, id: &PlaylistId) -> Option<&Playlist> {
        self.playlists.get(id)
    }

    /// Looks up a playlist by id, mutably.
    pub(crate) fn get_mut(&mut self, id: &PlaylistId) -> Option<&mut Playlist> {
        self.playlists.get_mut(id)
    }

    /// Creates or replaces a playlist.
    pub(crate) fn upsert(&mut self, playlist: Playlist) {
        self.playlists.insert(playlist.id.clone(), playlist);
    }

    /// Removes a playlist.
    pub(crate) fn remove(&mut self, id: &PlaylistId) -> Option<Playlist> {
        self.playlists.remove(id)
    }

    /// Whether a playlist exists.
    pub(crate) fn contains(&self, id: &PlaylistId) -> bool {
        self.playlists.contains_key(id)
    }

    /// All playlists (for `to_file`/listing).
    pub(crate) fn all(&self) -> impl Iterator<Item = &Playlist> {
        self.playlists.values()
    }
}
