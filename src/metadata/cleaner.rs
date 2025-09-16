use regex::Regex;

#[derive(Debug, Clone)]
pub struct MetadataCleaner {
    unwanted_patterns: Vec<Regex>,
    artist_separators: Vec<String>,
    title_patterns: Vec<Regex>,
}

impl MetadataCleaner {
    pub fn new() -> Self {
        let unwanted_patterns = vec![
            Regex::new(r"(?i)\s*\(Official Video\)").unwrap(),
            Regex::new(r"(?i)\s*\(Official Audio\)").unwrap(),
            Regex::new(r"(?i)\s*\(Lyrics\)").unwrap(),
            Regex::new(r"(?i)\s*\(Clip Officiel\)").unwrap(),
            Regex::new(r"(?i)\s*\(Official Video\)").unwrap(),
            Regex::new(r"(?i)\s*\(Audio\)").unwrap(),
            Regex::new(r"(?i)\s*\(HD\)").unwrap(),
            Regex::new(r"(?i)\s*\(4K\)").unwrap(),
            Regex::new(r"(?i)\s*\[Official Video\]").unwrap(),
            Regex::new(r"(?i)\s*\[Official Audio\]").unwrap(),
            Regex::new(r"(?i)\s*Topic").unwrap(),
            Regex::new(r"(?i)\s*Provided to YouTube by.*").unwrap(),
        ];

        let title_patterns = vec![
            Regex::new(r"(?i)^.*?\s*-\s*(.+)$").unwrap(),
        ];

        Self {
            unwanted_patterns,
            artist_separators: vec![
                " · ".to_string(), " • ".to_string(), " ft. ".to_string(), " ft ".to_string(), " feat. ".to_string(), " feat ".to_string(),
                " featuring ".to_string(), " & ".to_string(), " x ".to_string(), " X ".to_string(), ", ".to_string(), " and ".to_string()
            ],
            title_patterns,
        }
    }

    pub fn clean_title(&self, title: &str) -> String {
        let mut cleaned = title.to_string();

        // Remove unwanted patterns
        for pattern in &self.unwanted_patterns {
            cleaned = pattern.replace_all(&cleaned, "").to_string();
        }

        // Apply title-specific patterns
        for pattern in &self.title_patterns {
            if let Some(caps) = pattern.captures(&cleaned) {
                if let Some(matched) = caps.get(1) {
                    cleaned = matched.as_str().to_string();
                }
            }
        }

        // Clean up extra whitespace
        cleaned = cleaned.trim().to_string();

        // Remove YouTube Music artifacts
        cleaned = cleaned.replace("🎵", "").replace("🎶", "");

        cleaned
    }

    pub fn clean_artists(&self, artists: &str) -> Vec<String> {
        let mut artist_list = Vec::new();
        let current = artists.to_string();

        // Try different separators
        for separator in &self.artist_separators {
            if current.contains(separator) {
                let parts: Vec<String> = current
                    .split(separator)
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();

                for part in parts {
                    artist_list.extend(self.clean_single_artist(&part));
                }
                return artist_list;
            }
        }

        // No separator found, treat as single artist
        self.clean_single_artist(&current)
    }

    fn clean_single_artist(&self, artist: &str) -> Vec<String> {
        let mut cleaned = artist.to_string();

        // Remove unwanted patterns
        for pattern in &self.unwanted_patterns {
            cleaned = pattern.replace_all(&cleaned, "").to_string();
        }

        // Clean up VEVO channel names
        cleaned = cleaned.replace("VEVO", "").replace("Topic", "");

        // Remove channel prefixes
        cleaned = Regex::new(r"(?i)^(channel\s*[:\-]?\s*)")
            .unwrap()
            .replace_all(&cleaned, "")
            .to_string();

        cleaned = cleaned.trim().to_string();

        if !cleaned.is_empty() {
            vec![cleaned]
        } else {
            vec!["Unknown Artist".to_string()]
        }
    }

    pub fn clean_metadata(&self, title: &str, artist: &str, album: &str) -> (String, Vec<String>, String) {
        let clean_title = self.clean_title(title);
        let clean_artists = self.clean_artists(artist);
        let clean_album = if album.is_empty() || album == "Unknown Album" {
            // Try to derive album from title or use single
            "Single".to_string()
        } else {
            self.clean_title(album)
        };

        (clean_title, clean_artists, clean_album)
    }
}