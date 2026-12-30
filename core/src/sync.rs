use crate::models::{LyricLine, LyricWord, LyricsPayload, PlaybackSnapshot, SurroundingLines};

/// Interpolates the current playback position from a host-calibrated snapshot and monotonic `now_ns`.
///
/// The core never reads a system clock; callers supply `now_ns`.
#[uniffi::export]
pub fn interpolated_position(snapshot: &PlaybackSnapshot, now_ns: u64) -> f64 {
    if !snapshot.status.is_playing() {
        return snapshot.anchor_position_secs.max(0.0);
    }

    let elapsed_secs = now_ns.saturating_sub(snapshot.anchor_time_ns) as f64 / 1_000_000_000.0;
    let estimated = (snapshot.anchor_position_secs + elapsed_secs).max(0.0);
    if snapshot.track_duration_secs > 0.0 {
        estimated.min(snapshot.track_duration_secs)
    } else {
        estimated
    }
}

/// Returns karaoke fill progress in `[0.0, 1.0]` for `word` at playback time `time_secs`.
#[uniffi::export]
pub fn word_progress(word: &LyricWord, time_secs: f64) -> f64 {
    if time_secs < word.start_time {
        return 0.0;
    }
    if time_secs >= word.end_time {
        return 1.0;
    }
    let duration = (word.end_time - word.start_time).max(0.05);
    ((time_secs - word.start_time) / duration).clamp(0.0, 1.0)
}

#[uniffi::export]
pub fn line_is_active(line: &LyricLine, time_secs: f64) -> bool {
    time_secs >= line.start_time && time_secs < line.end_time
}

#[uniffi::export]
pub fn line_is_past(line: &LyricLine, time_secs: f64) -> bool {
    time_secs >= line.end_time
}

#[uniffi::export]
pub fn line_is_future(line: &LyricLine, time_secs: f64) -> bool {
    time_secs < line.start_time
}

/// Binary-searches for the active lyric line index at `time_secs`.
pub fn active_line_index_usize(payload: &LyricsPayload, time_secs: f64) -> Option<usize> {
    if payload.lines.is_empty() {
        return None;
    }

    let mut low: usize = 0;
    let mut high: usize = payload.lines.len() - 1;
    let mut candidate: Option<usize> = None;

    while low <= high {
        let mid = low + (high - low) / 2;
        if payload.lines[mid].start_time <= time_secs {
            candidate = Some(mid);
            low = mid + 1;
        } else if mid == 0 {
            break;
        } else {
            high = mid - 1;
        }
    }

    candidate
}

/// Returns the active lyric line index at playback timestamp `time_secs`.
#[uniffi::export]
pub fn active_line_index(payload: &LyricsPayload, time_secs: f64) -> Option<u32> {
    active_line_index_usize(payload, time_secs).map(|idx| idx as u32)
}

/// Returns the active lyric line index for a `PlaybackSnapshot` and host monotonic timestamp `now_ns`.
#[uniffi::export]
pub fn active_line(
    payload: &LyricsPayload,
    snapshot: &PlaybackSnapshot,
    now_ns: u64,
) -> Option<u32> {
    let time_secs = interpolated_position(snapshot, now_ns);
    active_line_index(payload, time_secs)
}

/// Returns the active word index within `line` at `time_secs`.
/// Matches the Touch Bar heuristic: currently singing word, else last completed word, else first word.
#[uniffi::export]
pub fn active_word_index(line: &LyricLine, time_secs: f64) -> Option<u32> {
    if line.words.is_empty() {
        return None;
    }

    if let Some((idx, _)) = line.words.iter().enumerate().find(|(_, word)| {
        let p = word_progress(word, time_secs);
        p > 0.0 && p < 1.0
    }) {
        return Some(idx as u32);
    }

    if let Some((idx, _)) = line
        .words
        .iter()
        .enumerate()
        .rev()
        .find(|(_, word)| word_progress(word, time_secs) >= 1.0)
    {
        return Some(idx as u32);
    }

    Some(0)
}

