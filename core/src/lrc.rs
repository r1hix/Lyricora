use std::sync::OnceLock;

use regex::Regex;

use crate::models::{LyricLine, LyricWord, LyricsPayload};

fn line_time_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\[(\d{2}):(\d{2})\.(\d{2,3})\]").expect("valid line regex"))
}

fn word_tag_strip_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"<\d{2}:\d{2}\.\d{2,3}>").expect("valid strip regex"))
}

fn word_time_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"<(\d{2}):(\d{2})\.(\d{2,3})>([^<]+)").expect("valid word regex")
    })
}

fn parse_timestamp(mins: &str, secs: &str, frac: &str) -> f64 {
    let m: f64 = mins.parse().unwrap_or(0.0);
    let s: f64 = secs.parse().unwrap_or(0.0);
    let div = if frac.len() == 3 { 1000.0 } else { 100.0 };
    let ms: f64 = frac.parse().unwrap_or(0.0) / div;
    m * 60.0 + s + ms
}

fn is_metadata_line(trimmed: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "[ar:", "[ti:", "[al:", "[by:", "[length:", "[offset:", "[re:", "[ve:",
    ];
    let lower = trimmed.to_ascii_lowercase();
    PREFIXES.iter().any(|p| lower.starts_with(p))
}

fn clean_display_lyric(text: &str) -> String {
    word_tag_strip_regex()
        .replace_all(text, "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Parses standard LRC and enhanced word-level LRC into chronologically sorted `LyricLine`s.
#[uniffi::export]
pub fn parse_lrc_content(lrc: String, track_duration: f64) -> Vec<LyricLine> {
    parse_lrc_str(&lrc, track_duration)
}

pub fn parse_lrc_str(lrc: &str, track_duration: f64) -> Vec<LyricLine> {
    let line_re = line_time_regex();
    let mut raw_lines: Vec<(f64, String)> = Vec::new();

    for line in lrc.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || is_metadata_line(trimmed) {
            continue;
        }

        let mut timestamps = Vec::new();
        let mut last_end = 0;

        for caps in line_re.captures_iter(trimmed) {
            let m = caps.get(0).expect("capture 0");
            // Only consume leading timestamp tags so mid-line brackets remain in lyric text
            if m.start() != last_end && !trimmed[last_end..m.start()].trim().is_empty() {
                break;
            }
            timestamps.push(parse_timestamp(&caps[1], &caps[2], &caps[3]));
            last_end = m.end();
        }

        if timestamps.is_empty() {
            continue;
        }

        let text = trimmed[last_end..].trim();
        if text.is_empty() {
            continue;
        }

        for ts in timestamps {
            raw_lines.push((ts, text.to_string()));
        }
    }

    raw_lines.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut result = Vec::with_capacity(raw_lines.len());
    for (i, (start_time, raw_text)) in raw_lines.iter().enumerate() {
        let next_time = if i + 1 < raw_lines.len() {
            raw_lines[i + 1].0
        } else {
            (start_time + 4.0).max(track_duration)
        };

        let available_gap = (next_time - start_time).max(0.5);
        let clean_text = clean_display_lyric(raw_text);
        let clean_words: Vec<&str> = clean_text.split_whitespace().collect();
        let total_chars: usize = clean_words.iter().map(|w| w.chars().count().max(1)).sum();

        // Natural vocal singing duration heuristic matching Swift's LyricsService
        let estimated_vocal_duration =
            clean_words.len() as f64 * 0.26 + total_chars as f64 * 0.065 + 0.35;
        let vocal_duration = estimated_vocal_duration
            .max(0.8)
            .min((available_gap - 0.2).max(0.2));
        let vocal_end_time = start_time + vocal_duration;
        let line_active_end_time = vocal_end_time.max(next_time);

        let words = tokenize_words(i, raw_text, *start_time, vocal_end_time);
        let start_ms = (*start_time * 1000.0).round() as i64;

        result.push(LyricLine {
            id: format!("l-{i}-{start_ms}"),
            start_time: *start_time,
            end_time: line_active_end_time,
            raw_text: clean_text,
            words,
        });
    }

    result
}

fn tokenize_words(line_idx: usize, line_text: &str, line_start: f64, line_end: f64) -> Vec<LyricWord> {
    let captures: Vec<_> = word_time_regex().captures_iter(line_text).collect();

    if !captures.is_empty() {
        let mut words = Vec::with_capacity(captures.len());
        for (idx, caps) in captures.iter().enumerate() {
            let word_start = parse_timestamp(&caps[1], &caps[2], &caps[3]);
            let text = caps[4].trim();
            if text.is_empty() {
                continue;
            }

            let word_end = if idx + 1 < captures.len() {
                let next = &captures[idx + 1];
                parse_timestamp(&next[1], &next[2], &next[3])
            } else {
                line_end.max(word_start + 0.05)
            };

            let start_ms = (word_start * 1000.0).round() as i64;
            words.push(LyricWord {
                id: format!("w-{line_idx}-{idx}-{start_ms}"),
                text: text.to_string(),
                start_time: word_start,
                end_time: word_end,
            });
        }
        if !words.is_empty() {
            return words;
        }
    }

    let clean = clean_display_lyric(line_text);
    let clean_words: Vec<&str> = clean.split_whitespace().collect();
    if clean_words.is_empty() {
        return Vec::new();
    }

    let total_chars: usize = clean_words.iter().map(|w| w.chars().count().max(1)).sum();
    let line_duration = (line_end - line_start).max(0.5);
    let adjusted_total = total_chars.max(1) as f64 + if clean_words.len() > 1 { 2.5 } else { 0.0 };

    let mut current_offset = line_start;
    let mut words = Vec::with_capacity(clean_words.len());

    for (idx, word) in clean_words.iter().enumerate() {
        let is_last = idx + 1 == clean_words.len();
        let weight = word.chars().count().max(1) as f64 + if is_last { 2.5 } else { 0.0 };
        let word_duration = line_duration * (weight / adjusted_total);
        let word_end = current_offset + word_duration;
        let start_ms = (current_offset * 1000.0).round() as i64;
        words.push(LyricWord {
            id: format!("w-{line_idx}-{idx}-{start_ms}"),
            text: (*word).to_string(),
            start_time: current_offset,
            end_time: word_end,
        });
        current_offset = word_end;
    }

    words
}

/// Wraps plain (unsynced) lyrics into a `LyricsPayload` with `is_synced = false`.
pub fn parse_plain_lyrics(plain: &str) -> LyricsPayload {
    let lines = plain
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .enumerate()
        .map(|(idx, text)| LyricLine {
            id: format!("p-{idx}"),
            start_time: 0.0,
            end_time: 0.0,
            raw_text: text.to_string(),
            words: Vec::new(),
        })
        .collect();

    LyricsPayload {
        lines,
        is_instrumental: false,
        is_synced: false,
        plain_lyrics: Some(plain.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standard_lrc_and_skips_metadata_and_blanks() {
        let lrc = r#"
[ar: Simon & Garfunkel]
[ti: The Sound of Silence]
[al: Sounds of Silence]
[by: Someone]
[length: 03:05]
[offset: +100]

[00:16.80] I've come to talk with you again
[00:12.50] Hello darkness, my old friend
[00:19.00]
[00:21.125] Because a vision softly creeping
not a timestamped line
"#;

        let lines = parse_lrc_content(lrc.into(), 180.0);
        assert_eq!(lines.len(), 3);
        // Sorted chronologically
        assert!((lines[0].start_time - 12.5).abs() < 1e-6);
        assert_eq!(lines[0].raw_text, "Hello darkness, my old friend");
        assert_eq!(lines[0].words.len(), 5);
        assert!((lines[1].start_time - 16.8).abs() < 1e-6);
        // Millisecond (3-digit) fractional seconds
        assert!((lines[2].start_time - 21.125).abs() < 1e-6);
        assert!(lines[2].end_time >= 180.0);
    }

    #[test]
    fn parses_enhanced_word_level_lrc() {
        let lrc =
            "[00:05.00] <00:05.00> Never <00:05.50> gonna <00:06.00> give <00:06.50> you <00:07.00> up";
        let lines = parse_lrc_str(lrc, 180.0);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].raw_text, "Never gonna give you up");
        assert_eq!(lines[0].words.len(), 5);
        assert_eq!(lines[0].words[0].text, "Never");
        assert!((lines[0].words[0].start_time - 5.0).abs() < 1e-6);
        assert!((lines[0].words[0].end_time - 5.5).abs() < 1e-6);
        assert_eq!(lines[0].words[4].text, "up");
        assert!(lines[0].words[4].end_time > lines[0].words[4].start_time);
    }

    #[test]
    fn parses_multi_timestamp_chorus_lines() {
        let lrc = "[00:10.00][00:30.00] Repeat me\n[00:20.00] Middle line";
        let lines = parse_lrc_str(lrc, 60.0);
        assert_eq!(lines.len(), 3);
        assert!((lines[0].start_time - 10.0).abs() < 1e-6);
        assert_eq!(lines[0].raw_text, "Repeat me");
        assert!((lines[1].start_time - 20.0).abs() < 1e-6);
        assert!((lines[2].start_time - 30.0).abs() < 1e-6);
        assert_eq!(lines[2].raw_text, "Repeat me");
    }

    #[test]
    fn preserves_mid_line_bracketed_text() {
        let lrc = "[00:10.00] Hello [00:12.00] world";
        let lines = parse_lrc_str(lrc, 30.0);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].raw_text, "Hello [00:12.00] world");
    }

    #[test]
    fn handles_unicode_rtl_word_weights() {
        let lrc = "[00:10.00] نَا وَل میں\n[00:15.00] اگلی سطر";
        let lines = parse_lrc_str(lrc, 30.0);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].words.len(), 3);
        assert_eq!(lines[0].words[0].text, "نَا");
        assert!(lines[0].words[2].end_time > lines[0].words[0].start_time);
    }

    #[test]
    fn handles_empty_word_tag_fallback_to_standard_interpolation() {
        let lrc = "[00:10.00] <00:10.00>   ";
        let lines = parse_lrc_str(lrc, 20.0);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].words.is_empty());
    }

    #[test]
    fn parses_plain_lyrics_as_unsynced() {
        let payload = parse_plain_lyrics("First line\n\n  Second line  \n");
        assert!(!payload.is_synced);
        assert!(!payload.is_instrumental);
        assert_eq!(payload.lines.len(), 2);
        assert_eq!(payload.lines[0].raw_text, "First line");
        assert_eq!(payload.lines[1].raw_text, "Second line");
        assert_eq!(payload.lines[0].start_time, 0.0);
    }
}
