//! `PhotoBookController` - drives a `photo-bookd` instance over its
//! GraphQL endpoint: applies item overrides and mirrors engine
//! lifecycle/playback.

use crate::AppsError;
use crate::PhotoBookSpec;
use crate::photo_book_spec::layer_name;
use photo_book_client::Endpoint;
use photo_book_client::PhotoBookClient;
use std::time::Duration;
use tracing::debug;

/// How long a freshly spawned `photo-bookd` gets to answer its
/// GraphQL endpoint before the activation attempt fails.
const ENDPOINT_TIMEOUT: Duration = Duration::from_secs(15);

/// The poll cadence while waiting for the endpoint.
const PROBE_INTERVAL: Duration = Duration::from_millis(250);

/// GraphQL driver for the photo-book daemon. The last applied spec
/// is remembered so repeated reconciles only push playback changes.
pub(crate) struct PhotoBookController {
    /// The typed photo-book GraphQL client.
    client: PhotoBookClient,
    /// The last applied item overrides.
    applied: Option<PhotoBookSpec>,
}

impl PhotoBookController {
    /// Wraps a client bound to `endpoint`.
    pub fn new(endpoint: Endpoint) -> Self {
        Self {
            client: PhotoBookClient::new(endpoint),
            applied: None,
        }
    }

    /// Whether the endpoint answers `current`.
    pub async fn reachable(&self) -> bool {
        self.client.current().await.is_ok()
    }

    /// Polls [`Self::reachable`] until the endpoint comes up or
    /// `ENDPOINT_TIMEOUT` passes.
    pub async fn wait_reachable(&self) -> bool {
        let deadline = tokio::time::Instant::now() + ENDPOINT_TIMEOUT;
        while tokio::time::Instant::now() < deadline {
            if self.reachable().await {
                return true;
            }
            tokio::time::sleep(PROBE_INTERVAL).await;
        }
        false
    }

    /// Applies `spec` (profile, image folder, layer), lifts
    /// suspension and mirrors `paused` onto the presentation - a
    /// single `current` poll decides resume and pause/play.
    pub async fn activate(&mut self, spec: &PhotoBookSpec, paused: bool) -> Result<(), AppsError> {
        if self.applied.as_ref() != Some(spec) {
            debug!(?spec, "applying photo-book overrides");
            if let Some(layer) = spec.layer {
                self.client.set_layer(&layer_name(layer)).await?;
            }
            if let Some(profile) = &spec.profile {
                self.client.switch_profile(profile.as_str()).await?;
            }
            if let Some(folder) = &spec.image_folder {
                self.client.set_image_folder(Some(&folder.as_path().to_string_lossy())).await?;
            }
            self.applied = Some(spec.clone());
        }
        let snapshot = self.client.current().await?;
        if snapshot.suspended {
            self.client.resume().await?;
        }
        match (paused, snapshot.paused) {
            (true, false) => self.client.pause().await.map(|_| ())?,
            (false, true) => self.client.play().await.map(|_| ())?,
            _ => {}
        }
        Ok(())
    }

    /// Mirrors the engine playback state alone (verify ticks): the
    /// `current` poll decides whether pause/play is needed.
    pub async fn sync_playback(&self, paused: bool) -> Result<(), AppsError> {
        match (paused, self.client.current().await?.paused) {
            (true, false) => self.client.pause().await.map(|_| ())?,
            (false, true) => self.client.play().await.map(|_| ())?,
            _ => {}
        }
        Ok(())
    }

    /// Suspends the presentation - the surface unmaps, the board
    /// state is kept for the next activation.
    pub async fn suspend(&self) -> Result<(), AppsError> {
        self.client.suspend().await?;
        Ok(())
    }
}
