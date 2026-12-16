//! Mutation input objects - serde `Serialize` mirrors of the
//! schema's `*Input` types, built from model types.

mod item_input;
mod orientation_input;
mod photo_book_input;
mod playlist_input;
mod scene_content_input;
mod scene_input;
mod seat_input;

pub(crate) use item_input::ItemInput;
pub(crate) use orientation_input::OrientationInput;
pub(crate) use photo_book_input::PhotoBookInput;
pub(crate) use playlist_input::PlaylistInput;
pub(crate) use scene_content_input::SceneContentInput;
pub(crate) use scene_input::SceneInput;
pub(crate) use seat_input::SeatInput;
