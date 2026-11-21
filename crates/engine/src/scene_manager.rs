use std::collections::BTreeMap;
use wallpaper_engine_model::Scene;
use wallpaper_engine_model::SceneId;

/// Registry of all scenes plus the active scene pointer.
#[derive(Debug)]
pub(crate) struct SceneManager {
    scenes: BTreeMap<SceneId, Scene>,
    active: SceneId,
}

impl SceneManager {
    /// Builds the registry; `active` must be present.
    pub(crate) fn new(scenes: impl IntoIterator<Item = Scene>, active: SceneId) -> Self {
        Self {
            scenes: scenes.into_iter().map(|scene| (scene.id.clone(), scene)).collect(),
            active,
        }
    }

    /// The active scene id.
    pub(crate) fn active_id(&self) -> &SceneId {
        &self.active
    }

    /// The active scene, if it still exists.
    pub(crate) fn active(&self) -> Option<&Scene> {
        self.scenes.get(&self.active)
    }

    /// Marks a scene as active.
    pub(crate) fn set_active(&mut self, id: SceneId) {
        self.active = id;
    }

    /// Looks up a scene by id.
    pub(crate) fn get(&self, id: &SceneId) -> Option<&Scene> {
        self.scenes.get(id)
    }

    /// Creates or replaces a scene.
    pub(crate) fn upsert(&mut self, scene: Scene) {
        self.scenes.insert(scene.id.clone(), scene);
    }

    /// Removes a scene.
    pub(crate) fn remove(&mut self, id: &SceneId) -> Option<Scene> {
        self.scenes.remove(id)
    }

    /// All scenes (for `to_file`/listing).
    pub(crate) fn all(&self) -> impl Iterator<Item = &Scene> {
        self.scenes.values()
    }
}