/// Retrieves up to `before` non-empty lines preceding `active_index` and up to `after` following it.
#[uniffi::export]
pub fn surrounding_lines(
    payload: &LyricsPayload,
    active_index: Option<u32>,
    before: u32,
    after: u32,
) -> SurroundingLines {
    let Some(active_idx) = active_index.map(|i| i as usize) else {
        return SurroundingLines {
            past: Vec::new(),
            next: Vec::new(),
        };
    };

    if active_idx >= payload.lines.len() {
        return SurroundingLines {
            past: Vec::new(),
            next: Vec::new(),
        };
    }

    let before_count = before as usize;
    let after_count = after as usize;

    let mut past = Vec::new();
    let mut p = active_idx;
    while p > 0 && past.len() < before_count {
        p -= 1;
        let line = &payload.lines[p];
        if !line.raw_text.trim().is_empty() {
            past.push(line.clone());
        }
    }
    past.reverse();

    let mut next = Vec::new();
    let mut n = active_idx + 1;
    while n < payload.lines.len() && next.len() < after_count {
        let line = &payload.lines[n];
        if !line.raw_text.trim().is_empty() {
            next.push(line.clone());
        }
        n += 1;
    }

    SurroundingLines { past, next }
}

/// Determines whether `text` is predominantly Right-to-Left (Urdu, Arabic, Hebrew, Persian, etc.).
#[uniffi::export]
pub fn is_right_to_left(text: String) -> bool {
    is_right_to_left_str(&text)
}

pub fn is_right_to_left_str(text: &str) -> bool {
    let mut rtl_count: usize = 0;
    let mut ltr_count: usize = 0;
    let mut first_strong_is_rtl: Option<bool> = None;

    for ch in text.chars() {
        if ch.is_whitespace() || ch.is_ascii_punctuation() || ch.is_numeric() {
            continue;
        }
        let v = ch as u32;
        if is_common_symbol_or_punct(v) {
            continue;
        }

        if is_rtl_codepoint(v) {
            rtl_count += 1;
            if first_strong_is_rtl.is_none() {
                first_strong_is_rtl = Some(true);
            }
        } else if ch.is_alphabetic() {
            ltr_count += 1;
            if first_strong_is_rtl.is_none() {
                first_strong_is_rtl = Some(false);
            }
        }
    }

    match first_strong_is_rtl {
        Some(true) => true,
        Some(false) => rtl_count > ltr_count,
        None => false,
    }
}

/// Determines whether a `LyricsPayload` is predominantly Right-to-Left.
#[uniffi::export]
pub fn payload_is_rtl(payload: &LyricsPayload) -> bool {
    let non_blank: Vec<&LyricLine> = payload
        .lines
        .iter()
        .filter(|line| !line.raw_text.trim().is_empty())
        .collect();

    if non_blank.is_empty() {
        return payload
            .plain_lyrics
            .as_deref()
            .map(is_right_to_left_str)
            .unwrap_or(false);
    }

    let rtl_lines = non_blank
        .iter()
        .filter(|line| is_right_to_left_str(&line.raw_text))
        .count();
    rtl_lines > (non_blank.len() / 2)
}

fn is_common_symbol_or_punct(v: u32) -> bool {
    matches!(
        v,
        0x2000..=0x206F // General punctuation
            | 0x2600..=0x26FF // Miscellaneous symbols (incl. ♪)
            | 0x2700..=0x27BF // Dingbats
            | 0x1F300..=0x1FAFF // Emoji & symbols
    )
}

