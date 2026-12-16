use crate::EngineError;
use crate::config::Config;
use crate::config::ConfigFile;
use crate::config::InteractionConfig;
use crate::config::InteractionConfigFile;
use crate::config::ItemFile;
use crate::config::OrientationFile;
use crate::config::PlaylistFile;
use crate::config::RotationEntryFile;
use crate::config::RotationFile;
use crate::config::SceneContentFile;
use crate::config::SceneFile;
use smearor_commons_geometry::Degrees;
use smearor_commons_geometry::Rotation;
use smearor_commons_layout::Seat;
use smearor_commons_layout::TableAnchor;
use smearor_commons_layout::TableSide;
use std::collections::HashSet;
use std::path::PathBuf;
use wallpaper_engine_model::ApplicationRef;
use wallpaper_engine_model::EffectName;
use wallpaper_engine_model::EffectParams;
use wallpaper_engine_model::ImagePath;
use wallpaper_engine_model::ItemDuration;
use wallpaper_engine_model::MenuRef;
use wallpaper_engine_model::PhotoBookFolder;
use wallpaper_engine_model::PhotoBookProfile;
use wallpaper_engine_model::Playlist;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::PlaylistItem;
use wallpaper_engine_model::PlaylistName;
use wallpaper_engine_model::PlaylistRotation;
use wallpaper_engine_model::RotationEntry;
use wallpaper_engine_model::RotationInterval;
use wallpaper_engine_model::RotationName;
use wallpaper_engine_model::Scene;
use wallpaper_engine_model::SceneContent;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::SceneName;
use wallpaper_engine_model::SceneOrientation;
use wallpaper_engine_model::VideoPath;
use wallpaper_engine_model::WallpaperId;
use wallpaper_engine_model::WallpaperSource;

impl ConfigFile {
    /// Converts the raw TOML shape into a validated [`Config`].
    ///
    /// Rejects duplicate names, empty playlists/rotations, dangling
    /// references (scene -> playlist/rotation, rotation -> playlist),
    /// kind-incompatible items, ambiguous sources, zero durations and
    /// a missing/unknown `active_scene`.
    pub fn into_config(self, source_path: Option<PathBuf>) -> Result<Config, EngineError> {
        let playlists = self.playlists.iter().map(|playlist| playlist.to_domain()).collect::<Result<Vec<_>, _>>()?;
        reject_duplicates(playlists.iter().map(|playlist| playlist.id.as_str()), EngineError::DuplicatePlaylistName)?;

        let rotations = self.rotations.iter().map(|rotation| rotation.to_domain()).collect::<Result<Vec<_>, _>>()?;
        reject_duplicates(rotations.iter().map(|rotation| rotation.name.as_str()), EngineError::DuplicateRotationName)?;

        let scenes = self.scenes.iter().map(|scene| scene.to_domain()).collect::<Result<Vec<_>, _>>()?;
        reject_duplicates(scenes.iter().map(|scene| scene.id.as_str()), EngineError::DuplicateSceneName)?;

        let playlist_ids: HashSet<&str> = playlists.iter().map(|playlist| playlist.id.as_str()).collect();
        let rotation_names: HashSet<&str> = rotations.iter().map(|rotation| rotation.name.as_str()).collect();
        let scene_ids: HashSet<&str> = scenes.iter().map(|scene| scene.id.as_str()).collect();

        for rotation in &rotations {
            for entry in &rotation.entries {
                if !playlist_ids.contains(entry.playlist.as_str()) {
                    return Err(EngineError::PlaylistNotFound(entry.playlist.clone()));
                }
            }
        }
        for scene in &scenes {
            match &scene.content {
                SceneContent::Playlist(playlist) if !playlist_ids.contains(playlist.as_str()) => {
                    return Err(EngineError::PlaylistNotFound(playlist.clone()));
                }
                SceneContent::Rotation(rotation) if !rotation_names.contains(rotation.as_str()) => {
                    return Err(EngineError::RotationNotFound(rotation.clone()));
                }
                _ => {}
            }
        }

        let active_scene = self
            .active_scene
            .as_deref()
            .map(SceneId::new)
            .or_else(|| scenes.first().map(|scene| scene.id.clone()))
            .ok_or_else(|| EngineError::SceneNotFound(SceneId::new("<none>")))?;
        if !scene_ids.contains(active_scene.as_str()) {
            return Err(EngineError::SceneNotFound(active_scene));
        }

        Ok(Config {
            source_path,
            active_scene,
            layer: self.layer,
            interaction: InteractionConfig {
                enabled: self.interaction.enabled,
                endpoint: self.interaction.endpoint,
            },
            playlists,
            rotations,
            scenes,
        })
    }
}

