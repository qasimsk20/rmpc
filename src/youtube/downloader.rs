use anyhow::{Context, Result};
use std::process::Command;
use crate::metadata::MetadataCleaner;

pub struct YouTubeDownloader {
    music_directory: String,
    metadata_cleaner: MetadataCleaner,
}

impl YouTubeDownloader {
    pub fn new(music_directory: String) -> Self {
        Self {
            music_directory,
            metadata_cleaner: MetadataCleaner::new(),
        }
    }

    pub fn download_playlist(&self, url: &str, playlist_name: &str) -> Result<Vec<String>> {
        let output_path = format!("{}/{}", self.music_directory, playlist_name);

        // Create directory if it doesn't exist
        std::fs::create_dir_all(&output_path)?;

        let output = Command::new("yt-dlp")
            .args(&[
                "-x",
                "--audio-format", "flac",
                "--embed-metadata",
                "--embed-thumbnail",
                "--add-metadata",
                "--audio-quality", "0",
                "--yes-playlist",
                "--output", &format!("{}/%(title)s.%(ext)s", output_path),
                url,
            ])
            .output()
            .context("Failed to execute yt-dlp")?;

        if !output.status.success() {
            return Err(anyhow::anyhow!("yt-dlp failed: {}", 
                String::from_utf8_lossy(&output.stderr)));
        }

        // Get list of downloaded files
        let mut files = Vec::new();
        for entry in std::fs::read_dir(&output_path)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                    files.push(format!("{}/{}", playlist_name, file_name));
                }
            }
        }

        Ok(files)
    }

    pub fn update_mpd_database(&self) -> Result<()> {
        Command::new("mpc")
            .arg("update")
            .output()
            .context("Failed to update MPD database")?;

        Ok(())
    }

    pub fn create_mpd_playlist(&self, playlist_name: &str, files: &[String]) -> Result<()> {
        // Remove existing playlist if it exists
        Command::new("mpc")
            .args(&["rm", playlist_name])
            .output()
            .ok(); // Ignore errors if playlist doesn't exist

        // Clear current queue
        Command::new("mpc")
            .arg("clear")
            .output()
            .context("Failed to clear MPD queue")?;

        // Add files to queue
        for file in files {
            Command::new("mpc")
                .args(&["add", file])
                .output()
                .context("Failed to add file to MPD queue")?;
        }

        // Save as playlist
        Command::new("mpc")
            .args(&["save", playlist_name])
            .output()
            .context("Failed to save MPD playlist")?;

        Ok(())
    }
}