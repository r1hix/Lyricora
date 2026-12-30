use std::collections::HashMap;
use std::sync::Arc;

use futures_util::StreamExt;
use lyricora_core::platform::PlaybackObserver;
use tokio::sync::watch;
use zbus::fdo::{DBusProxy, PropertiesProxy};
use zbus::wire::{ObjectPath, OwnedVariant};
use zbus::{Connection, Proxy};

use crate::adapter::{MediaEventEmitter, MonotonicClock, NormalizedMediaState, SystemMonotonicClock};
use crate::error::MediaError;
use crate::filter::PlayerFilter;
use crate::linux_mapping::{
    classify_mpris_owner_change, mpris_metadata_to_track, mpris_micros_to_secs,
    parse_mpris_playback_status, MprisMetadata, MprisOwnerAction, MPRIS_OBJECT_PATH,
    MPRIS_PLAYER_INTERFACE,
};

/// Linux MPRIS D-Bus observer filtered to Spotify by default.
pub struct MprisSpotifyObserver {
    filter: PlayerFilter,
    clock: Arc<dyn MonotonicClock>,
}

impl Default for MprisSpotifyObserver {
    fn default() -> Self {
        Self::new(PlayerFilter::SpotifyOnly, Arc::new(SystemMonotonicClock::new()))
    }
}

impl MprisSpotifyObserver {
    pub fn new(filter: PlayerFilter, clock: Arc<dyn MonotonicClock>) -> Self {
        Self { filter, clock }
    }