impl Config {
    /// Converts back into the serializable TOML shape - used by
    /// `SaveConfig` to persist the runtime state.
    pub fn to_file(&self) -> ConfigFile {
        ConfigFile {
            active_scene: Some(self.active_scene.to_string()),
            layer: self.layer.clone(),
            interaction: InteractionConfigFile {
                enabled: self.interaction.enabled,
                endpoint: self.interaction.endpoint.clone(),
            },
            playlists: self.playlists.iter().map(PlaylistFile::from_domain).collect(),
            rotations: self.rotations.iter().map(RotationFile::from_domain).collect(),
            scenes: self.scenes.iter().map(SceneFile::from_domain).collect(),
        }
    }
}

impl PlaylistFile {
    fn to_domain(&self) -> Result<Playlist, EngineError> {
        let id = PlaylistId::new(&self.name);
        let mut items = Vec::with_capacity(self.items.len());
        let mut item_ids = HashSet::with_capacity(self.items.len());
        for (index, item) in self.items.iter().enumerate() {
            let item = item.to_domain(&self.name, index)?;
            if !item.source.fits_playlist(self.kind) {
                return Err(EngineError::IncompatibleItem {
                    playlist: self.name.clone(),
                    index,
                    kind: format!("{:?}", self.kind).to_lowercase(),
                });
            }
            if !item_ids.insert(item.id.as_str().to_owned()) {
                return Err(EngineError::DuplicateItemId {
                    playlist: self.name.clone(),
                    id: item.id.to_string(),
                });
            }
            items.push(item);
        }
        if items.is_empty() {
            return Err(EngineError::EmptyPlaylist(self.name.clone()));
        }
        Ok(Playlist {
            id: id.clone(),
            name: PlaylistName::new(&self.name),
            kind: self.kind,
            order: self.order,
            repeat: self.repeat,
            default_duration: self.default_duration_s.map(ItemDuration::from_secs).transpose()?,
            items,
        })
    }

    fn from_domain(playlist: &Playlist) -> Self {
        Self {
            name: playlist.name.to_string(),
            kind: playlist.kind,
            order: playlist.order,
            repeat: playlist.repeat,
            default_duration_s: playlist.default_duration.map(|duration| duration.as_secs()),
            items: playlist.items.iter().map(ItemFile::from_domain).collect(),
        }
    }
}

