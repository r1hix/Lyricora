use std::sync::{mpsc, Arc, Mutex};

use lyricora_core::models::PlaybackStatus;
use lyricora_core::platform::PlaybackObserver;
use windows::core::Ref;
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    CurrentSessionChangedEventArgs,
    GlobalSystemMediaTransportControlsSession as SmtcSession,
    GlobalSystemMediaTransportControlsSessionManager as SmtcManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as WinPlaybackStatus,
    MediaPropertiesChangedEventArgs, PlaybackInfoChangedEventArgs, SessionsChangedEventArgs,
    TimelinePropertiesChangedEventArgs,
};

use crate::adapter::{MediaEventEmitter, MonotonicClock, NormalizedMediaState, SystemMonotonicClock};
use crate::error::MediaError;
use crate::filter::PlayerFilter;
use crate::windows_mapping::{
    parse_smtc_playback_status, select_matching_smtc_session, smtc_properties_to_track,
    smtc_timeline_position_secs, SmtcMediaProperties, SmtcPlaybackStatus, SmtcTimelineProperties,
};

struct AttachedSession {
    session: SmtcSession,
    app_id: String,
    media_token: i64,
    playback_token: i64,
    timeline_token: i64,
}

impl AttachedSession {
    fn detach(self) {
        let _ = self.session.RemoveMediaPropertiesChanged(self.media_token);
        let _ = self.session.RemovePlaybackInfoChanged(self.playback_token);
        let _ = self.session.RemoveTimelinePropertiesChanged(self.timeline_token);
    }
}

/// Windows SMTC (Global System Media Transport Controls) observer filtered to Spotify by default.
pub struct SmtcSpotifyObserver {
    filter: PlayerFilter,
    clock: Arc<dyn MonotonicClock>,
}

impl Default for SmtcSpotifyObserver {
    fn default() -> Self {
        Self::new(PlayerFilter::SpotifyOnly, Arc::new(SystemMonotonicClock::new()))
    }
}

impl SmtcSpotifyObserver {
    pub fn new(filter: PlayerFilter, clock: Arc<dyn MonotonicClock>) -> Self {
        Self { filter, clock }
    }

    /// Runs the SMTC session observer until `shutdown` receives a message or disconnects.
    pub fn run<O: PlaybackObserver + 'static>(
        &self,
        observer: O,
        shutdown: mpsc::Receiver<()>,
    ) -> Result<(), MediaError> {
        let manager = SmtcManager::RequestAsync()
            .and_then(|op| op.join())
            .map_err(|e| MediaError::Connection {
                message: e.to_string(),
            })?;

        let emitter = Arc::new(Mutex::new(MediaEventEmitter::new(observer)));
        let attached: Arc<Mutex<Option<AttachedSession>>> = Arc::new(Mutex::new(None));
        let filter = self.filter;
        let clock = self.clock.clone();

        // Attach immediately if Spotify is already running.
        sync_active_session(&manager, filter, &attached, &emitter, &clock);

        let manager_for_current = manager.clone();
        let attached_for_current = attached.clone();
        let emitter_for_current = emitter.clone();
        let clock_for_current = clock.clone();
        let current_token = manager
            .CurrentSessionChanged(
                &TypedEventHandler::<SmtcManager, CurrentSessionChangedEventArgs>::new(
                    move |_sender, _args| {
                        sync_active_session(
                            &manager_for_current,
                            filter,
                            &attached_for_current,
                            &emitter_for_current,
                            &clock_for_current,
                        );
                        Ok(())
                    },
                ),
            )
            .map_err(|e| MediaError::Protocol {
                message: e.to_string(),
            })?;

        let manager_for_sessions = manager.clone();
        let attached_for_sessions = attached.clone();
        let emitter_for_sessions = emitter.clone();
        let clock_for_sessions = clock.clone();
        let sessions_token = manager
            .SessionsChanged(
                &TypedEventHandler::<SmtcManager, SessionsChangedEventArgs>::new(
                    move |_sender, _args| {
                        sync_active_session(
                            &manager_for_sessions,
                            filter,
                            &attached_for_sessions,
                            &emitter_for_sessions,
                            &clock_for_sessions,
                        );
                        Ok(())
                    },
                ),
            )
            .map_err(|e| MediaError::Protocol {
                message: e.to_string(),
            })?;

        // Block until the host signals shutdown.
        let _ = shutdown.recv();

        let _ = manager.RemoveCurrentSessionChanged(current_token);
        let _ = manager.RemoveSessionsChanged(sessions_token);
        if let Some(prev) = attached.lock().unwrap_or_else(|p| p.into_inner()).take() {
            prev.detach();
        }
        Ok(())
    }
}

fn find_spotify_session(manager: &SmtcManager, filter: PlayerFilter) -> Option<(SmtcSession, String)> {
    let sessions = manager.GetSessions().ok()?;
    let mut collected = Vec::new();
    let mut app_ids = Vec::new();
    for session in sessions {
        if let Ok(app_id) = session.SourceAppUserModelId() {
            app_ids.push(app_id.to_string_lossy());
            collected.push(session);
        }
    }

    let idx = select_matching_smtc_session(filter, app_ids.iter().map(String::as_str))?;
    Some((collected.swap_remove(idx), app_ids.swap_remove(idx)))
}

