//! Tool argument payloads - domain types directly
//! (`schemars::JsonSchema` behind the model's `schemars` feature),
//! no flat scalar DTOs.

mod get_playlist;
mod get_rotation;
mod get_scene;
mod remove_playlist;
mod remove_scene;
mod select;
mod set_effect_params;
mod set_fit_mode;
mod set_orientation;
mod set_playlist;
mod set_rotation;
mod set_scene;
mod set_transition;
mod set_visible;
mod set_volume;
mod upsert_playlist;
mod upsert_scene;

pub use get_playlist::GetPlaylistArgs;
pub use get_rotation::GetRotationArgs;
pub use get_scene::GetSceneArgs;
pub use remove_playlist::RemovePlaylistArgs;
pub use remove_scene::RemoveSceneArgs;
pub use select::SelectArgs;
pub use set_effect_params::SetEffectParamsArgs;
pub use set_fit_mode::SetFitModeArgs;
pub use set_orientation::SetOrientationArgs;
pub use set_playlist::SetPlaylistArgs;
pub use set_rotation::SetRotationArgs;
pub use set_scene::SetSceneArgs;
pub use set_transition::SetTransitionArgs;
pub use set_visible::SetVisibleArgs;
pub use set_volume::SetVolumeArgs;
pub use upsert_playlist::UpsertPlaylistArgs;
pub use upsert_scene::UpsertSceneArgs;
