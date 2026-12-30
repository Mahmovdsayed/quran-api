use std::{
    collections::HashMap,
    time::{Duration, Instant},
};
use tokio::sync::RwLock;

struct CacheEntry {
    value: String,
    expires_at: Instant,
    inserted_at: Instant,
}

pub struct MemoryCache {
    entries: RwLock<HashMap<String, CacheEntry>>,
    max_entries: usize,
}

impl MemoryCache {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: RwLock::new(HashMap::new()),
            max_entries: max_entries.max(64),
        }
    }

    pub async fn get(&self, key: &str) -> Option<String> {
        let now = Instant::now();
        {
            let guard = self.entries.read().await;
            let entry = guard.get(key)?;
            if now < entry.expires_at {
                return Some(entry.value.clone());
            }
        }
        let mut guard = self.entries.write().await;
        if let Some(entry) = guard.get(key)
            && now >= entry.expires_at
        {
            guard.remove(key);
        }
        None
    }

    pub async fn set(&self, key: String, value: String, ttl: Duration) {
        if ttl.is_zero() {
            return;
        }
        let now = Instant::now();
        let expires_at = now + ttl;
        let mut guard = self.entries.write().await;
        if guard.len() >= self.max_entries && !guard.contains_key(&key) {
            guard.retain(|_, entry| now < entry.expires_at);
            if guard.len() >= self.max_entries
                && let Some(oldest_key) = guard
                    .iter()
                    .min_by_key(|(_, entry)| entry.inserted_at)
                    .map(|(k, _)| k.clone())
            {
                guard.remove(&oldest_key);
            }
        }
        guard.insert(
            key,
            CacheEntry {
                value,
                expires_at,
                inserted_at: now,
            },
        );
    }

    pub async fn remove(&self, key: &str) {
        let mut guard = self.entries.write().await;
        guard.remove(key);
    }

    pub async fn clear(&self) {
        let mut guard = self.entries.write().await;
        guard.clear();
    }

    pub async fn len(&self) -> usize {
        self.entries.read().await.len()
    }

    pub async fn is_empty(&self) -> bool {
        self.entries.read().await.is_empty()
    }
}