fn is_rtl_codepoint(v: u32) -> bool {
    matches!(
        v,
        0x0590..=0x05FF // Hebrew
            | 0x0600..=0x06FF // Arabic (Urdu, Persian, Arabic, Pashto, Sindhi)
            | 0x0700..=0x074F // Syriac
            | 0x0750..=0x077F // Arabic Supplement
            | 0x0780..=0x07BF // Thaana
            | 0x07C0..=0x07FF // N'Ko
            | 0x0800..=0x085F // Samaritan, Mandaic
            | 0x0870..=0x08FF // Arabic Extended-A, B, C
            | 0xFB1D..=0xFB4F // Hebrew Presentation Forms
            | 0xFB50..=0xFDFF // Arabic Presentation Forms-A
            | 0xFE70..=0xFEFF // Arabic Presentation Forms-B
            | 0x10800..=0x10FFF // Historical RTL scripts
            | 0x1E800..=0x1E95F // Mende Kikakui, Adlam
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{PlaybackStatus, Track};

    #[test]
    fn interpolated_position_respects_status_and_duration() {
        let playing = PlaybackSnapshot {
            status: PlaybackStatus::Playing,
            track: Some(Track::placeholder()),
            anchor_position_secs: 10.0,
            anchor_time_ns: 1_000_000_000,
            track_duration_secs: 15.0,
        };
        assert!((interpolated_position(&playing, 3_500_000_000) - 12.5).abs() < 1e-6);
        assert!((interpolated_position(&playing, 20_000_000_000) - 15.0).abs() < 1e-6);
        assert!((interpolated_position(&playing, 500_000_000) - 10.0).abs() < 1e-6);

        let paused = PlaybackSnapshot {
            status: PlaybackStatus::Paused,
            ..playing.clone()
        };
        assert!((interpolated_position(&paused, 9_000_000_000) - 10.0).abs() < 1e-6);

        let no_duration = PlaybackSnapshot {
            track_duration_secs: 0.0,
            ..playing
        };
        assert!((interpolated_position(&no_duration, 21_000_000_000) - 30.0).abs() < 1e-6);

        let negative_anchor = PlaybackSnapshot {
            status: PlaybackStatus::Stopped,
            anchor_position_secs: -2.0,
            ..no_duration
        };
        assert_eq!(interpolated_position(&negative_anchor, 0), 0.0);
    }

    #[test]
    fn word_progress_and_line_states() {
        let word = LyricWord {
            id: "w1".into(),
            text: "Hello".into(),
            start_time: 10.0,
            end_time: 12.0,
        };
        assert_eq!(word_progress(&word, 9.0), 0.0);
        assert!((word_progress(&word, 11.0) - 0.5).abs() < 1e-6);
        assert_eq!(word_progress(&word, 13.0), 1.0);

        // Very short word clamps denominator to 0.05
        let tiny = LyricWord {
            id: "w2".into(),
            text: "A".into(),
            start_time: 1.0,
            end_time: 1.01,
        };
        assert!((word_progress(&tiny, 1.005) - 0.1).abs() < 1e-6);

        let line = LyricLine {
            id: "l1".into(),
            start_time: 10.0,
            end_time: 15.0,
            raw_text: "Hello".into(),
            words: vec![word],
        };
        assert!(line_is_future(&line, 9.9));
        assert!(line_is_active(&line, 10.0));
        assert!(line_is_active(&line, 14.9));
        assert!(line_is_past(&line, 15.0));
        assert!(!line_is_active(&line, 15.0));
    }

    #[test]
    fn active_line_binary_search_and_snapshot_query() {
        assert_eq!(active_line_index(&LyricsPayload::empty(), 5.0), None);

        let payload = LyricsPayload {
            lines: vec![
                LyricLine {
                    id: "0".into(),
                    start_time: 5.0,
                    end_time: 10.0,
                    raw_text: "First".into(),
                    words: vec![],
                },
                LyricLine {
                    id: "1".into(),
                    start_time: 10.0,
                    end_time: 15.0,
                    raw_text: "Second".into(),
                    words: vec![],
                },
                LyricLine {
                    id: "2".into(),
                    start_time: 20.0,
                    end_time: 25.0,
                    raw_text: "Third".into(),
                    words: vec![],
                },
            ],
            is_instrumental: false,
            is_synced: true,
            plain_lyrics: None,
        };

        assert_eq!(active_line_index(&payload, 1.0), None);
        assert_eq!(active_line_index(&payload, 5.0), Some(0));
        assert_eq!(active_line_index(&payload, 12.0), Some(1));
        assert_eq!(active_line_index(&payload, 17.5), Some(1));
        assert_eq!(active_line_index(&payload, 22.0), Some(2));
        assert_eq!(active_line_index(&payload, 99.0), Some(2));

        let snap = PlaybackSnapshot {
            status: PlaybackStatus::Playing,
            track: None,
            anchor_position_secs: 9.0,
            anchor_time_ns: 1_000_000_000,
            track_duration_secs: 60.0,
        };
        assert_eq!(active_line(&payload, &snap, 3_000_000_000), Some(1));
    }

    #[test]
    fn active_word_index_selection() {
        let empty = LyricLine {
            id: "e".into(),
            start_time: 0.0,
            end_time: 1.0,
            raw_text: "".into(),
            words: vec![],
        };
        assert_eq!(active_word_index(&empty, 0.5), None);

        let line = LyricLine {
            id: "l".into(),
            start_time: 0.0,
            end_time: 3.0,
            raw_text: "One Two Three".into(),
            words: vec![
                LyricWord {
                    id: "0".into(),
                    text: "One".into(),
                    start_time: 1.0,
                    end_time: 2.0,
                },
                LyricWord {
                    id: "1".into(),
                    text: "Two".into(),
                    start_time: 2.0,
                    end_time: 3.0,
                },
                LyricWord {
                    id: "2".into(),
                    text: "Three".into(),
                    start_time: 3.0,
                    end_time: 4.0,
                },
            ],
        };
        assert_eq!(active_word_index(&line, 0.0), Some(0));
        assert_eq!(active_word_index(&line, 2.5), Some(1));
        assert_eq!(active_word_index(&line, 5.0), Some(2));
    }

    #[test]
    fn surrounding_lines_skips_blanks_and_handles_bounds() {
        let make = |id: &str, t: f64, text: &str| LyricLine {
            id: id.into(),
            start_time: t,
            end_time: t + 5.0,
            raw_text: text.into(),
            words: vec![],
        };
        let payload = LyricsPayload {
            lines: vec![
                make("0", 10.0, "Line 1"),
                make("1", 15.0, "Line 2"),
                make("2", 20.0, "   "),
                make("3", 25.0, "Line 3"),
                make("4", 30.0, ""),
                make("5", 35.0, "Line 4"),
                make("6", 40.0, "Line 5"),
                make("7", 45.0, "Line 6"),
            ],
            is_instrumental: false,
            is_synced: true,
            plain_lyrics: None,
        };

        let sur = surrounding_lines(&payload, Some(3), 2, 3);
        let past: Vec<&str> = sur.past.iter().map(|l| l.raw_text.as_str()).collect();
        let next: Vec<&str> = sur.next.iter().map(|l| l.raw_text.as_str()).collect();
        assert_eq!(past, vec!["Line 1", "Line 2"]);
        assert_eq!(next, vec!["Line 4", "Line 5", "Line 6"]);

        assert!(surrounding_lines(&payload, None, 2, 3).past.is_empty());
        assert!(surrounding_lines(&payload, Some(99), 2, 3).next.is_empty());
    }

    #[test]
    fn rtl_detection_for_strings_and_payloads() {
        assert!(is_right_to_left("نَا وَل میں نی، رواں نیں اکھیاں".into()));
        assert!(is_right_to_left("حبيبي يا نور العين".into()));
        assert!(is_right_to_left("שלום עליכם".into()));
        assert!(is_right_to_left("زندگی زیباست".into()));
        assert!(is_right_to_left("01. [00:15.30] نَا وَل میں".into()));
        assert!(is_right_to_left("Hello مرحبا بالعالم".into()));
        assert!(!is_right_to_left("Never gonna give you up".into()));
        assert!(!is_right_to_left("♪ Instrumental ♪".into()));
        assert!(!is_right_to_left("".into()));

        let urdu_payload = LyricsPayload {
            lines: vec![LyricLine {
                id: "0".into(),
                start_time: 0.0,
                end_time: 5.0,
                raw_text: "نَا وَل میں نی".into(),
                words: vec![],
            }],
            is_instrumental: false,
            is_synced: true,
            plain_lyrics: None,
        };
        assert!(payload_is_rtl(&urdu_payload));

        let plain_urdu = LyricsPayload {
            lines: vec![],
            is_instrumental: false,
            is_synced: false,
            plain_lyrics: Some("زندگی زیباست".into()),
        };
        assert!(payload_is_rtl(&plain_urdu));

        let latin_payload = LyricsPayload {
            lines: vec![LyricLine {
                id: "0".into(),
                start_time: 0.0,
                end_time: 5.0,
                raw_text: "Hello world".into(),
                words: vec![],
            }],
            is_instrumental: false,
            is_synced: true,
            plain_lyrics: None,
        };
        assert!(!payload_is_rtl(&latin_payload));
        assert!(!payload_is_rtl(&LyricsPayload::empty()));
    }
}
