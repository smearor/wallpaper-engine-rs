# wallpaper-engine-config

Standalone GTK4/libadwaita configuration application for the `wallpaperd`
daemon (WALLPAPER_ENGINE.md Phase 7). The app is a pure remote
client over `wallpaper-engine-client` - it shows live playback
state, activates scenes and rotations, edits playlists and scenes
and persists the configuration; it never imports `runtime`,
`engine` or the `gtk` renderer crate.

## Usage

```
wallpaper-engine-config [--endpoint http://127.0.0.1:7180/graphql]
```

`--endpoint` defaults to the daemon's `--graphql-listen` default
address. The same endpoint carries the `stateChanged`
subscription, so external changes (other clients, D-Bus, MCP)
appear live - no polling.

## Views

- **Now Playing** - active scene/playlist/item, transport controls
  (previous/play-pause/stop/next), volume, visibility toggle,
  suspend/resume.
- **Scenes** - activate on click; New/Edit/Remove via the scene
  editor (content, orientation, transition).
- **Playlists** - New/Edit/Remove via the playlist editor (kind,
  order, repeat, default duration, item add/reorder/edit/remove;
  files via file dialog, parameterized sources via the item
  editor).
- **Rotations** - activate on click; "freeze" pins the currently
  playing playlist. Rotations are config-file-defined - the wire
  protocol has no rotation CRUD.

## Apply vs. Apply & Save

Editors work on drafts. *Apply* sends `upsert*` mutations to the
runtime state (marked "unsaved changes" in the header); *Apply &
Save* appends `saveConfig`, which writes `config.toml` atomically.
The header's *Save*/*Reload* buttons persist or discard pending
changes.

## i18n

All UI strings are Fluent messages (`i18n/{en,de}/
wallpaper-engine-config.ftl`, embedded at compile time); the
desktop locale is detected via `i18n-embed`, English is the
fallback.

## Debian package

`cargo deb -p wallpaper-engine-config` ships the binary plus a
desktop entry (`usr/share/applications/wallpaper-engine-config.
desktop`).
