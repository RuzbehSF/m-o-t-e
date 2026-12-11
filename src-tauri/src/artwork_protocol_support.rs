    use std::collections::{HashMap, VecDeque};
    use std::path::{Path, PathBuf};

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum ArtworkRoute {
        Track { id: i64, size: u32 },
        Current { key: String, size: u32 },
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum CachedArtworkLocation {
        File(PathBuf),
        Missing,
    }

    pub struct ArtworkLocationCache {
        capacity: usize,
        entries: HashMap<String, CachedArtworkLocation>,
        order: VecDeque<String>,
    }

    impl ArtworkLocationCache {
        pub fn new(capacity: usize) -> Self {
            Self {
                capacity: capacity.max(16),
                entries: HashMap::new(),
                order: VecDeque::new(),
            }
        }

        pub fn get(&mut self, key: &str) -> Option<CachedArtworkLocation> {
            let value = self.entries.get(key).cloned()?;
            if let Some(pos) = self.order.iter().position(|k| k == key) {
                self.order.remove(pos);
            }
            self.order.push_back(key.to_owned());
            Some(value)
        }

        pub fn insert(&mut self, key: String, value: CachedArtworkLocation) {
            if let Some(pos) = self.order.iter().position(|k| k == &key) {
                self.order.remove(pos);
            }
            self.entries.insert(key.clone(), value);
            self.order.push_back(key);
            while self.entries.len() > self.capacity {
                if let Some(oldest) = self.order.pop_front() {
                    self.entries.remove(&oldest);
                } else {
                    break;
                }
            }
        }

        pub fn remove(&mut self, key: &str) {
            self.entries.remove(key);
            if let Some(pos) = self.order.iter().position(|k| k == key) {
                self.order.remove(pos);
            }
        }

        pub fn evict_prefix(&mut self, prefix: &str) {
            self.entries.retain(|k, _| !k.starts_with(prefix));
            self.order.retain(|k| !k.starts_with(prefix));
        }

        pub fn clear(&mut self) {
            self.entries.clear();
            self.order.clear();
        }
    }

    pub fn parse_artwork_route(uri: &tauri::http::Uri) -> Option<ArtworkRoute> {
        let path = uri.path().trim_end_matches('/');
        let query = uri.query().unwrap_or_default();
        let mut id: Option<i64> = None;
        let mut key: Option<&str> = None;
        let mut size: u32 = 512;

        for pair in query.split('&').filter(|segment| !segment.is_empty()) {
            let (name, value) = match pair.split_once('=') {
                Some((n, v)) => (n, v),
                None => continue,
            };
            match name {
                "id" => {
                    id = value.parse::<i64>().ok().filter(|&v| v > 0);
                }
                "s" | "size" => {
                    if let Ok(parsed) = value.parse::<u32>() {
                        size = parsed.clamp(96, 512);
                    }
                }
                "k" | "key" => {
                    if !value.is_empty() && value.len() <= 4096 {
                        key = Some(value);
                    }
                }
                _ => {}
            }
        }

        match path {
            "/track" => Some(ArtworkRoute::Track { id: id?, size }),
            "/current" => Some(ArtworkRoute::Current {
                key: key?.to_owned(),
                size,
            }),
            _ => None,
        }
    }

    pub fn is_valid_artwork_cache_file(cache_dir: &Path, candidate: &Path) -> bool {
        let Ok(canon_dir) = std::fs::canonicalize(cache_dir) else {
            return false;
        };
        let Ok(canon_file) = std::fs::canonicalize(candidate) else {
            return false;
        };
        canon_file.starts_with(&canon_dir) && canon_file.is_file()
    }
