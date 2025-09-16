use anyhow::{Context, Result};
use ratatui::{Frame, prelude::{Rect, Widget}, widgets::Paragraph, text::Text, layout::Alignment};
use super::Pane;
use crate::{
    ctx::Ctx,
    shared::key_event::KeyEvent,
    youtube::YouTubeDownloader,
    metadata::MetadataCleaner,
};

#[derive(Debug, Clone)]
pub enum DownloadState {
    Idle,
    Downloading { current_song: usize, total_songs: usize },
    BeautifyingMetadata,
    CreatingPlaylist,
    Done { songs_count: usize },
    Error { message: String },
}

#[derive(Debug)]
pub struct DownloadsPane {
    input_field: String,
    input_active: bool,
    download_state: DownloadState,
    progress: f32,
    status_message: String,
    metadata_cleaner: MetadataCleaner,
}

impl DownloadsPane {
    pub fn new(_ctx: &Ctx) -> Self {
        Self {
            input_field: String::new(),
            input_active: true,
            download_state: DownloadState::Idle,
            progress: 0.0,
            status_message: "Paste yt music playlist link".to_string(),
            metadata_cleaner: MetadataCleaner::new(),
        }
    }

    fn start_download(&mut self, ctx: &Ctx) -> Result<()> {
        if self.input_field.trim().is_empty() {
            self.status_message = "Please enter a playlist URL".to_string();
            return Ok(());
        }

        let url = self.input_field.trim().to_string();
        self.download_state = DownloadState::Downloading { current_song: 0, total_songs: 0 };
        self.progress = 0.0;
        self.status_message = "Starting download...".to_string();

        // Start async download process
        self.download_playlist(url, ctx)?;

        Ok(())
    }

    fn download_playlist(&mut self, url: String, ctx: &Ctx) -> Result<()> {
        // Extract playlist name from URL or use a default
        let playlist_name = self.extract_playlist_name(&url);

        // Initialize downloader
        let downloader = YouTubeDownloader::new(
            std::env::var("HOME").unwrap_or_else(|_| ".".to_string()) + "/Music"
        );

        // Download the playlist
        self.status_message = "Downloading...".to_string();
        ctx.render()?;

        let files = downloader.download_playlist(&url, &playlist_name)
            .context("Failed to download playlist")?;

        // Update state
        if let DownloadState::Downloading { .. } = self.download_state {
            self.download_state = DownloadState::BeautifyingMetadata;
            self.progress = 50.0;
            self.status_message = "Beautifying Metadata..".to_string();
            ctx.render()?;
        }

        // Update MPD database
        downloader.update_mpd_database()
            .context("Failed to update MPD database")?;

        // Update state
        self.download_state = DownloadState::CreatingPlaylist;
        self.progress = 75.0;
        self.status_message = "Creating Playlist...".to_string();
        ctx.render()?;

        // Create MPD playlist
        downloader.create_mpd_playlist(&playlist_name, &files)
            .context("Failed to create MPD playlist")?;

        // Update state
        self.download_state = DownloadState::Done { songs_count: files.len() };
        self.progress = 100.0;
        self.status_message = format!("Done. {} songs processed.", files.len());
        ctx.render()?;

        Ok(())
    }

    fn extract_playlist_name(&self, url: &str) -> String {
        // Simple extraction - in a real implementation, this would be more sophisticated
        if let Some(last_part) = url.split('/').last() {
            last_part.to_string()
        } else {
            "DownloadedPlaylist".to_string()
        }
    }
}

impl Pane for DownloadsPane {
    fn render(&mut self, frame: &mut Frame, area: Rect, _ctx: &Ctx) -> Result<()> {
        // Create input text
        let input_text = if self.input_active {
            format!("Paste yt music playlist link: {}", self.input_field)
        } else {
            format!("Paste yt music playlist link: {}", self.input_field)
        };

        // Create status text based on state
        let status_text = match &self.download_state {
            DownloadState::Idle => "Idle".to_string(),
            DownloadState::Downloading { current_song, total_songs } => {
                format!("Downloading... ({}/{})", current_song, total_songs)
            }
            DownloadState::BeautifyingMetadata => "Beautifying Metadata..".to_string(),
            DownloadState::CreatingPlaylist => "Creating Playlist...".to_string(),
            DownloadState::Done { songs_count } => format!("Done. {} songs processed.", songs_count),
            DownloadState::Error { message } => format!("Error: {}", message),
        };

        // Render input field
        let input_paragraph = Paragraph::new(Text::from(input_text))
            .alignment(Alignment::Left);
        input_paragraph.render(area, frame.buffer_mut());

        // Render progress bar
        let progress_area = Rect {
            x: area.x,
            y: area.y + 2,
            width: area.width,
            height: 1,
        };

        let progress_text = format!("Progress: {}%", self.progress as i32);
        let progress_paragraph = Paragraph::new(Text::from(progress_text))
            .alignment(Alignment::Left);
        progress_paragraph.render(progress_area, frame.buffer_mut());

        // Render status
        let status_area = Rect {
            x: area.x,
            y: area.y + 4,
            width: area.width,
            height: 1,
        };

        let status_paragraph = Paragraph::new(Text::from(status_text))
            .alignment(Alignment::Left);
        status_paragraph.render(status_area, frame.buffer_mut());

        Ok(())
    }

    fn before_show(&mut self, _ctx: &Ctx) -> Result<()> {
        self.input_active = true;
        Ok(())
    }

    fn handle_action(&mut self, event: &mut KeyEvent, ctx: &mut Ctx) -> Result<()> {
        use crossterm::event::KeyCode;
        match event.code() {
            KeyCode::Enter => {
                self.start_download(ctx)?;
            }
            KeyCode::Char(c) if self.input_active => {
                self.input_field.push(c);
                ctx.render()?;
            }
            KeyCode::Backspace if self.input_active => {
                self.input_field.pop();
                ctx.render()?;
            }
            _ => {}
        }
        Ok(())
    }
}