impl ItemFile {
    fn to_domain(&self, playlist: &str, index: usize) -> Result<PlaylistItem, EngineError> {
        let sources = [
            self.image.is_some(),
            self.video.is_some(),
            self.effect.is_some(),
            self.application.is_some(),
            self.photo_book.is_some(),
            self.menu.is_some(),
        ];
        if sources.iter().filter(|present| **present).count() != 1
            || (self.params.is_some() && self.effect.is_none())
            || (self.application_args.is_some() && self.application.is_none())
        {
            return Err(EngineError::InvalidItemSource {
                playlist: playlist.to_owned(),
                index,
            });
        }
        let source = if let Some(path) = &self.image {
            WallpaperSource::Image {
                path: ImagePath::new(path.clone()),
            }
        } else if let Some(path) = &self.video {
            WallpaperSource::Video {
                path: VideoPath::new(path.clone()),
            }
        } else if let Some(name) = &self.effect {
            let params = self
                .params
                .as_ref()
                .map(|table| serde_json::to_value(table).map(EffectParams::new))
                .transpose()?
                .unwrap_or_default();
            WallpaperSource::Effect {
                name: EffectName::new(name),
                params,
            }
        } else if let Some(app) = &self.application {
            WallpaperSource::Application {
                app: ApplicationRef::new(app),
                args: self.application_args.clone().unwrap_or_default(),
            }
        } else if let Some(photo_book) = &self.photo_book {
            WallpaperSource::PhotoBook {
                profile: photo_book.profile.as_deref().map(PhotoBookProfile::new),
                image_folder: photo_book.image_folder.clone().map(PhotoBookFolder::new),
                layer: photo_book.layer,
            }
        } else if let Some(menu) = &self.menu {
            WallpaperSource::Menu { menu: MenuRef::new(menu) }
        } else {
            return Err(EngineError::InvalidItemSource {
                playlist: playlist.to_owned(),
                index,
            });
        };
        Ok(PlaylistItem {
            id: self
                .id
                .clone()
                .map(WallpaperId::new)
                .unwrap_or_else(|| WallpaperId::new(ulid::Ulid::new().to_string())),
            source,
            duration: self.duration_s.map(ItemDuration::from_secs).transpose()?,
            loop_item: self.loop_item,
        })
    }

    fn from_domain(item: &PlaylistItem) -> Self {
        let mut file = Self {
            id: Some(item.id.to_string()),
            image: None,
            video: None,
            effect: None,
            params: None,
            application: None,
            application_args: None,
            photo_book: None,
            menu: None,
            duration_s: item.duration.map(|duration| duration.as_secs()),
            loop_item: item.loop_item,
        };
        match &item.source {
            WallpaperSource::Image { path } => file.image = Some(path.as_path().to_path_buf()),
            WallpaperSource::Video { path } => file.video = Some(path.as_path().to_path_buf()),
            WallpaperSource::Effect { name, params } => {
                file.effect = Some(name.to_string());
                file.params = serde_json::from_value::<toml::Table>(params.as_value().clone())
                    .ok()
                    .filter(|table| !table.is_empty());
            }
            WallpaperSource::Application { app, args } => {
                file.application = Some(app.to_string());
                file.application_args = (!args.is_empty()).then(|| args.clone());
            }
            WallpaperSource::PhotoBook { profile, image_folder, layer } => {
                file.photo_book = Some(crate::config::PhotoBookFile {
                    profile: profile.as_ref().map(ToString::to_string),
                    image_folder: image_folder.as_ref().map(|folder| folder.as_path().to_path_buf()),
                    layer: *layer,
                });
            }
            WallpaperSource::Menu { menu } => file.menu = Some(menu.to_string()),
        }
        file
    }
}

impl RotationFile {
    fn to_domain(&self) -> Result<PlaylistRotation, EngineError> {
        if self.entries.is_empty() {
            return Err(EngineError::EmptyRotation(self.name.clone()));
        }
        let entries = self
            .entries
            .iter()
            .map(|entry| {
                Ok(RotationEntry {
                    playlist: PlaylistId::new(&entry.playlist),
                    duration: RotationInterval::from_secs(entry.duration_s)?,
                })
            })
            .collect::<Result<Vec<_>, EngineError>>()?;
        Ok(PlaylistRotation::new(RotationName::new(&self.name), entries, self.transition))
    }

    fn from_domain(rotation: &PlaylistRotation) -> Self {
        Self {
            name: rotation.name.to_string(),
            transition: rotation.transition,
            entries: rotation
                .entries
                .iter()
                .map(|entry| RotationEntryFile {
                    playlist: entry.playlist.to_string(),
                    duration_s: entry.duration.as_secs(),
                })
                .collect(),
        }
    }
}

