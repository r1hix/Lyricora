use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::models::LyricsPayload;

/// Positive lyrics cache TTL: 30 days.
pub const POSITIVE_TTL_SECS: u64 = 30 * 24 * 60 * 60;

/// Negative (not found) lyrics cache TTL: 1 hour.
pub const NEGATIVE_TTL_SECS: u64 = 60 * 60;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CacheEntry {
    key: String,
    payload: LyricsPayload,
    cached_at_secs: u64,
    ttl_secs: u64,
}

impl CacheEntry {
    fn is_valid_at(&self, now_secs: u64) -> bool {
        now_secs.saturating_sub(self.cached_at_secs) < self.ttl_secs
    }
}

/// Thread-safe in-memory + persistent JSON disk cache for `LyricsPayload`.
///
/// The cache never reads a system clock; callers supply `now_unix_secs`.
pub struct LyricsCache {
    dir: Option<PathBuf>,
    memory: Mutex<HashMap<String, CacheEntry>>,
}

impl LyricsCache {
    pub fn new(cache_dir: Option<PathBuf>) -> Self {
        let dir = cache_dir.filter(|d| fs::create_dir_all(d).is_ok());
        Self {
            dir,
            memory: Mutex::new(HashMap::new()),
        }
    }

    pub fn in_memory_only() -> Self {
        Self {
            dir: None,
            memory: Mutex::new(HashMap::new()),
        }
    }

    pub fn get(&self, key: &str, now_unix_secs: u64) -> Option<LyricsPayload> {
        {
            let mut mem = self
                .memory
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(entry) = mem.get(key) {
                if entry.is_valid_at(now_unix_secs) {
                    return Some(entry.payload.clone());
                }
                mem.remove(key);
            }
        }

        let path = self.entry_path(key)?;
        let bytes = fs::read(&path).ok()?;
        let entry: CacheEntry = serde_json::from_slice(&bytes).ok()?;
        if entry.key != key || !entry.is_valid_at(now_unix_secs) {
            let _ = fs::remove_file(&path);
            return None;
        }

        let payload = entry.payload.clone();
        self.memory
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .insert(key.to_string(), entry);
        Some(payload)
    }

    pub fn insert(&self, key: &str, payload: LyricsPayload, now_unix_secs: u64) {
        let ttl_secs = if payload.is_positive() {
            POSITIVE_TTL_SECS
        } else {
            NEGATIVE_TTL_SECS
        };
        let entry = CacheEntry {
            key: key.to_string(),
            payload,
            cached_at_secs: now_unix_secs,
            ttl_secs,
        };

        self.memory
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .insert(key.to_string(), entry.clone());

        if let Some(path) = self.entry_path(key) {
            let _ = write_json_atomic(&path, &entry);
        }
    }

    fn entry_path(&self, key: &str) -> Option<PathBuf> {
        let dir = self.dir.as_ref()?;
        Some(dir.join(format!("{}.json", stable_hex_hash(key))))
    }
}

fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    let data = serde_json::to_vec(value)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, data)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Deterministic 128-bit FNV-1a hex digest for cache filenames (zero extra crypto dependencies).
fn stable_hex_hash(input: &str) -> String {
    const FNV_OFFSET_BASIS: u128 = 0x6c62272e07bb014262b821756295c58d;
    const FNV_PRIME: u128 = 0x0000000001000000000000000000013b;
    let mut hash = FNV_OFFSET_BASIS;
    for byte in input.as_bytes() {
        hash ^= *byte as u128;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    format!("{hash:032x}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::LyricLine;

    fn temp_cache_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "lyricora-cache-test-{}-{}",
            std::process::id(),
            label
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn caches_positive_entries_for_30_days_across_reopen() {
        let dir = temp_cache_dir("positive");
        let payload = LyricsPayload {
            lines: vec![LyricLine {
                id: "0".into(),
                start_time: 1.0,
                end_time: 4.0,
                raw_text: "Hello".into(),
                words: vec![],
            }],
            is_instrumental: false,
            is_synced: true,
            plain_lyrics: None,
        };

        let cache = LyricsCache::new(Some(dir.clone()));
        cache.insert("artist|title|album|180", payload.clone(), 1_000);

        // Reopen from disk with fresh in-memory map
        let reopened = LyricsCache::new(Some(dir.clone()));
        assert_eq!(
            reopened.get("artist|title|album|180", 1_000 + POSITIVE_TTL_SECS - 1),
            Some(payload)
        );
        assert_eq!(
            reopened.get("artist|title|album|180", 1_000 + POSITIVE_TTL_SECS),
            None
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn caches_negative_entries_for_1_hour() {
        let dir = temp_cache_dir("negative");
        let cache = LyricsCache::new(Some(dir.clone()));
        cache.insert("missing|song|album|200", LyricsPayload::empty(), 5_000);

        assert_eq!(
            cache.get("missing|song|album|200", 5_000 + NEGATIVE_TTL_SECS - 1),
            Some(LyricsPayload::empty())
        );
        assert_eq!(
            cache.get("missing|song|album|200", 5_000 + NEGATIVE_TTL_SECS),
            None
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