fn sync_active_session<O: PlaybackObserver + 'static>(
    manager: &SmtcManager,
    filter: PlayerFilter,
    attached: &Arc<Mutex<Option<AttachedSession>>>,
    emitter: &Arc<Mutex<MediaEventEmitter<O>>>,
    clock: &Arc<dyn MonotonicClock>,
) {
    let candidate = find_spotify_session(manager, filter);
    let mut slot = attached.lock().unwrap_or_else(|p| p.into_inner());

    match (slot.as_ref().map(|s| s.app_id.as_str()), candidate) {
        (Some(current_id), Some((_, next_id))) if current_id == next_id => {
            if let Some(active) = slot.as_ref() {
                emit_session_snapshot(&active.session, emitter, clock);
            }
        }
        (_, Some((session, app_id))) => {
            if let Some(prev) = slot.take() {
                prev.detach();
            }
            if let Ok(new_attached) = attach_session_handlers(session, app_id, emitter, clock) {
                emit_session_snapshot(&new_attached.session, emitter, clock);
                *slot = Some(new_attached);
            }
        }
        (Some(_), None) => {
            if let Some(prev) = slot.take() {
                prev.detach();
            }
            let mut em = emitter.lock().unwrap_or_else(|p| p.into_inner());
            em.clear(clock.now_ns());
        }
        (None, None) => {}
    }
}

fn attach_session_handlers<O: PlaybackObserver + 'static>(
    session: SmtcSession,
    app_id: String,
    emitter: &Arc<Mutex<MediaEventEmitter<O>>>,
    clock: &Arc<dyn MonotonicClock>,
) -> windows::core::Result<AttachedSession> {
    let em_media = emitter.clone();
    let clk_media = clock.clone();
    let media_token = session.MediaPropertiesChanged(
        &TypedEventHandler::<SmtcSession, MediaPropertiesChangedEventArgs>::new(
            move |sender: Ref<'_, SmtcSession>, _args| {
                if let Some(s) = sender.as_ref() {
                    emit_session_snapshot(s, &em_media, &clk_media);
                }
                Ok(())
            },
        ),
    )?;

    let em_play = emitter.clone();
    let clk_play = clock.clone();
    let playback_token = session.PlaybackInfoChanged(
        &TypedEventHandler::<SmtcSession, PlaybackInfoChangedEventArgs>::new(
            move |sender: Ref<'_, SmtcSession>, _args| {
                if let Some(s) = sender.as_ref() {
                    emit_session_snapshot(s, &em_play, &clk_play);
                }
                Ok(())
            },
        ),
    )?;

    let em_time = emitter.clone();
    let clk_time = clock.clone();
    let timeline_token = session.TimelinePropertiesChanged(
        &TypedEventHandler::<SmtcSession, TimelinePropertiesChangedEventArgs>::new(
            move |sender: Ref<'_, SmtcSession>, _args| {
                if let Some(s) = sender.as_ref() {
                    emit_session_snapshot(s, &em_time, &clk_time);
                }
                Ok(())
            },
        ),
    )?;

    Ok(AttachedSession {
        session,
        app_id,
        media_token,
        playback_token,
        timeline_token,
    })
}

fn emit_session_snapshot<O: PlaybackObserver>(
    session: &SmtcSession,
    emitter: &Arc<Mutex<MediaEventEmitter<O>>>,
    clock: &Arc<dyn MonotonicClock>,
) {
    let timeline = session.GetTimelineProperties().ok().and_then(|t| {
        Some(SmtcTimelineProperties {
            start_time_100ns: t.StartTime().ok()?.duration,
            end_time_100ns: t.EndTime().ok()?.duration,
            position_100ns: t.Position().ok()?.duration,
        })
    });

    let status = session
        .GetPlaybackInfo()
        .and_then(|info| info.PlaybackStatus())
        .map(map_win_playback_status)
        .unwrap_or(PlaybackStatus::Unknown);

    let track = session
        .TryGetMediaPropertiesAsync()
        .and_then(|op| op.join())
        .ok()
        .and_then(|p| {
            let props = SmtcMediaProperties {
                title: p.Title().unwrap_or_default().to_string_lossy(),
                artist: p.Artist().unwrap_or_default().to_string_lossy(),
                album_title: p.AlbumTitle().unwrap_or_default().to_string_lossy(),
            };
            smtc_properties_to_track(&props, timeline.as_ref())
        });

    let position_secs = timeline
        .as_ref()
        .map(smtc_timeline_position_secs)
        .unwrap_or(0.0);

    let mut em = emitter.lock().unwrap_or_else(|p| p.into_inner());
    em.apply_snapshot(
        NormalizedMediaState {
            track,
            status,
            position_secs,
        },
        clock.now_ns(),
    );
}

fn map_win_playback_status(status: WinPlaybackStatus) -> PlaybackStatus {
    let normalized = match status {
        WinPlaybackStatus::Closed => SmtcPlaybackStatus::Closed,
        WinPlaybackStatus::Opened => SmtcPlaybackStatus::Opened,
        WinPlaybackStatus::Changing => SmtcPlaybackStatus::Changing,
        WinPlaybackStatus::Stopped => SmtcPlaybackStatus::Stopped,
        WinPlaybackStatus::Playing => SmtcPlaybackStatus::Playing,
        WinPlaybackStatus::Paused => SmtcPlaybackStatus::Paused,
        _ => SmtcPlaybackStatus::Unknown,
    };
    parse_smtc_playback_status(normalized)
}