impl SceneFile {
    fn to_domain(&self) -> Result<Scene, EngineError> {
        let content = match (&self.content.playlist, &self.content.rotation) {
            (Some(playlist), None) => SceneContent::Playlist(PlaylistId::new(playlist)),
            (None, Some(rotation)) => SceneContent::Rotation(RotationName::new(rotation)),
            _ => return Err(EngineError::InvalidSceneContent { scene: self.name.clone() }),
        };
        let orientation = self.orientation.to_domain(&self.name)?;
        Ok(Scene {
            id: SceneId::new(&self.name),
            name: SceneName::new(&self.name),
            content,
            orientation,
            transition: self.transition,
            layer: self.layer.clone(),
        })
    }

    fn from_domain(scene: &Scene) -> Self {
        let content = match &scene.content {
            SceneContent::Playlist(playlist) => SceneContentFile {
                playlist: Some(playlist.to_string()),
                rotation: None,
            },
            SceneContent::Rotation(rotation) => SceneContentFile {
                playlist: None,
                rotation: Some(rotation.to_string()),
            },
        };
        let orientation = match &scene.orientation {
            SceneOrientation::Seat(seat) => OrientationFile {
                seat: Some(anchor_name(seat.anchor)),
                degrees: None,
            },
            SceneOrientation::Degrees(rotation) => OrientationFile {
                seat: None,
                degrees: Some(Degrees::new(rotation.degrees())),
            },
        };
        Self {
            name: scene.name.to_string(),
            content,
            orientation,
            transition: scene.transition,
            layer: scene.layer.clone(),
        }
    }
}

impl OrientationFile {
    fn to_domain(&self, scene: &str) -> Result<SceneOrientation, EngineError> {
        match (&self.seat, self.degrees) {
            (Some(seat), None) => {
                let anchor = parse_table_anchor(seat).ok_or_else(|| EngineError::UnknownSeatName {
                    scene: scene.to_owned(),
                    seat: seat.clone(),
                })?;
                Ok(SceneOrientation::Seat(Seat { anchor, offset: None }))
            }
            (None, Some(degrees)) => Ok(SceneOrientation::Degrees(Rotation::from_degrees(degrees.as_f64()))),
            (None, None) => Ok(SceneOrientation::default()),
            _ => Err(EngineError::InvalidOrientation { scene: scene.to_owned() }),
        }
    }
}

/// Maps seat names to table anchors: table-side names and the
/// cardinal aliases used in configuration files (`south` faces the
/// bottom edge, `north` the top edge, `east` the right, `west` the
/// left) plus every `TableAnchor` spelling (corner seats like
/// `bottom_left` come through `TableAnchor::from_str`).
fn parse_table_anchor(name: &str) -> Option<TableAnchor> {
    let side = match name.to_lowercase().as_str() {
        "bottom" | "south" => Some(TableSide::Bottom),
        "left" | "west" => Some(TableSide::Left),
        "top" | "north" => Some(TableSide::Top),
        "right" | "east" => Some(TableSide::Right),
        _ => None,
    };
    side.map(TableAnchor::Side).or_else(|| name.parse::<TableAnchor>().ok())
}

/// The preferred config spelling of a [`TableAnchor`] - cardinal
/// names read more naturally on a physical table; corner seats keep
/// their `TableCorner` spelling.
fn anchor_name(anchor: TableAnchor) -> String {
    match anchor {
        TableAnchor::Side(TableSide::Bottom) => "south".to_owned(),
        TableAnchor::Side(TableSide::Left) => "west".to_owned(),
        TableAnchor::Side(TableSide::Top) => "north".to_owned(),
        TableAnchor::Side(TableSide::Right) => "east".to_owned(),
        anchor @ TableAnchor::Corner(_) => anchor.to_string(),
    }
}

fn reject_duplicates<'a>(names: impl Iterator<Item = &'a str>, error: impl Fn(String) -> EngineError) -> Result<(), EngineError> {
    let mut seen = HashSet::new();
    for name in names {
        if !seen.insert(name) {
            return Err(error(name.to_owned()));
        }
    }
    Ok(())
}