    /// Connects to the D-Bus session bus and pushes normalized Spotify playback events into
    /// `observer` until `shutdown` transitions to `true`.
    pub async fn run<O: PlaybackObserver>(
        &self,
        observer: O,
        mut shutdown: watch::Receiver<bool>,
    ) -> Result<(), MediaError> {
        let connection = Connection::session()
            .await
            .map_err(|e| MediaError::Connection {
                message: e.to_string(),
            })?;

        let dbus_proxy = DBusProxy::new(&connection)
            .await
            .map_err(|e| MediaError::Connection {
                message: e.to_string(),
            })?;

        let mut owner_changes = dbus_proxy
            .receive_name_owner_changed()
            .await
            .map_err(|e| MediaError::Protocol {
                message: e.to_string(),
            })?;

        let mut emitter = MediaEventEmitter::new(observer);
        let mut active_bus: Option<String> = find_active_spotify_bus(&dbus_proxy, self.filter).await?;

        if let Some(bus_name) = active_bus.clone() {
            if let Ok(state) = read_player_snapshot(&connection, &bus_name).await {
                emitter.apply_snapshot(state, self.clock.now_ns());
            }
        }

        loop {
            if *shutdown.borrow() {
                return Ok(());
            }

            if let Some(bus_name) = active_bus.clone() {
                let props_proxy = PropertiesProxy::builder(&connection)
                    .destination(bus_name.as_str())
                    .map_err(|e| MediaError::Protocol {
                        message: e.to_string(),
                    })?
                    .path(MPRIS_OBJECT_PATH)
                    .map_err(|e| MediaError::Protocol {
                        message: e.to_string(),
                    })?
                    .build()
                    .await
                    .map_err(|e| MediaError::Connection {
                        message: e.to_string(),
                    })?;

                let player_proxy = Proxy::new(
                    &connection,
                    bus_name.as_str(),
                    MPRIS_OBJECT_PATH,
                    MPRIS_PLAYER_INTERFACE,
                )
                .await
                .map_err(|e| MediaError::Connection {
                    message: e.to_string(),
                })?;

                let mut prop_stream = props_proxy
                    .receive_properties_changed()
                    .await
                    .map_err(|e| MediaError::Protocol {
                        message: e.to_string(),
                    })?;

                let mut seek_stream = player_proxy
                    .receive_signal("Seeked")
                    .await
                    .map_err(|e| MediaError::Protocol {
                        message: e.to_string(),
                    })?;

                // Re-sync state when attaching so no transition between discovery and subscribe is lost.
                if let Ok(state) = read_player_snapshot(&connection, &bus_name).await {
                    emitter.apply_snapshot(state, self.clock.now_ns());
                }

                loop {
                    tokio::select! {
                        changed = shutdown.changed() => {
                            if changed.is_err() || *shutdown.borrow() {
                                return Ok(());
                            }
                        }
                        maybe_owner = owner_changes.next() => {
                            let Some(signal) = maybe_owner else {
                                return Err(MediaError::Connection {
                                    message: "NameOwnerChanged stream ended".into(),
                                });
                            };
                            if let Ok(args) = signal.args() {
                                match classify_mpris_owner_change(
                                    self.filter,
                                    args.name().as_str(),
                                    args.new_owner().as_deref().unwrap_or(""),
                                ) {
                                    MprisOwnerAction::Detach { bus_name: gone } if gone == bus_name => {
                                        active_bus = None;
                                        emitter.clear(self.clock.now_ns());
                                        break;
                                    }
                                    MprisOwnerAction::Attach { bus_name: new_bus } if new_bus != bus_name => {
                                        active_bus = Some(new_bus);
                                        break;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        maybe_prop = prop_stream.next() => {
                            let Some(signal) = maybe_prop else {
                                active_bus = None;
                                emitter.clear(self.clock.now_ns());
                                break;
                            };
                            if let Ok(args) = signal.args() {
                                if args.interface_name().as_str() == MPRIS_PLAYER_INTERFACE {
                                    if let Ok(state) = read_player_snapshot(&connection, &bus_name).await {
                                        emitter.apply_snapshot(state, self.clock.now_ns());
                                    }
                                }
                            }
                        }
                        maybe_seek = seek_stream.next() => {
                            if let Some(msg) = maybe_seek {
                                if let Ok(pos_micros) = msg.body().deserialize::<i64>() {
                                    emitter.emit_position(
                                        mpris_micros_to_secs(pos_micros),
                                        self.clock.now_ns(),
                                    );
                                }
                            }
                        }
                    }
                }
            } else {
                tokio::select! {
                    changed = shutdown.changed() => {
                        if changed.is_err() || *shutdown.borrow() {
                            return Ok(());
                        }
                    }
                    maybe_owner = owner_changes.next() => {
                        let Some(signal) = maybe_owner else {
                            return Err(MediaError::Connection {
                                message: "NameOwnerChanged stream ended".into(),
                            });
                        };
                        if let Ok(args) = signal.args() {
                            if let MprisOwnerAction::Attach { bus_name } = classify_mpris_owner_change(
                                self.filter,
                                args.name().as_str(),
                                args.new_owner().as_deref().unwrap_or(""),
                            ) {
                                active_bus = Some(bus_name);
                            }
                        }
                    }
                }
            }
        }
    }
}

async fn find_active_spotify_bus(
    dbus_proxy: &DBusProxy<'_>,
    filter: PlayerFilter,
) -> Result<Option<String>, MediaError> {
    let names = dbus_proxy
        .list_names()
        .await
        .map_err(|e| MediaError::Protocol {
            message: e.to_string(),
        })?;

    Ok(names
        .into_iter()
        .map(|n| n.to_string())
        .find(|n| filter.matches_mpris_bus_name(n)))
}

async fn read_player_snapshot(
    connection: &Connection,
    bus_name: &str,
) -> Result<NormalizedMediaState, MediaError> {
    let proxy = Proxy::new(connection, bus_name, MPRIS_OBJECT_PATH, MPRIS_PLAYER_INTERFACE)
        .await
        .map_err(|e| MediaError::Connection {
            message: e.to_string(),
        })?;

    let status_str: String = proxy
        .get_property("PlaybackStatus")
        .await
        .unwrap_or_default();
    let position_micros: i64 = proxy.get_property("Position").await.unwrap_or(0);
    let raw_meta: HashMap<String, OwnedVariant> = proxy
        .get_property("Metadata")
        .await
        .unwrap_or_default();

    let meta = decode_mpris_metadata(&raw_meta);
    Ok(NormalizedMediaState {
        track: mpris_metadata_to_track(&meta),
        status: parse_mpris_playback_status(&status_str),
        position_secs: mpris_micros_to_secs(position_micros),
    })
}

fn decode_mpris_metadata(map: &HashMap<String, OwnedVariant>) -> MprisMetadata {
    let track_id = map.get("mpris:trackid").and_then(|v| {
        ObjectPath::try_from(v.clone())
            .ok()
            .map(|p| p.to_string())
            .or_else(|| String::try_from(v.clone()).ok())
    });

    let title = map
        .get("xesam:title")
        .and_then(|v| String::try_from(v.clone()).ok());

    let artists = map
        .get("xesam:artist")
        .and_then(|v| Vec::<String>::try_from(v.clone()).ok())
        .unwrap_or_default();

    let album = map
        .get("xesam:album")
        .and_then(|v| String::try_from(v.clone()).ok());

    let length_micros = map.get("mpris:length").and_then(|v| {
        i64::try_from(v.clone())
            .ok()
            .or_else(|| u64::try_from(v.clone()).ok().map(|n| n.min(i64::MAX as u64) as i64))
    });

    let art_url = map
        .get("mpris:artUrl")
        .and_then(|v| String::try_from(v.clone()).ok());

    MprisMetadata {
        track_id,
        title,
        artists,
        album,
        length_micros,
        art_url,
    }
}
