//! Mutation input payloads (`upsert*` DTOs, orientation).

mod orientation_input;
mod photo_book_input;
mod playlist_input;
mod playlist_item_input;
mod scene_content_input;
mod scene_input;

pub use orientation_input::OrientationInput;
pub use photo_book_input::PhotoBookInput;
pub use playlist_input::PlaylistInput;
pub use playlist_item_input::PlaylistItemInput;
pub use scene_content_input::SceneContentInput;
pub use scene_input::SceneInput;
