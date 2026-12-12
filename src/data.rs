//! The music-file model: one row per audio file, its tag fields, its
//! audio properties, and reading/writing through lofty.

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::asf;
use lofty::config::WriteOptions;
use lofty::file::{AudioFile, FileType, TaggedFile, TaggedFileExt};
use lofty::picture::{MimeType, Picture, PictureType};
use lofty::prelude::Accessor;
use lofty::probe::Probe;
use lofty::tag::items::Timestamp;
use lofty::config::ParseOptions;
use lofty::id3::v2::{Frame, FrameId, TextInformationFrame};
use lofty::mpeg::MpegFile;
use lofty::tag::{ItemKey, ItemValue, Tag, TagItem};
use lofty::TextEncoding;
use std::borrow::Cow;

/// The extensions the original handles (Readme.txt): mp3, mpc/mp+,
/// wma/asf/wmv, ogg/oga/opus, flac, aac/m4a/mp4, ape, wv, ofr, wav, aiff.
pub const AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "mp2", "mpc", "mp+", "wma", "asf", "wmv", "ogg", "oga", "opus",
    "spx", "flac", "aac", "m4a", "m4b", "m4p", "mp4", "ape", "wv", "ofr",
    "ofs", "wav", "aif", "aiff", "aifc",
];

pub fn is_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| AUDIO_EXTENSIONS.iter().any(|a| a.eq_ignore_ascii_case(e)))
        .unwrap_or(false)
}

/// Tag field identifiers, mirroring the original's field set.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Field {
    Title,
    Artist,
    Album,
    AlbumArtist,
    Year,
    Genre,
    Comment,
    Composer,
    OrigArtist,
    Copyright,
    Url,
    EncodedBy,
    Track,
    TrackTotal,
    Disc,
    DiscTotal,
    Bpm,
    Mood,
    Rating,
    Lyrics,
    Conductor,
    Lyricist,
    Label,
    RemixedBy,
    Isrc,
    Catalog,
    InitialKey,
    // The original's Additional tab: original lyricist, radio name and
    // the five webpage fields.
    OrigLyricist,
    RadioName,
    FilePage,
    ArtistPage,
    SourcePage,
    RadioPage,
    BuyPage,
    // The original's "More Additional" (iTunes/podcast) and Sorting tabs.
    Grouping,
    Subtitle,
    ReleaseTime,
    PodcastCategory,
    PodcastDescription,
    PodcastId,
    PodcastUrl,
    ShowTitle,
    EpisodeId,
    SeasonNumber,
    EpisodeNumber,
    SortTitle,
    SortArtist,
    SortAlbumArtist,
    SortAlbum,
    SortComposer,
    SortShow,
    // MusicBrainz identifiers and release details (the MusicBrainz tab).
    MbAlbumType,
    MbAlbumArtistId,
    MbAlbumId,
    MbAlbumStatus,
    MbArtistId,
    MbRecordingId,
    MbReleaseGroupId,
    MbReleaseTrackId,
    MbReleaseType,
    MbTrackId,
    MbAlbumReleaseCountry,
    MbWorkId,
    // ReplayGain gain and peak values (the ReplayGain tab).
    RgTrackGain,
    RgTrackPeak,
    RgAlbumGain,
    RgAlbumPeak,
    Compilation,
}

impl Field {
    pub fn label(self) -> &'static str {
        match self {
            Field::Title => "Title",
            Field::Artist => "Artist",
            Field::Album => "Album",
            Field::AlbumArtist => "Album Artist",
            Field::Year => "Year",
            Field::Genre => "Genre",
            Field::Comment => "Comment",
            Field::Composer => "Composer",
            Field::OrigArtist => "Orig. Artist",
            Field::Copyright => "Copyright",
            Field::Url => "URL",
            Field::EncodedBy => "Encoded by",
            Field::Track => "Track #",
            Field::TrackTotal => "Track total",
            Field::Disc => "Disc #",
            Field::DiscTotal => "Disc total",
            Field::Bpm => "BPM",
            Field::Mood => "Mood",
            Field::Rating => "Rating",
            Field::Lyrics => "Lyrics",
            Field::Conductor => "Conductor",
            Field::Lyricist => "Lyricist",
            Field::Label => "Label",
            Field::RemixedBy => "Remixed by",
            Field::Isrc => "ISRC #",
            Field::Catalog => "Catalog #",
            Field::InitialKey => "Initial Key",
            Field::OrigLyricist => "Orig. Lyricist",
            Field::RadioName => "Radio station name",
            Field::FilePage => "File information webpage",
            Field::ArtistPage => "Artist webpage",
            Field::SourcePage => "Audio source webpage",
            Field::RadioPage => "Radio station webpage",
            Field::BuyPage => "Buy CD webpage",
            Field::Grouping => "Grouping",
            Field::Subtitle => "Subtitle",
            Field::ReleaseTime => "Release Time",
            Field::PodcastCategory => "Podcast Category",
            Field::PodcastDescription => "Podcast Description",
            Field::PodcastId => "Podcast ID",
            Field::PodcastUrl => "Podcast URL",
            Field::ShowTitle => "Show Title",
            Field::EpisodeId => "Episode ID",
            Field::SeasonNumber => "Season Number",
            Field::EpisodeNumber => "Episode Number",
            Field::SortTitle => "Sort Title",
            Field::SortArtist => "Sort Artist",
            Field::SortAlbumArtist => "Sort Album Artist",
            Field::SortAlbum => "Sort Album",
            Field::SortComposer => "Sort Composer",
            Field::SortShow => "Sort Show",
            Field::MbAlbumType => "musicbrainz album type",
            Field::MbAlbumArtistId => "musicbrainz album artist id",
            Field::MbAlbumId => "musicbrainz album id",
            Field::MbAlbumStatus => "musicbrainz album status",
            Field::MbArtistId => "musicbrainz artist id",
            Field::MbRecordingId => "musicbrainz recording id",
            Field::MbReleaseGroupId => "musicbrainz release group id",
            Field::MbReleaseTrackId => "musicbrainz release track id",
            Field::MbReleaseType => "musicbrainz release type",
            Field::MbTrackId => "musicbrainz track id",
            Field::MbAlbumReleaseCountry => "musicbrainz album release country",
            Field::MbWorkId => "musicbrainz work id",
            Field::RgTrackGain => "Track gain",
            Field::RgTrackPeak => "Track peak",
            Field::RgAlbumGain => "Album gain",
            Field::RgAlbumPeak => "Album peak",
            Field::Compilation => "Part of a compilation",
        }
    }

}

/// Every editable tag field, in the original's grouping order.
pub const ALL_FIELDS: &[Field] = &[
    Field::Title,
    Field::Artist,
    Field::Album,
    Field::AlbumArtist,
    Field::Year,
    Field::Genre,
    Field::Comment,
    Field::Track,
    Field::TrackTotal,
    Field::Disc,
    Field::DiscTotal,
    Field::Bpm,
    Field::Mood,
    Field::Rating,
    Field::Compilation,
    Field::Composer,
    Field::OrigArtist,
    Field::Copyright,
    Field::Url,
    Field::EncodedBy,
    Field::Lyrics,
    Field::Conductor,
    Field::Lyricist,
    Field::Label,
    Field::RemixedBy,
    Field::Isrc,
    Field::Catalog,
    Field::InitialKey,
    Field::OrigLyricist,
    Field::RadioName,
    Field::FilePage,
    Field::ArtistPage,
    Field::SourcePage,
    Field::RadioPage,
    Field::BuyPage,
    Field::Grouping,
    Field::Subtitle,
    Field::ReleaseTime,
    Field::PodcastCategory,
    Field::PodcastDescription,
    Field::PodcastId,
    Field::PodcastUrl,
    Field::ShowTitle,
    Field::EpisodeId,
    Field::SeasonNumber,
    Field::EpisodeNumber,
    Field::SortTitle,
    Field::SortArtist,
    Field::SortAlbumArtist,
    Field::SortAlbum,
    Field::SortComposer,
    Field::SortShow,
    Field::MbAlbumType,
    Field::MbAlbumArtistId,
    Field::MbAlbumId,
    Field::MbAlbumStatus,
    Field::MbArtistId,
    Field::MbRecordingId,
    Field::MbReleaseGroupId,
    Field::MbReleaseTrackId,
    Field::MbReleaseType,
    Field::MbTrackId,
    Field::MbAlbumReleaseCountry,
    Field::MbWorkId,
    Field::RgTrackGain,
    Field::RgTrackPeak,
    Field::RgAlbumGain,
    Field::RgAlbumPeak,
];

/// The fields offered by the Export window.
pub const EXPORT_FIELDS: &[Field] = &[
    Field::Artist,
    Field::Title,
    Field::Album,
    Field::AlbumArtist,
    Field::Year,
    Field::Track,
    Field::TrackTotal,
    Field::Disc,
    Field::Genre,
    Field::Bpm,
    Field::Mood,
    Field::Rating,
    Field::Comment,
    Field::Composer,
    Field::Conductor,
    Field::OrigArtist,
    Field::Copyright,
    Field::Url,
    Field::EncodedBy,
    Field::Label,
    Field::RemixedBy,
    Field::Isrc,
    Field::Catalog,
    Field::InitialKey,
];

#[derive(Clone, Debug, Default)]
pub struct TagFields {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: String,
    pub year: String,
    pub genre: String,
    pub comment: String,
    pub track: String,
    pub track_total: String,
    pub disc: String,
    pub disc_total: String,
    pub bpm: String,
    pub mood: String,
    pub rating: String,
    pub lyrics: String,
    pub composer: String,
    pub orig_artist: String,
    pub copyright: String,
    pub url: String,
    pub encoded_by: String,
    pub conductor: String,
    pub lyricist: String,
    pub label: String,
    pub remixed_by: String,
    pub isrc: String,
    pub catalog: String,
    pub initial_key: String,
    pub orig_lyricist: String,
    pub radio_name: String,
    pub file_page: String,
    pub artist_page: String,
    pub source_page: String,
    pub radio_page: String,
    pub buy_page: String,
    pub grouping: String,
    pub subtitle: String,
    pub release_time: String,
    pub podcast_category: String,
    pub podcast_description: String,
    pub podcast_id: String,
    pub podcast_url: String,
    pub show_title: String,
    pub episode_id: String,
    pub season_number: String,
    pub episode_number: String,
    pub sort_title: String,
    pub sort_artist: String,
    pub sort_album_artist: String,
    pub sort_album: String,
    pub sort_composer: String,
    pub sort_show: String,
    pub mb_album_type: String,
    pub mb_album_artist_id: String,
    pub mb_album_id: String,
    pub mb_album_status: String,
    pub mb_artist_id: String,
    pub mb_recording_id: String,
    pub mb_release_group_id: String,
    pub mb_release_track_id: String,
    pub mb_release_type: String,
    pub mb_track_id: String,
    pub mb_album_release_country: String,
    pub mb_work_id: String,
    pub rg_track_gain: String,
    pub rg_track_peak: String,
    pub rg_album_gain: String,
    pub rg_album_peak: String,
    pub compilation: Option<bool>,
}

impl TagFields {
    pub fn get(&self, f: Field) -> &str {
        match f {
            Field::Title => &self.title,
            Field::Artist => &self.artist,
            Field::Album => &self.album,
            Field::AlbumArtist => &self.album_artist,
            Field::Year => &self.year,
            Field::Genre => &self.genre,
            Field::Comment => &self.comment,
            Field::Track => &self.track,
            Field::TrackTotal => &self.track_total,
            Field::Disc => &self.disc,
            Field::DiscTotal => &self.disc_total,
            Field::Bpm => &self.bpm,
            Field::Mood => &self.mood,
            Field::Rating => &self.rating,
            Field::Lyrics => &self.lyrics,
            Field::Composer => &self.composer,
            Field::OrigArtist => &self.orig_artist,
            Field::Copyright => &self.copyright,
            Field::Url => &self.url,
            Field::EncodedBy => &self.encoded_by,
            Field::Conductor => &self.conductor,
            Field::Lyricist => &self.lyricist,
            Field::Label => &self.label,
            Field::RemixedBy => &self.remixed_by,
            Field::Isrc => &self.isrc,
            Field::Catalog => &self.catalog,
            Field::InitialKey => &self.initial_key,
            Field::OrigLyricist => &self.orig_lyricist,
            Field::RadioName => &self.radio_name,
            Field::FilePage => &self.file_page,
            Field::ArtistPage => &self.artist_page,
            Field::SourcePage => &self.source_page,
            Field::RadioPage => &self.radio_page,
            Field::BuyPage => &self.buy_page,
            Field::Grouping => &self.grouping,
            Field::Subtitle => &self.subtitle,
            Field::ReleaseTime => &self.release_time,
            Field::PodcastCategory => &self.podcast_category,
            Field::PodcastDescription => &self.podcast_description,
            Field::PodcastId => &self.podcast_id,
            Field::PodcastUrl => &self.podcast_url,
            Field::ShowTitle => &self.show_title,
            Field::EpisodeId => &self.episode_id,
            Field::SeasonNumber => &self.season_number,
            Field::EpisodeNumber => &self.episode_number,
            Field::SortTitle => &self.sort_title,
            Field::SortArtist => &self.sort_artist,
            Field::SortAlbumArtist => &self.sort_album_artist,
            Field::SortAlbum => &self.sort_album,
            Field::SortComposer => &self.sort_composer,
            Field::SortShow => &self.sort_show,
            Field::MbAlbumType => &self.mb_album_type,
            Field::MbAlbumArtistId => &self.mb_album_artist_id,
            Field::MbAlbumId => &self.mb_album_id,
            Field::MbAlbumStatus => &self.mb_album_status,
            Field::MbArtistId => &self.mb_artist_id,
            Field::MbRecordingId => &self.mb_recording_id,
            Field::MbReleaseGroupId => &self.mb_release_group_id,
            Field::MbReleaseTrackId => &self.mb_release_track_id,
            Field::MbReleaseType => &self.mb_release_type,
            Field::MbTrackId => &self.mb_track_id,
            Field::MbAlbumReleaseCountry => &self.mb_album_release_country,
            Field::MbWorkId => &self.mb_work_id,
            Field::RgTrackGain => &self.rg_track_gain,
            Field::RgTrackPeak => &self.rg_track_peak,
            Field::RgAlbumGain => &self.rg_album_gain,
            Field::RgAlbumPeak => &self.rg_album_peak,
            Field::Compilation => "",
        }
    }

    pub fn set(&mut self, f: Field, value: &str) {
        let dst: &mut String = match f {
            Field::Title => &mut self.title,
            Field::Artist => &mut self.artist,
            Field::Album => &mut self.album,
            Field::AlbumArtist => &mut self.album_artist,
            Field::Year => &mut self.year,
            Field::Genre => &mut self.genre,
            Field::Comment => &mut self.comment,
            Field::Track => &mut self.track,
            Field::TrackTotal => &mut self.track_total,
            Field::Disc => &mut self.disc,
            Field::DiscTotal => &mut self.disc_total,
            Field::Bpm => &mut self.bpm,
            Field::Mood => &mut self.mood,
            Field::Rating => &mut self.rating,
            Field::Lyrics => &mut self.lyrics,
            Field::Composer => &mut self.composer,
            Field::OrigArtist => &mut self.orig_artist,
            Field::Copyright => &mut self.copyright,
            Field::Url => &mut self.url,
            Field::EncodedBy => &mut self.encoded_by,
            Field::Conductor => &mut self.conductor,
            Field::Lyricist => &mut self.lyricist,
            Field::Label => &mut self.label,
            Field::RemixedBy => &mut self.remixed_by,
            Field::Isrc => &mut self.isrc,
            Field::Catalog => &mut self.catalog,
            Field::InitialKey => &mut self.initial_key,
            Field::OrigLyricist => &mut self.orig_lyricist,
            Field::RadioName => &mut self.radio_name,
            Field::FilePage => &mut self.file_page,
            Field::ArtistPage => &mut self.artist_page,
            Field::SourcePage => &mut self.source_page,
            Field::RadioPage => &mut self.radio_page,
            Field::BuyPage => &mut self.buy_page,
            Field::Grouping => &mut self.grouping,
            Field::Subtitle => &mut self.subtitle,
            Field::ReleaseTime => &mut self.release_time,
            Field::PodcastCategory => &mut self.podcast_category,
            Field::PodcastDescription => &mut self.podcast_description,
            Field::PodcastId => &mut self.podcast_id,
            Field::PodcastUrl => &mut self.podcast_url,
            Field::ShowTitle => &mut self.show_title,
            Field::EpisodeId => &mut self.episode_id,
            Field::SeasonNumber => &mut self.season_number,
            Field::EpisodeNumber => &mut self.episode_number,
            Field::SortTitle => &mut self.sort_title,
            Field::SortArtist => &mut self.sort_artist,
            Field::SortAlbumArtist => &mut self.sort_album_artist,
            Field::SortAlbum => &mut self.sort_album,
            Field::SortComposer => &mut self.sort_composer,
            Field::SortShow => &mut self.sort_show,
            Field::MbAlbumType => &mut self.mb_album_type,
            Field::MbAlbumArtistId => &mut self.mb_album_artist_id,
            Field::MbAlbumId => &mut self.mb_album_id,
            Field::MbAlbumStatus => &mut self.mb_album_status,
            Field::MbArtistId => &mut self.mb_artist_id,
            Field::MbRecordingId => &mut self.mb_recording_id,
            Field::MbReleaseGroupId => &mut self.mb_release_group_id,
            Field::MbReleaseTrackId => &mut self.mb_release_track_id,
            Field::MbReleaseType => &mut self.mb_release_type,
            Field::MbTrackId => &mut self.mb_track_id,
            Field::MbAlbumReleaseCountry => &mut self.mb_album_release_country,
            Field::MbWorkId => &mut self.mb_work_id,
            Field::RgTrackGain => &mut self.rg_track_gain,
            Field::RgTrackPeak => &mut self.rg_track_peak,
            Field::RgAlbumGain => &mut self.rg_album_gain,
            Field::RgAlbumPeak => &mut self.rg_album_peak,
            Field::Compilation => return,
        };
        *dst = value.to_string();
    }
}

/// One row of the file list.
#[derive(Clone, Debug)]
pub struct MusicFile {
    pub path: PathBuf,
    /// Display name without path (with extension).
    pub name: String,
    /// True when this row represents a folder in the main list.
    pub is_dir: bool,
    /// Human name of the tag type, e.g. "ID3v2", "Vorbis", "" when none.
    pub tag_kind: String,
    pub fields: TagFields,
    pub duration_secs: f64,
    pub bitrate_kbps: u32,
    pub sample_rate: u32,
    pub channels: u8,
    pub bit_depth: Option<u8>,
    pub size_bytes: u64,
    /// Seconds since the epoch, for the Date Modified column (a file
    /// property of the original; the classic column subset we show does
    /// not include it).
    #[allow(dead_code)]
    pub modified_secs: u64,
    /// True when the bitrate is variable: the original prefixes %0 with
    /// "VBR" for such files (flag at item+0x34, sub_ca0821).
    pub is_vbr: bool,
    /// Folder rows only: how many direct subfolders the folder contains
    /// (albums under an artist). Files report 0.
    pub subfolder_count: u32,
    /// True when the file has an embedded cover, even when `cover` is
    /// None. Bulk scans leave the bytes out (thousands of files would
    /// otherwise pin hundreds of megabytes of art in memory) and the
    /// cover is loaded on demand with `read_cover`.
    pub has_cover: bool,
    /// First embedded cover: (short format name, bytes).
    pub cover: Option<(String, std::sync::Arc<Vec<u8>>)>,
}

impl MusicFile {
    pub fn file_stem(&self) -> String {
        Path::new(&self.name)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.name.clone())
    }

    pub fn extension(&self) -> String {
        if self.is_dir { return String::new(); }
        Path::new(&self.name)
            .extension()
            .map(|e| e.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    pub fn play_time(&self) -> String {
        let secs = self.duration_secs.round() as u64;
        if secs == 0 { return String::new(); }
        if secs >= 3600 {
            format!("{}:{:02}:{:02}", secs / 3600, (secs % 3600) / 60, secs % 60)
        } else {
            format!("{}:{:02}", secs / 60, secs % 60)
        }
    }

    pub fn size_text(&self) -> String {
        if self.size_bytes == 0 { return String::new(); }
        let kb = self.size_bytes / 1024;
        if kb >= 1024 * 1024 {
            format!("{:.1} GB", self.size_bytes as f64 / (1024.0 * 1024.0 * 1024.0))
        } else if kb >= 1024 {
            format!("{:.1} MB", self.size_bytes as f64 / (1024.0 * 1024.0))
        } else {
            format!("{kb} KB")
        }
    }

    /// "500 x 500, JPEG" style summary, like the original's picture label.
    pub fn picture_info(&self) -> Option<String> {
        self.cover.as_ref().map(|(mime, bytes)| {
            if let Ok((w, h)) = image_dims(bytes) {
                format!("{w} x {h}, {mime}")
            } else {
                mime.clone()
            }
        })
    }
}

/// Build a folder row from its direct child rows (folder rows and file
/// rows). A field shows a value only when every child agrees on it - a
/// child folder row with a blank field (its own tracks disagreed) makes
/// the parent's field blank too. Counts and sums come from the direct
/// audio files.
fn join_limited(set: &std::collections::BTreeSet<String>) -> String {
    set.iter().take(2).cloned().collect::<Vec<_>>().join(", ")
        + if set.len() > 2 { "…" } else { "" }
}

pub fn aggregate_folder_row(folder: &Path, children: &[MusicFile]) -> Option<MusicFile> {
    let name = folder.file_name()?.to_string_lossy().into_owned();
    let mut common: std::collections::HashMap<&'static str, String> = Default::default();
    let mut uniform: std::collections::HashMap<&'static str, bool> = Default::default();
    for key in ["artist", "album_artist", "album", "year", "genre"] {
        uniform.insert(key, true);
    }
    let note = |common: &mut std::collections::HashMap<&'static str, String>,
                uniform: &mut std::collections::HashMap<&'static str, bool>,
                key: &'static str,
                value: &str,
                is_folder_with_tracks: bool| {
        if value.is_empty() {
            // A child folder row with tracks and a blank field means that
            // folder's tracks disagreed: the parent cannot be uniform.
            if is_folder_with_tracks {
                uniform.insert(key, false);
            }
            return;
        }
        match common.get(key) {
            Some(existing) if existing == value => {}
            Some(_) => {
                uniform.insert(key, false);
            }
            None => {
                common.insert(key, value.to_string());
            }
        }
    };
    let mut count = 0usize;
    let mut subfolders = 0u32;
    let mut duration = 0.0f64;
    let mut size = 0u64;
    let mut bitrate_sum = 0u64;
    let mut kinds = std::collections::BTreeSet::new();
    for c in children {
        let is_folder_with_tracks = c.is_dir && !c.fields.track.is_empty();
        if c.is_dir {
            subfolders += 1;
        } else {
            count += 1;
            duration += c.duration_secs;
            size += c.size_bytes;
            bitrate_sum += u64::from(c.bitrate_kbps);
        }
        note(&mut common, &mut uniform, "artist", &c.fields.artist, is_folder_with_tracks);
        note(&mut common, &mut uniform, "album_artist", &c.fields.album_artist, is_folder_with_tracks);
        note(&mut common, &mut uniform, "album", &c.fields.album, is_folder_with_tracks);
        note(&mut common, &mut uniform, "year", &c.fields.year, is_folder_with_tracks);
        note(&mut common, &mut uniform, "genre", &c.fields.genre, is_folder_with_tracks);
        if !c.tag_kind.is_empty() { kinds.insert(c.tag_kind.clone()); }
    }
    let mut fields = TagFields::default();
    if count > 0 || subfolders > 0 {
        for (key, value) in &common {
            if *uniform.get(key).unwrap_or(&false) {
                match key.to_string().as_str() {
                    "artist" => fields.artist = value.clone(),
                    "album_artist" => fields.album_artist = value.clone(),
                    "album" => fields.album = value.clone(),
                    "year" => fields.year = value.clone(),
                    "genre" => fields.genre = value.clone(),
                    _ => {}
                }
            }
        }
        fields.track = if count > 0 { count.to_string() } else { String::new() };
    }
    Some(MusicFile {
        path: folder.to_path_buf(),
        name,
        is_dir: true,
        tag_kind: if kinds.is_empty() { "Folder".into() } else { join_limited(&kinds) },
        has_cover: false,
        fields,
        duration_secs: duration,
        bitrate_kbps: if count == 0 { 0 } else { (bitrate_sum / count as u64) as u32 },
        sample_rate: 0,
        channels: 0,
        bit_depth: None,
        size_bytes: size,
        modified_secs: 0,
        is_vbr: false,
        subfolder_count: subfolders,
        cover: None,
    })
}

pub fn read_folder_row(path: &Path) -> Option<MusicFile> {
    use std::collections::BTreeSet;

    let name = path.file_name()?.to_string_lossy().into_owned();
    let meta = std::fs::metadata(path).ok();
    let mut modified_secs = meta
        .as_ref()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);

    // A folder row shows the same shared columns as a song row, filled
    // with an aggregate of the audio files directly inside it: track
    // count, artists, years, genres, total time, average bitrate and
    // total size. Reading a bounded number keeps opening a big library
    // responsive; deeper folders are aggregated when they are expanded.
    let mut count = 0usize;
    let mut subfolder_count = 0u32;
    let mut duration = 0.0f64;
    let mut size = 0u64;
    let mut bitrate_sum = 0u64;
    // Folder rows show a field's value only when every audio file in the
    // folder agrees on it (the original's behaviour: an artist row whose
    // albums all carry the same genre shows that genre at the top level;
    // differing values leave the field blank).
    let mut common: std::collections::HashMap<&str, String> = std::collections::HashMap::new();
    let mut uniform: std::collections::HashMap<&str, bool> = std::collections::HashMap::new();
    for key in ["artist", "album_artist", "album", "year", "genre"] {
        uniform.insert(key, true);
    }
    let mut kinds = BTreeSet::new();
    let note_field = |common: &mut std::collections::HashMap<&'static str, String>,
                      uniform: &mut std::collections::HashMap<&'static str, bool>,
                      key: &'static str,
                      value: &str| {
        if value.is_empty() {
            return;
        }
        match common.get(key) {
            Some(existing) if existing == value => {}
            Some(_) => {
                uniform.insert(key, false);
            }
            None => {
                common.insert(key, value.to_string());
            }
        }
    };
    if let Ok(rd) = std::fs::read_dir(path) {
        for entry in rd.flatten().take(400) {
            let p = entry.path();
            if p.is_dir() {
                subfolder_count += 1;
                continue;
            }
            if !p.is_file() || !is_audio_file(&p) {
                continue;
            }
            if let Ok(m) = std::fs::metadata(&p) {
                size += m.len();
                if let Ok(mtime) = m.modified() {
                    if let Ok(t) = mtime.duration_since(UNIX_EPOCH) {
                        modified_secs = modified_secs.max(t.as_secs());
                    }
                }
            }
            let Some(f) = read_file(&p) else { continue };
            count += 1;
            duration += f.duration_secs;
            bitrate_sum += u64::from(f.bitrate_kbps);
            note_field(&mut common, &mut uniform, "artist", &f.fields.artist);
            note_field(&mut common, &mut uniform, "album_artist", &f.fields.album_artist);
            note_field(&mut common, &mut uniform, "album", &f.fields.album);
            note_field(&mut common, &mut uniform, "year", &f.fields.year);
            note_field(&mut common, &mut uniform, "genre", &f.fields.genre);
            if !f.tag_kind.is_empty() { kinds.insert(f.tag_kind); }
        }
    }
    let mut fields = TagFields::default();
    if count > 0 {
        // A field shows its value only when every file in the folder
        // agrees on it; differing values leave it blank (the original's
        // folder view).
        for (key, value) in &common {
            if *uniform.get(key).unwrap_or(&false) {
                match key {
                    &"artist" => fields.artist = value.clone(),
                    &"album_artist" => fields.album_artist = value.clone(),
                    &"album" => fields.album = value.clone(),
                    &"year" => fields.year = value.clone(),
                    &"genre" => fields.genre = value.clone(),
                    _ => {}
                }
            }
        }
        fields.track = count.to_string();
    }
    Some(MusicFile {
        path: path.to_path_buf(),
        name,
        is_dir: true,
        tag_kind: if kinds.is_empty() { "Folder".into() } else { join_limited(&kinds) },
        has_cover: false,
        fields,
        duration_secs: duration,
        bitrate_kbps: if count == 0 { 0 } else { (bitrate_sum / count as u64) as u32 },
        sample_rate: 0,
        channels: 0,
        bit_depth: None,
        size_bytes: size,
        modified_secs,
        is_vbr: false,
        subfolder_count,
        cover: None,
    })
}

/// Dimensions of an embedded picture, for the "Picture: W x H, TYPE"
/// label (the original's format `Picture: %d x %d, %s`, 0x9ece3e).
pub fn image_dims(bytes: &[u8]) -> Result<(u32, u32), String> {
    let img = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
    Ok((img.width(), img.height()))
}

fn tag_kind_name(tag_type: lofty::tag::TagType) -> String {
    use lofty::tag::TagType::*;
    match tag_type {
        Id3v2 => "ID3v2".into(),
        Id3v1 => "ID3v1".into(),
        Ape => "APEv2".into(),
        VorbisComments => "Vorbis".into(),
        Mp4Ilst => "MP4".into(),
        RiffInfo => "WAV INFO".into(),
        AiffText => "AIFF".into(),
        // lofty marks TagType non-exhaustive; anything else is just "Tag".
        _ => "Tag".into(),
    }
}

/// The original trims a full timestamp down to the year ("Trim Year frame
/// if it is contain timestamp ... instead of year").
fn trim_year(raw: &str) -> String {
    let digits: String = raw.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.len() >= 4 {
        digits.chars().take(4).collect()
    } else {
        raw.to_string()
    }
}

/// The ID3v2 bits the app needs that lofty's generic tag does not carry:
/// the raw TRCK text (leading zero kept), the TDRC/TYER year, and the user
/// text frames (TXXX descriptions, Picard's MusicBrainz names). One pass
/// over the tag replaces three file re-reads per track.
struct Id3v2Extras {
    track: Option<String>,
    year: Option<String>,
    user_text: Vec<(String, String)>,
    genre_values: Vec<String>,
}

/// Decode a TCON body into its value list. ID3v2.4 stores several values
/// in one frame, null-separated (UTF-16: two-byte terminators); v2.3 holds
/// a single (possibly "/"-joined) value. Each value shares the frame's
/// encoding byte.
fn id3v2_text_values(body: &[u8]) -> Vec<String> {
    let Some((&encoding, rest)) = body.split_first() else { return vec![] };
    let segments: Vec<&[u8]> = if encoding == 1 || encoding == 2 {
        // UTF-16 values end with a two-byte terminator. Split on zero
        // UNITS, not zero bytes: in UTF-16LE the byte stream of "o" plus
        // the terminator is 6f 00 00 00, and a byte-pair scan would match
        // the o's own low byte and truncate the value mid-character.
        let mut parts = Vec::new();
        let mut start = 0;
        for (idx, unit) in rest.chunks_exact(2).enumerate() {
            let is_terminator = unit[0] == 0 && unit[1] == 0;
            if is_terminator {
                if idx * 2 > start {
                    parts.push(&rest[start..idx * 2]);
                }
                start = idx * 2 + 2;
            }
        }
        if start < rest.len() && rest.len() % 2 == 0 {
            parts.push(&rest[start..]);
        }
        parts
    } else {
        rest.split(|&b| b == 0).collect()
    };
    segments
        .into_iter()
        .filter(|seg| !seg.is_empty())
        .filter_map(|seg| {
            let mut framed = vec![encoding];
            framed.extend_from_slice(seg);
            id3v2_text(&framed)
        })
        .collect()
}

/// Read one text frame straight from an MP3's ID3v2 tag. lofty drops some
/// frames that are legal in the wild (for example a v2.4 TDRC timestamp in
/// a v2.3 tag), so the fields that matter to the original are read here.
fn id3v2_read_extras(path: &Path) -> Option<Id3v2Extras> {
    use std::io::{Read, Seek, SeekFrom};

    fn syncsafe(b: &[u8]) -> u64 {
        b.iter().fold(0, |acc, &x| (acc << 7) | (x & 0x7f) as u64)
    }
    fn plain(b: &[u8]) -> u64 {
        b.iter().fold(0, |acc, &x| (acc << 8) | x as u64)
    }

    let mut file = std::fs::File::open(path).ok()?;
    let mut header = [0u8; 10];
    file.read_exact(&mut header).ok()?;
    if &header[0..3] != b"ID3" || !(3..=4).contains(&header[3]) {
        return None;
    }
    let version = header[3];
    let tag_end = 10 + syncsafe(&header[6..10]);
    let mut pos = 10u64;
    if header[5] & 0x40 != 0 {
        let mut size = [0u8; 4];
        file.read_exact(&mut size).ok()?;
        let ext = if version == 4 { syncsafe(&size) } else { plain(&size) + 4 };
        pos += ext;
        file.seek(SeekFrom::Start(pos)).ok()?;
    }

    let mut track = None;
    let mut year = None;
    let mut user_text: Vec<(String, String)> = Vec::new();
    let mut genre_values: Vec<String> = Vec::new();
    while pos + 10 <= tag_end {
        let mut fh = [0u8; 10];
        if file.read_exact(&mut fh).is_err() || fh[0] == 0 {
            break;
        }
        let size = if version == 4 { syncsafe(&fh[4..8]) } else { plain(&fh[4..8]) };
        let mut body = vec![0u8; size.min(4096) as usize];
        let read_ok = size > 0 && file.read_exact(&mut body).is_ok();
        pos += 10 + size;
        if read_ok {
            match &fh[0..4] {
                b"TRCK" if track.is_none() => track = id3v2_text(&body),
                b"TDRC" | b"TYER" if year.is_none() => year = id3v2_text(&body),
                b"TCON" => genre_values.extend(
                    id3v2_text_values(&body).into_iter().filter(|v| !v.is_empty()),
                ),
                b"TXXX" => {
                    if let Some((desc, value)) = id3v2_user_text(&body) {
                        user_text.push((desc, value));
                    }
                }
                _ => {}
            }
        }
        file.seek(SeekFrom::Start(pos)).ok()?;
    }
    // Duplicate TCON frames (some writers emit several) contribute their
    // values in order; repeats are dropped.
    let mut unique: Vec<String> = Vec::new();
    for value in genre_values {
        if !unique.contains(&value) {
            unique.push(value);
        }
    }
    Some(Id3v2Extras { track, year, user_text, genre_values: unique })
}

/// A TXXX body: encoding byte, description and value, each terminated in
/// that encoding.
fn id3v2_user_text(body: &[u8]) -> Option<(String, String)> {
    let (&encoding, rest) = body.split_first()?;
    match encoding {
        0 => {
            let end = rest.iter().position(|&b| b == 0)?;
            let desc: String = rest[..end].iter().map(|&b| b as char).collect();
            let value: String = rest[end + 1..]
                .iter()
                .take_while(|&&b| b != 0)
                .map(|&b| b as char)
                .collect();
            Some((desc, value))
        }
        3 => {
            let end = rest.iter().position(|&b| b == 0)?;
            let desc = String::from_utf8_lossy(&rest[..end]).into_owned();
            let value = String::from_utf8_lossy(
                rest[end + 1..].split(|&b| b == 0).next().unwrap_or(&[]),
            )
            .into_owned();
            Some((desc, value))
        }
        1 | 2 => {
            fn units16(bytes: &[u8], big_endian_default: bool) -> (bool, &[u8]) {
                match bytes {
                    [0xFF, 0xFE, r @ ..] => (false, r),
                    [0xFE, 0xFF, r @ ..] => (true, r),
                    _ => (big_endian_default, bytes),
                }
            }
            let (be, units) = units16(rest, encoding == 2);
            let mut i = 0;
            let mut desc_end = None;
            while i + 1 < units.len() {
                let u = if be {
                    u16::from_be_bytes([units[i], units[i + 1]])
                } else {
                    u16::from_le_bytes([units[i], units[i + 1]])
                };
                if u == 0 {
                    desc_end = Some(i + 2);
                    break;
                }
                i += 2;
            }
            let desc_end = desc_end?;
            let desc = String::from_utf16_lossy(
                &units[..desc_end - 2]
                    .chunks_exact(2)
                    .map(|p| {
                        if be {
                            u16::from_be_bytes([p[0], p[1]])
                        } else {
                            u16::from_le_bytes([p[0], p[1]])
                        }
                    })
                    .collect::<Vec<u16>>(),
            );
            let (be2, units2) = units16(&units[desc_end..], be);
            let value: Vec<u16> = units2
                .chunks_exact(2)
                .map(|p| {
                    if be2 {
                        u16::from_be_bytes([p[0], p[1]])
                    } else {
                        u16::from_le_bytes([p[0], p[1]])
                    }
                })
                .take_while(|&u| u != 0)
                .collect();
            Some((desc, String::from_utf16_lossy(&value)))
        }
        _ => None,
    }
}

/// The text of an ID3v2 text frame body: an encoding byte, then the text.
fn id3v2_text(body: &[u8]) -> Option<String> {
    let (&encoding, text) = body.split_first()?;
    let text = match encoding {
        1 | 2 => {
            let (big_endian, units) = match text {
                [0xFF, 0xFE, rest @ ..] => (false, rest),
                [0xFE, 0xFF, rest @ ..] => (true, rest),
                _ => (encoding == 2, text),
            };
            let units: Vec<u16> = units
                .chunks_exact(2)
                .map(|p| {
                    if big_endian {
                        u16::from_be_bytes([p[0], p[1]])
                    } else {
                        u16::from_le_bytes([p[0], p[1]])
                    }
                })
                .take_while(|&u| u != 0)
                .collect();
            String::from_utf16_lossy(&units)
        }
        0 => text.iter().take_while(|&&b| b != 0).map(|&b| b as char).collect(),
        _ => String::from_utf8_lossy(text.split(|&b| b == 0).next().unwrap_or(&[])).into_owned(),
    };
    Some(text)
}

/// Build a row from ASF/WMA metadata. Lofty cannot read ASF, so these files
/// would otherwise be silently dropped by the folder scanner.
fn read_asf_file(path: &Path, info: asf::Info) -> MusicFile {
    fn first(a: String, b: String) -> String {
        if a.is_empty() { b } else { a }
    }
    fn split_pair(raw: &str) -> (String, String) {
        match raw.split_once('/') {
            Some((a, b)) => (a.trim().to_string(), b.trim().to_string()),
            None => (raw.trim().to_string(), String::new()),
        }
    }

    let item = |names: &[&str]| -> String {
        for name in names {
            if let Some(value) = info.items.get(*name) {
                if !value.is_empty() {
                    return value.clone();
                }
            }
        }
        String::new()
    };

    let content = &info.content;
    let mut fields = TagFields::default();
    fields.title = first(content[0].clone(), item(&["Title", "WM/Title"]));
    fields.artist = first(
        content[1].clone(),
        item(&["artist", "Artist", "Author", "WM/Author"]),
    );
    fields.copyright = first(content[2].clone(), item(&["Copyright", "WM/Copyright"]));
    fields.comment = first(
        content[3].clone(),
        item(&["Description", "Comment", "WM/Description"]),
    );
    fields.rating = first(content[4].clone(), item(&["Rating", "WM/Rating"]));
    fields.album = item(&["album", "Album", "WM/AlbumTitle"]);
    fields.album_artist = item(&["album_artist", "AlbumArtist", "WM/AlbumArtist"]);
    fields.year = trim_year(&item(&["date", "Year", "WM/Year", "Original Year"]));
    fields.genre = item(&["genre", "Genre", "WM/Genre"]);

    let track_raw = item(&["track", "Track", "WM/TrackNumber", "WM/Track"]);
    (fields.track, fields.track_total) = split_pair(&track_raw);
    if fields.track_total.is_empty() {
        fields.track_total = item(&["TrackTotal", "WM/TrackTotal"]);
    }
    let disc_raw = item(&["disc", "Disc", "WM/PartOfSet"]);
    (fields.disc, fields.disc_total) = split_pair(&disc_raw);
    if fields.disc_total.is_empty() {
        fields.disc_total = item(&["DiscTotal", "WM/DiscTotal"]);
    }

    fields.bpm = item(&["tempo", "BPM", "BeatsPerMinute", "WM/BeatsPerMinute"]);
    fields.mood = item(&["Mood", "WM/Mood"]);
    fields.lyrics = item(&["Lyrics", "WM/Lyrics"]);
    fields.composer = item(&["composer", "Composer", "WM/Composer"]);
    fields.orig_artist = item(&["OriginalArtist", "WM/OriginalArtist"]);
    fields.url = item(&["URL", "WM/URL"]);
    fields.encoded_by = item(&["encoded_by", "EncodedBy", "WM/EncodedBy"]);
    fields.conductor = item(&["Conductor", "WM/Conductor"]);
    fields.lyricist = item(&["Lyricist", "WM/Lyricist"]);
    fields.label = item(&["publisher", "Label", "WM/Publisher"]);
    fields.remixed_by = item(&["Remixer", "WM/Remixer"]);
    fields.isrc = item(&["ISRC", "WM/ISRC"]);
    fields.catalog = item(&["CatalogNumber", "WM/CatalogNumber"]);
    fields.initial_key = item(&["InitialKey", "WM/InitialKey"]);
    fields.orig_lyricist = item(&["WM/OriginalLyricist"]);
    fields.radio_name = item(&["WM/InternetRadioStationName"]);
    fields.file_page = item(&["WM/AudioFileUrl"]);
    fields.artist_page = item(&["WM/TrackArtistURL"]);
    fields.source_page = item(&["WM/AudioSourceURL"]);
    fields.radio_page = item(&["WM/RadioStationURL"]);
    fields.buy_page = item(&["WM/PaymentURL"]);
    fields.grouping = item(&["WM/ContentGroupDescription", "Grouping"]);
    fields.subtitle = item(&["WM/SubTitle", "Subtitle"]);
    fields.release_time = item(&["Original Date", "ReleaseTime", "WM/ReleaseTime"]);
    fields.podcast_category = item(&["WM/PodcastSeriesCategory"]);
    fields.podcast_description = item(&["WM/PodcastDescription"]);
    fields.podcast_id = item(&["WM/PodcastGlobalUniqueId"]);
    fields.podcast_url = item(&["WM/PodcastURL"]);
    fields.show_title = item(&["WM/ShowName"]);
    fields.episode_id = item(&["WM/Description"]);
    fields.season_number = item(&["WM/SeasonNumber", "SeasonNumber"]);
    fields.episode_number = item(&["WM/EpisodeNumber", "EpisodeNumber"]);
    fields.sort_title = item(&["WM/TrackTitleSortOrder"]);
    fields.sort_artist = item(&["WM/TrackArtistSortOrder"]);
    fields.sort_album_artist = item(&["WM/AlbumArtistSortOrder"]);
    fields.sort_album = item(&["WM/AlbumTitleSortOrder"]);
    fields.sort_composer = item(&["WM/ComposerSortOrder"]);
    fields.sort_show = item(&["WM/ShowNameSortOrder"]);
    fields.mb_album_type = item(&["MusicBrainz Album Type", "musicbrainz album type"]);
    fields.mb_album_artist_id = item(&["MusicBrainz Album Artist Id", "musicbrainz album artist id"]);
    fields.mb_album_id = item(&["MusicBrainz Album Id", "musicbrainz album id"]);
    fields.mb_album_status = item(&["MusicBrainz Album Status", "musicbrainz album status"]);
    fields.mb_artist_id = item(&["MusicBrainz Artist Id", "musicbrainz artist id"]);
    fields.mb_recording_id = item(&["MusicBrainz Track Id", "musicbrainz track id"]);
    fields.mb_track_id = fields.mb_recording_id.clone();
    fields.mb_release_group_id = item(&[
        "MusicBrainz Release Group Id",
        "musicbrainz release group id",
    ]);
    fields.mb_release_track_id = item(&[
        "MusicBrainz Release Track Id",
        "musicbrainz release track id",
    ]);
    fields.mb_work_id = item(&["MusicBrainz Work Id", "musicbrainz work id"]);
    fields.rg_track_gain = item(&["replaygain_track_gain"]);
    fields.rg_track_peak = item(&["replaygain_track_peak"]);
    fields.rg_album_gain = item(&["replaygain_album_gain"]);
    fields.rg_album_peak = item(&["replaygain_album_peak"]);
    let compilation = item(&["Compilation", "WM/Compilation"]);
    fields.compilation = if compilation.is_empty() {
        None
    } else {
        Some(compilation == "1" || compilation.eq_ignore_ascii_case("true"))
    };

    let meta = std::fs::metadata(path).ok();
    let modified_secs = meta
        .as_ref()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let is_vbr = info
        .items
        .get("IsVBR")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    MusicFile {
        path: path.to_path_buf(),
        name: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        is_dir: false,
        tag_kind: "WMA".into(),
        has_cover: false,
        subfolder_count: 0,
        fields,
        duration_secs: info.duration_secs,
        bitrate_kbps: info.bitrate_kbps,
        sample_rate: info.sample_rate,
        channels: info.channels,
        bit_depth: None,
        size_bytes: meta.map(|m| m.len()).unwrap_or(0),
        modified_secs,
        is_vbr,
        cover: None,
    }
}

/// Read one file's tags and properties with lofty.
/// Read one file's tags and properties with lofty.
pub fn read_file(path: &Path) -> Option<MusicFile> {
    read_file_opts(path, true)
}

/// Same, with `keep_cover` false the embedded art is not held in memory
/// (`has_cover` still reports it; `read_cover` loads it on demand). Bulk
/// scans of a large library use this so thousands of covers cannot pin
/// gigabytes of image bytes in RAM.
pub fn read_file_opts(path: &Path, keep_cover: bool) -> Option<MusicFile> {
    if let Some(info) = asf::read(path) {
        return Some(read_asf_file(path, info));
    }
    let tagged: TaggedFile = Probe::open(path).ok()?.read().ok()?;
    let props = tagged.properties();
    let duration_secs = props.duration().as_secs_f64();
    let bitrate_kbps = props.audio_bitrate().unwrap_or(0);
    let sample_rate = props.sample_rate().unwrap_or(0);
    let channels = props.channels().unwrap_or(0);
    let bit_depth = props.bit_depth();

    let meta = std::fs::metadata(path).ok();
    let size_bytes = meta.as_ref().map(|m| m.len()).unwrap_or(0);
    let modified_secs = meta
        .as_ref()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let tag = tagged.primary_tag().cloned();
    let has_cover = tag.as_ref().map(|t| !t.pictures().is_empty()).unwrap_or(false);
    // The raw ID3v2 frames the generic tag does not carry (raw TRCK text,
    // TDRC/TYER, TXXX user texts), read in one pass.
    let extras = if tag
        .as_ref()
        .map(|t| t.tag_type() == lofty::tag::TagType::Id3v2)
        .unwrap_or(false)
    {
        id3v2_read_extras(path)
    } else {
        None
    };

    let (tag_kind, mut fields, cover) = match &tag {
        Some(t) => {
            let kind = tag_kind_name(t.tag_type());
            let mut f = TagFields::default();
            f.title = t.title().unwrap_or_default().into_owned();
            f.artist = t.artist().unwrap_or_default().into_owned();
            f.album = t.album().unwrap_or_default().into_owned();
            f.album_artist = t
                .get_string(ItemKey::AlbumArtist)
                .unwrap_or_default()
                .to_string();
            f.year = t.date().map(|d| d.year.to_string()).unwrap_or_default();
            // Multi-value genres: ID3v2 carries them in one TCON frame
            // (several null-separated values, or duplicate frames), and
            // Vorbis/MP4/APE carry one item per value - lofty's genre()
            // keeps only the first, so join every value.
            f.genre = if let Some(e) = extras.as_ref().filter(|e| !e.genre_values.is_empty()) {
                e.genre_values.join(";")
            } else {
                let all: Vec<String> = t
                    .get_strings(ItemKey::Genre)
                    .map(str::to_string)
                    .collect();
                if all.is_empty() {
                    t.genre().unwrap_or_default().into_owned()
                } else {
                    all.join(";")
                }
            };
            f.comment = t.comment().unwrap_or_default().into_owned();
            f.track = t
                .get_string(ItemKey::TrackNumber)
                .map(str::to_string)
                .or_else(|| t.track().map(|v| v.to_string()))
                .unwrap_or_default();
            if t.tag_type() == lofty::tag::TagType::Id3v2 {
                if let Some(raw) = extras.as_ref().and_then(|e| e.track.clone()) {
                    if raw.parse::<u32>().ok() == f.track.parse::<u32>().ok() {
                        f.track = raw;
                    }
                }
            }
            f.track_total = t
                .get_string(ItemKey::TrackTotal)
                .map(str::to_string)
                .or_else(|| t.track_total().map(|v| v.to_string()))
                .unwrap_or_default();
            f.disc = t.disk().map(|v| v.to_string()).unwrap_or_default();
            f.disc_total = t.disk_total().map(|v| v.to_string()).unwrap_or_default();
            f.composer = t.get_string(ItemKey::Composer).unwrap_or_default().into();
            f.orig_artist = t.get_string(ItemKey::OriginalArtist).unwrap_or_default().into();
            f.copyright = t.get_string(ItemKey::CopyrightMessage).unwrap_or_default().into();
            f.url = t.get_string(ItemKey::TrackArtistUrl).unwrap_or_default().into();
            f.encoded_by = t.get_string(ItemKey::EncodedBy).unwrap_or_default().into();
            f.bpm = t.get_string(ItemKey::IntegerBpm).unwrap_or_default().into();
            f.mood = t.get_string(ItemKey::Mood).unwrap_or_default().into();
            f.rating = t.get_string(ItemKey::Popularimeter).unwrap_or_default().into();
            f.lyrics = t
                .get_string(ItemKey::UnsyncLyrics)
                .or_else(|| t.get_string(ItemKey::Lyrics))
                .unwrap_or_default()
                .into();
            f.conductor = t.get_string(ItemKey::Conductor).unwrap_or_default().into();
            f.lyricist = t.get_string(ItemKey::Lyricist).unwrap_or_default().into();
            f.label = t.get_string(ItemKey::Label).unwrap_or_default().into();
            f.remixed_by = t.get_string(ItemKey::Remixer).unwrap_or_default().into();
            f.isrc = t.get_string(ItemKey::Isrc).unwrap_or_default().into();
            f.catalog = t.get_string(ItemKey::CatalogNumber).unwrap_or_default().into();
            f.initial_key = t.get_string(ItemKey::InitialKey).unwrap_or_default().into();
            f.orig_lyricist = t.get_string(ItemKey::OriginalLyricist).unwrap_or_default().into();
            f.radio_name = t.get_string(ItemKey::InternetRadioStationName).unwrap_or_default().into();
            f.file_page = t.get_string(ItemKey::AudioFileUrl).unwrap_or_default().into();
            f.artist_page = t.get_string(ItemKey::TrackArtistUrl).unwrap_or_default().into();
            f.source_page = t.get_string(ItemKey::AudioSourceUrl).unwrap_or_default().into();
            f.radio_page = t.get_string(ItemKey::RadioStationUrl).unwrap_or_default().into();
            f.buy_page = t.get_string(ItemKey::PaymentUrl).unwrap_or_default().into();
            f.grouping = t.get_string(ItemKey::ContentGroup).unwrap_or_default().into();
            f.subtitle = t.get_string(ItemKey::TrackSubtitle).unwrap_or_default().into();
            f.release_time = t
                .get_string(ItemKey::ReleaseDate)
                .or_else(|| t.get_string(ItemKey::OriginalReleaseDate))
                .unwrap_or_default()
                .into();
            f.podcast_category = t.get_string(ItemKey::PodcastSeriesCategory).unwrap_or_default().into();
            f.podcast_description = t.get_string(ItemKey::PodcastDescription).unwrap_or_default().into();
            f.podcast_id = t.get_string(ItemKey::PodcastGlobalUniqueId).unwrap_or_default().into();
            f.podcast_url = t.get_string(ItemKey::PodcastUrl).unwrap_or_default().into();
            f.show_title = t.get_string(ItemKey::ShowName).unwrap_or_default().into();
            f.episode_id = t.get_string(ItemKey::Description).unwrap_or_default().into();
            f.season_number = t.get_string(ItemKey::Work).unwrap_or_default().into();
            f.episode_number = t.get_string(ItemKey::Movement).unwrap_or_default().into();
            f.sort_title = t.get_string(ItemKey::TrackTitleSortOrder).unwrap_or_default().into();
            f.sort_artist = t.get_string(ItemKey::TrackArtistSortOrder).unwrap_or_default().into();
            f.sort_album_artist = t.get_string(ItemKey::AlbumArtistSortOrder).unwrap_or_default().into();
            f.sort_album = t.get_string(ItemKey::AlbumTitleSortOrder).unwrap_or_default().into();
            f.sort_composer = t.get_string(ItemKey::ComposerSortOrder).unwrap_or_default().into();
            f.sort_show = t.get_string(ItemKey::ShowNameSortOrder).unwrap_or_default().into();
            // The release ID and album ID are the same MusicBrainz
            // identifier (Picard's "Album Id"), so both boxes show it.
            f.mb_album_type = t.get_string(ItemKey::MusicBrainzReleaseType).unwrap_or_default().into();
            f.mb_album_artist_id = t.get_string(ItemKey::MusicBrainzReleaseArtistId).unwrap_or_default().into();
            f.mb_album_id = t.get_string(ItemKey::MusicBrainzReleaseId).unwrap_or_default().into();
            f.mb_artist_id = t.get_string(ItemKey::MusicBrainzArtistId).unwrap_or_default().into();
            f.mb_recording_id = t.get_string(ItemKey::MusicBrainzRecordingId).unwrap_or_default().into();
            f.mb_track_id = f.mb_recording_id.clone();
            f.mb_release_group_id = t.get_string(ItemKey::MusicBrainzReleaseGroupId).unwrap_or_default().into();
            f.mb_release_track_id = t.get_string(ItemKey::MusicBrainzTrackId).unwrap_or_default().into();
            f.mb_work_id = t.get_string(ItemKey::MusicBrainzWorkId).unwrap_or_default().into();
            f.rg_track_gain = t.get_string(ItemKey::ReplayGainTrackGain).unwrap_or_default().into();
            f.rg_track_peak = t.get_string(ItemKey::ReplayGainTrackPeak).unwrap_or_default().into();
            f.rg_album_gain = t.get_string(ItemKey::ReplayGainAlbumGain).unwrap_or_default().into();
            f.rg_album_peak = t.get_string(ItemKey::ReplayGainAlbumPeak).unwrap_or_default().into();
            f.compilation = t.get_string(ItemKey::FlagCompilation).map(|s| s == "1");
            // Keep a timestamp-looking year trimmed to four digits. Some
            // taggers write a v2.4 TDRC frame into a v2.3 tag; lofty skips
            // that, so read the raw frame before giving up on the year.
            f.year = trim_year(&f.year);
            if f.year.len() != 4 || !f.year.chars().all(|c| c.is_ascii_digit()) {
                if let Some(raw_year) = extras
                    .as_ref()
                    .and_then(|e| e.year.clone())
                    .map(|y| trim_year(&y))
                    .filter(|y| y.len() == 4 && y.chars().all(|c| c.is_ascii_digit()))
                {
                    f.year = raw_year;
                }
            }
            let cover = t.pictures().first().map(|p| {
                let mime = match p.mime_type() {
                    Some(MimeType::Jpeg) => "JPEG",
                    Some(MimeType::Png) => "PNG",
                    Some(MimeType::Bmp) => "BMP",
                    Some(MimeType::Gif) => "GIF",
                    _ => "Picture",
                };
                (mime.to_string(), std::sync::Arc::new(p.data().to_vec()))
            });
            (kind, f, cover)
        }
        None => (String::new(), TagFields::default(), None),
    };
    if tagged.file_type() == FileType::Mpeg {
        if let Some(extras) = &extras {
            let text = |desc: &str| {
                extras
                    .user_text
                    .iter()
                    .rev()
                    .find(|(d, _)| d == desc)
                    .map(|(_, v)| v.clone())
                    .unwrap_or_default()
            };
            fields.mb_album_status = text(MB_ALBUM_STATUS_TXXX);
            fields.mb_release_type = text(MB_RELEASE_TYPE_TXXX);
            fields.mb_album_release_country = text(MB_ALBUM_RELEASE_COUNTRY_TXXX);
        }
    }

    Some(MusicFile {
        path: path.to_path_buf(),
        name: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        is_dir: false,
        tag_kind,
        fields,
        duration_secs,
        bitrate_kbps,
        sample_rate,
        channels,
        bit_depth,
        size_bytes,
        modified_secs,
        // lofty's generic properties do not expose the mp3 VBR flag; the
        // original reads its own flag at item+0x34 (sub_ca0821).
        is_vbr: false,
        subfolder_count: 0,
        has_cover,
        cover: if keep_cover { cover } else { None },
    })
}

/// The embedded cover of a file, read on demand (see `read_file_opts`).
pub fn read_cover(path: &Path) -> Option<(String, std::sync::Arc<Vec<u8>>)> {
    let tagged: TaggedFile = Probe::open(path).ok()?.read().ok()?;
    let t = tagged.primary_tag()?;
    let p = t.pictures().first()?;
    let mime = match p.mime_type() {
        Some(MimeType::Jpeg) => "JPEG",
        Some(MimeType::Png) => "PNG",
        Some(MimeType::Bmp) => "BMP",
        Some(MimeType::Gif) => "GIF",
        _ => "Picture",
    };
    Some((mime.to_string(), std::sync::Arc::new(p.data().to_vec())))
}

/// Write the checked fields into the real file's tag and save it.
/// Returns an error message on failure (mirrors the original's
/// "Error while working with music file: ..." dialog).
/// lofty stores TrackNumber as a number, so "03" would come back as "3" in
/// an ID3v2 tag. This writes the TRCK frame as text so the zero is kept.
/// ID3v2 keeps the total in the same frame ("03/12"), so the caller passes
/// the complete text, including "/total" when one is set.

/// Write options used for every save.
///
/// Some MP3s carry more than 1 KiB of zero padding between their ID3v2 tag
/// and the first audio frame (Picard-written Chigliak tracks have ~1.2 KiB).
/// lofty re-detects the file format from the content on every save and only
/// searches the default `max_junk_bytes` (1024) bytes for the first frame
/// sync, so the save fails with "no format could be determined from the
/// provided file". Reading still works because the format is taken from the
/// ".mp3" extension. Raising the limit makes those files writable.
const SAVE_MAX_JUNK_BYTES: usize = 8 * 1024;

fn write_options() -> WriteOptions {
    WriteOptions::new()
        .parse_options(ParseOptions::new().max_junk_bytes(SAVE_MAX_JUNK_BYTES))
}

/// Rewrite an MP3's genre as a proper ID3v2.4 multi-value TCON frame
/// (separate values, null-separated in the frame) so genre browsers such
/// as foobar2000 see each genre individually. ID3v2.3 has no multi-value
/// convention, so those files keep one joined value.
fn write_id3v2_genre_values(path: &Path, values: &[String]) -> Result<(), String> {
    use std::io::Read;

    let mut head = [0u8; 10];
    std::fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut head))
        .map_err(|e| e.to_string())?;
    let v23 = &head[0..3] == *b"ID3" && head[3] == 3;

    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut mpeg = MpegFile::read_from(&mut file, ParseOptions::new()).map_err(|e| e.to_string())?;
    drop(file);
    let Some(id3) = mpeg.id3v2_mut() else {
        return Ok(());
    };
    let id = FrameId::Valid(Cow::Borrowed("TCON"));
    let _: Vec<_> = id3.remove(&id).collect();
    let stored: String = if v23 {
        values.join(";")
    } else {
        // ID3v2.4 multi-value: the values are null-separated in the frame
        // body (with a trailing terminator, like the taggers that wrote
        // these files).
        format!("{}\0", values.join("\0"))
    };
    id3.insert(Frame::Text(TextInformationFrame::new(
        id,
        TextEncoding::UTF8,
        stored,
    )));
    mpeg.save_to_path(path, write_options()).map_err(|e| e.to_string())
}

fn write_id3v2_track_text(path: &Path, track: &str) -> Result<(), String> {    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut mpeg = MpegFile::read_from(&mut file, ParseOptions::new()).map_err(|e| e.to_string())?;
    drop(file);
    let Some(id3) = mpeg.id3v2_mut() else {
        return Ok(());
    };
    let id = FrameId::Valid(Cow::Borrowed("TRCK"));
    let _: Vec<_> = id3.remove(&id).collect();
    id3.insert(Frame::Text(TextInformationFrame::new(id, TextEncoding::UTF8, track.to_string())));
    mpeg.save_to_path(path, write_options()).map_err(|e| e.to_string())
}

/// MusicBrainz values lofty has no key for; MP3 files keep them as ID3v2
/// user-text frames under these descriptions (the names Picard uses).
const MB_ALBUM_STATUS_TXXX: &str = "MusicBrainz Album Status";
const MB_RELEASE_TYPE_TXXX: &str = "MusicBrainz Release Type";
const MB_ALBUM_RELEASE_COUNTRY_TXXX: &str = "MusicBrainz Album Release Country";

/// Write the ticked user-text values into the ID3v2 tag; an empty value
/// removes its frame.
fn write_id3v2_user_text(path: &Path, items: &[(&str, &String, bool)]) -> Result<(), String> {
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut mpeg = MpegFile::read_from(&mut file, ParseOptions::new()).map_err(|e| e.to_string())?;
    drop(file);
    let Some(id3) = mpeg.id3v2_mut() else {
        return Ok(());
    };
    for (desc, value, ticked) in items {
        if !*ticked {
            continue;
        }
        if value.is_empty() {
            id3.remove_user_text(desc);
        } else {
            id3.insert_user_text(desc.to_string(), value.to_string());
        }
    }
    mpeg.save_to_path(path, write_options()).map_err(|e| e.to_string())
}

/// Write checked fields into an ASF/WMA file. ASF uses UTF-16 name/value
/// attributes, so the field mapping lives here instead of going through
/// lofty (which cannot read the container at all).
fn save_asf(path: &Path, fields: &TagFields, checked: &[Field]) -> Result<(), String> {
    use std::collections::BTreeMap;

    let mut updates: BTreeMap<String, String> = BTreeMap::new();
    let has = |f: Field| checked.contains(&f);
    let mut put = |names: &[&str], value: String| {
        for name in names {
            updates.insert((*name).to_string(), value.clone());
        }
    };
    let digits = |s: &str| leading_digits(s).unwrap_or_default();

    if has(Field::Title) {
        put(&["Title", "WM/Title"], fields.title.clone());
    }
    if has(Field::Artist) {
        put(
            &["Author", "artist", "Artist", "WM/Author"],
            fields.artist.clone(),
        );
    }
    if has(Field::Album) {
        put(
            &["album", "Album", "WM/AlbumTitle"],
            fields.album.clone(),
        );
    }
    if has(Field::AlbumArtist) {
        put(
            &["album_artist", "AlbumArtist", "WM/AlbumArtist"],
            fields.album_artist.clone(),
        );
    }
    if has(Field::Year) {
        let year = trim_year(&fields.year);
        put(&["date", "Year", "WM/Year"], year);
    }
    if has(Field::Genre) {
        put(&["genre", "Genre", "WM/Genre"], fields.genre.clone());
    }
    if has(Field::Comment) {
        put(
            &["Description", "Comment", "WM/Description"],
            fields.comment.clone(),
        );
    }
    if has(Field::Track) || has(Field::TrackTotal) {
        let number = digits(&fields.track);
        let total = digits(&fields.track_total);
        let value = if total.is_empty() {
            number
        } else {
            format!("{number}/{total}")
        };
        put(&["track", "Track", "WM/TrackNumber", "WM/Track"], value);
        put(&["TrackTotal", "WM/TrackTotal"], total);
    }
    if has(Field::Disc) || has(Field::DiscTotal) {
        let number = digits(&fields.disc);
        let total = digits(&fields.disc_total);
        let value = if total.is_empty() {
            number
        } else {
            format!("{number}/{total}")
        };
        put(&["disc", "Disc", "WM/PartOfSet"], value);
        put(&["DiscTotal", "WM/DiscTotal"], total);
    }
    if has(Field::Bpm) {
        put(
            &["tempo", "BPM", "BeatsPerMinute", "WM/BeatsPerMinute"],
            digits(&fields.bpm),
        );
    }
    if has(Field::Mood) {
        put(&["Mood", "WM/Mood"], fields.mood.clone());
    }
    if has(Field::Rating) {
        put(&["Rating", "WM/Rating"], fields.rating.clone());
    }
    if has(Field::Lyrics) {
        put(&["Lyrics", "WM/Lyrics"], fields.lyrics.clone());
    }
    if has(Field::Composer) {
        put(
            &["composer", "Composer", "WM/Composer"],
            fields.composer.clone(),
        );
    }
    if has(Field::OrigArtist) {
        put(
            &["OriginalArtist", "WM/OriginalArtist"],
            fields.orig_artist.clone(),
        );
    }
    if has(Field::Copyright) {
        put(&["Copyright", "WM/Copyright"], fields.copyright.clone());
    }
    if has(Field::Url) {
        put(&["URL", "WM/URL"], fields.url.clone());
    }
    if has(Field::EncodedBy) {
        put(
            &["encoded_by", "EncodedBy", "WM/EncodedBy"],
            fields.encoded_by.clone(),
        );
    }
    if has(Field::Conductor) {
        put(&["Conductor", "WM/Conductor"], fields.conductor.clone());
    }
    if has(Field::Lyricist) {
        put(&["Lyricist", "WM/Lyricist"], fields.lyricist.clone());
    }
    if has(Field::Label) {
        put(
            &["publisher", "Label", "WM/Publisher"],
            fields.label.clone(),
        );
    }
    if has(Field::RemixedBy) {
        put(&["Remixer", "WM/Remixer"], fields.remixed_by.clone());
    }
    if has(Field::Isrc) {
        put(&["ISRC", "WM/ISRC"], fields.isrc.clone());
    }
    if has(Field::Catalog) {
        put(
            &["CatalogNumber", "WM/CatalogNumber"],
            fields.catalog.clone(),
        );
    }
    if has(Field::InitialKey) {
        put(
            &["InitialKey", "WM/InitialKey"],
            fields.initial_key.clone(),
        );
    }
    for (field, names) in [
        (Field::OrigLyricist, &["WM/OriginalLyricist"][..]),
        (Field::RadioName, &["WM/InternetRadioStationName"][..]),
        (Field::FilePage, &["WM/AudioFileUrl"][..]),
        (Field::ArtistPage, &["WM/TrackArtistURL"][..]),
        (Field::SourcePage, &["WM/AudioSourceURL"][..]),
        (Field::RadioPage, &["WM/RadioStationURL"][..]),
        (Field::BuyPage, &["WM/PaymentURL"][..]),
        (Field::Grouping, &["WM/ContentGroupDescription", "Grouping"][..]),
        (Field::Subtitle, &["WM/SubTitle", "Subtitle"][..]),
        (Field::ReleaseTime, &["Original Date", "ReleaseTime", "WM/ReleaseTime"][..]),
        (Field::PodcastCategory, &["WM/PodcastSeriesCategory"][..]),
        (Field::PodcastDescription, &["WM/PodcastDescription"][..]),
        (Field::PodcastId, &["WM/PodcastGlobalUniqueId"][..]),
        (Field::PodcastUrl, &["WM/PodcastURL"][..]),
        (Field::ShowTitle, &["WM/ShowName"][..]),
        (Field::EpisodeId, &["WM/Description"][..]),
        (Field::SeasonNumber, &["WM/SeasonNumber", "SeasonNumber"][..]),
        (Field::EpisodeNumber, &["WM/EpisodeNumber", "EpisodeNumber"][..]),
        (Field::SortTitle, &["WM/TrackTitleSortOrder"][..]),
        (Field::SortArtist, &["WM/TrackArtistSortOrder"][..]),
        (Field::SortAlbumArtist, &["WM/AlbumArtistSortOrder"][..]),
        (Field::SortAlbum, &["WM/AlbumTitleSortOrder"][..]),
        (Field::SortComposer, &["WM/ComposerSortOrder"][..]),
        (Field::SortShow, &["WM/ShowNameSortOrder"][..]),
        (Field::MbAlbumType, &["MusicBrainz Album Type"][..]),
        (Field::MbAlbumArtistId, &["MusicBrainz Album Artist Id"][..]),
        (Field::MbAlbumId, &["MusicBrainz Album Id"][..]),
        (Field::MbAlbumStatus, &["MusicBrainz Album Status"][..]),
        (Field::MbArtistId, &["MusicBrainz Artist Id"][..]),
        (Field::MbRecordingId, &["MusicBrainz Track Id"][..]),
        (Field::MbReleaseGroupId, &["MusicBrainz Release Group Id"][..]),
        (Field::MbReleaseTrackId, &["MusicBrainz Release Track Id"][..]),
        (Field::MbWorkId, &["MusicBrainz Work Id"][..]),
        (Field::RgTrackGain, &["replaygain_track_gain"][..]),
        (Field::RgTrackPeak, &["replaygain_track_peak"][..]),
        (Field::RgAlbumGain, &["replaygain_album_gain"][..]),
        (Field::RgAlbumPeak, &["replaygain_album_peak"][..]),
    ] {
        if has(field) {
            put(names, fields.get(field).to_string());
        }
    }
    if has(Field::MbTrackId) && !has(Field::MbRecordingId) {
        put(&["MusicBrainz Track Id"], fields.mb_track_id.clone());
    }
    if has(Field::Compilation) {
        let value = match fields.compilation {
            Some(true) => "1".to_string(),
            _ => String::new(),
        };
        put(&["Compilation", "WM/Compilation"], value);
    }

    // Keep the original timestamp, as the lofty save path does.
    let times = std::fs::metadata(path).ok().and_then(|m| {
        m.accessed()
            .ok()
            .and_then(|a| m.modified().ok().map(|mo| (a, mo)))
    });
    let result = asf::save(path, &updates).map_err(|e| {
        format!(
            "Error while working with music file:\r\n{e}\r\nFile name: {}",
            path.display()
        )
    });
    if let Some((a, m)) = times {
        restore_times(path, a, m);
    }
    result
}

pub fn save_fields(path: &Path, fields: &TagFields, checked: &[Field]) -> Result<(), String> {
    if asf::is_asf(path) {
        return save_asf(path, fields, checked);
    }
    let mut tagged: TaggedFile = Probe::open(path)
        .map_err(|e| e.to_string())?
        .read()
        .map_err(|e| e.to_string())?;

    // Make sure there is a primary tag to write into; the original creates
    // a tag of the file's native type (ID3v2 for mp3, Vorbis for ogg ...).
    if tagged.primary_tag().is_none() {
        let file_type = tagged.file_type();
        let tag = Tag::new(file_type.primary_tag_type());
        let _ = tagged.insert_tag(tag);
    }
    let file_type = tagged.file_type();
    let tag = match tagged.primary_tag_mut() {
        Some(t) => t,
        None => return Err("no tag to write into".into()),
    };

    let has = |f: Field| checked.contains(&f);
    if has(Field::Title) {
        tag.set_title(fields.title.clone());
    }
    if has(Field::Artist) {
        tag.set_artist(fields.artist.clone());
    }
    if has(Field::Album) {
        tag.set_album(fields.album.clone());
    }
    if has(Field::AlbumArtist) {
        let _ = tag.insert_text(ItemKey::AlbumArtist, fields.album_artist.clone());
    }
    if has(Field::Year) {
        // An empty year removes the date frame; leaving it untouched kept
        // the old year after the field was cleared in the editor.
        if fields.year.trim().is_empty() {
            tag.remove_date();
        } else if let Ok(year) = fields.year.parse::<u16>() {
            tag.set_date(Timestamp {
                year,
                month: None,
                day: None,
                hour: None,
                minute: None,
                second: None,
            });
        }
    }
    if has(Field::Genre) {
        let values: Vec<String> = fields
            .genre
            .split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        match file_type {            // foobar2000's multi-value layout for the tag formats that
            // carry one value per line/item: one GENRE line (Vorbis
            // comments) or one ©gen item (MP4) per genre - matching what
            // the genre pipeline writes. An empty list removes the tag.
            FileType::Flac | FileType::Opus | FileType::Vorbis | FileType::Speex | FileType::Mp4 => {
                tag.remove_key(ItemKey::Genre);
                for v in &values {
                    // push, not insert: insert replaces same-key items,
                    // which would leave only the last genre behind.
                    tag.push(TagItem::new(ItemKey::Genre, ItemValue::Text(v.clone())));
                }
            }
            _ => {
                tag.set_genre(fields.genre.clone());
            }
        }
    }
    if has(Field::Comment) {
        tag.set_comment(fields.comment.clone());
    }
    // An empty value removes the tag item; a number is kept as typed, so
    // "01" stays "01" in formats that store text (an empty total is no
    // longer written as "/0").
    if has(Field::Track) {
        match leading_digits(&fields.track) {
            Some(v) => {
                let _ = tag.insert_text(ItemKey::TrackNumber, v);
            }
            None if fields.track.trim().is_empty() => tag.remove_key(ItemKey::TrackNumber),
            None => {
                let _ = tag.insert_text(ItemKey::TrackNumber, "0".to_string());
            }
        }
    }
    if has(Field::TrackTotal) {
        match leading_digits(&fields.track_total) {
            Some(v) => {
                let _ = tag.insert_text(ItemKey::TrackTotal, v);
            }
            None => tag.remove_key(ItemKey::TrackTotal),
        }
    }
    if has(Field::Disc) {
        // An empty disc removes the number instead of writing 0, so
        // clearing the field really leaves it blank.
        match leading_number(&fields.disc) {
            Some(v) => tag.set_disk(v),
            None => tag.remove_disk(),
        }
    }
    if has(Field::DiscTotal) {
        match leading_number(&fields.disc_total) {
            Some(v) => tag.set_disk_total(v),
            None => tag.remove_disk_total(),
        }
    }
    for (field, key, value) in [
        (Field::Composer, ItemKey::Composer, &fields.composer),
        (Field::OrigArtist, ItemKey::OriginalArtist, &fields.orig_artist),
        (Field::Copyright, ItemKey::CopyrightMessage, &fields.copyright),
        (Field::Url, ItemKey::TrackArtistUrl, &fields.url),
        (Field::EncodedBy, ItemKey::EncodedBy, &fields.encoded_by),
        (Field::Mood, ItemKey::Mood, &fields.mood),
        (Field::Rating, ItemKey::Popularimeter, &fields.rating),
        (Field::Lyrics, ItemKey::UnsyncLyrics, &fields.lyrics),
        (Field::Conductor, ItemKey::Conductor, &fields.conductor),
        (Field::Lyricist, ItemKey::Lyricist, &fields.lyricist),
        (Field::Label, ItemKey::Label, &fields.label),
        (Field::RemixedBy, ItemKey::Remixer, &fields.remixed_by),
        (Field::Isrc, ItemKey::Isrc, &fields.isrc),
        (Field::Catalog, ItemKey::CatalogNumber, &fields.catalog),
        (Field::InitialKey, ItemKey::InitialKey, &fields.initial_key),
        (Field::OrigLyricist, ItemKey::OriginalLyricist, &fields.orig_lyricist),
        (Field::RadioName, ItemKey::InternetRadioStationName, &fields.radio_name),
        (Field::FilePage, ItemKey::AudioFileUrl, &fields.file_page),
        (Field::ArtistPage, ItemKey::TrackArtistUrl, &fields.artist_page),
        (Field::SourcePage, ItemKey::AudioSourceUrl, &fields.source_page),
        (Field::RadioPage, ItemKey::RadioStationUrl, &fields.radio_page),
        (Field::BuyPage, ItemKey::PaymentUrl, &fields.buy_page),
        (Field::Grouping, ItemKey::ContentGroup, &fields.grouping),
        (Field::Subtitle, ItemKey::TrackSubtitle, &fields.subtitle),
        (Field::ReleaseTime, ItemKey::ReleaseDate, &fields.release_time),
        (Field::PodcastCategory, ItemKey::PodcastSeriesCategory, &fields.podcast_category),
        (Field::PodcastDescription, ItemKey::PodcastDescription, &fields.podcast_description),
        (Field::PodcastId, ItemKey::PodcastGlobalUniqueId, &fields.podcast_id),
        (Field::PodcastUrl, ItemKey::PodcastUrl, &fields.podcast_url),
        (Field::ShowTitle, ItemKey::ShowName, &fields.show_title),
        (Field::EpisodeId, ItemKey::Description, &fields.episode_id),
        (Field::SeasonNumber, ItemKey::Work, &fields.season_number),
        (Field::EpisodeNumber, ItemKey::Movement, &fields.episode_number),
        (Field::SortTitle, ItemKey::TrackTitleSortOrder, &fields.sort_title),
        (Field::SortArtist, ItemKey::TrackArtistSortOrder, &fields.sort_artist),
        (Field::SortAlbumArtist, ItemKey::AlbumArtistSortOrder, &fields.sort_album_artist),
        (Field::SortAlbum, ItemKey::AlbumTitleSortOrder, &fields.sort_album),
        (Field::SortComposer, ItemKey::ComposerSortOrder, &fields.sort_composer),
        (Field::SortShow, ItemKey::ShowNameSortOrder, &fields.sort_show),
        (Field::MbAlbumType, ItemKey::MusicBrainzReleaseType, &fields.mb_album_type),
        (Field::MbAlbumArtistId, ItemKey::MusicBrainzReleaseArtistId, &fields.mb_album_artist_id),
        (Field::MbAlbumId, ItemKey::MusicBrainzReleaseId, &fields.mb_album_id),
        (Field::MbArtistId, ItemKey::MusicBrainzArtistId, &fields.mb_artist_id),
        (Field::MbRecordingId, ItemKey::MusicBrainzRecordingId, &fields.mb_recording_id),
        (Field::MbReleaseGroupId, ItemKey::MusicBrainzReleaseGroupId, &fields.mb_release_group_id),
        (Field::MbReleaseTrackId, ItemKey::MusicBrainzTrackId, &fields.mb_release_track_id),
        (Field::MbWorkId, ItemKey::MusicBrainzWorkId, &fields.mb_work_id),
        (Field::RgTrackGain, ItemKey::ReplayGainTrackGain, &fields.rg_track_gain),
        (Field::RgTrackPeak, ItemKey::ReplayGainTrackPeak, &fields.rg_track_peak),
        (Field::RgAlbumGain, ItemKey::ReplayGainAlbumGain, &fields.rg_album_gain),
        (Field::RgAlbumPeak, ItemKey::ReplayGainAlbumPeak, &fields.rg_album_peak),
    ] {
        if has(field) {
            if value.is_empty() {
                tag.remove_key(key);
            } else {
                let _ = tag.insert_text(key, value.clone());
            }
        }
    }
    // The track id and recording id are one MusicBrainz tag (Picard's
    // "MusicBrainz Track Id"); the recording field wins when both are ticked.
    if has(Field::MbTrackId) && !has(Field::MbRecordingId) {
        if fields.mb_track_id.is_empty() {
            tag.remove_key(ItemKey::MusicBrainzRecordingId);
        } else {
            let _ = tag.insert_text(ItemKey::MusicBrainzRecordingId, fields.mb_track_id.clone());
        }
    }
    if has(Field::Bpm) {
        if fields.bpm.is_empty() {
            tag.remove_key(ItemKey::IntegerBpm);
        } else {
            let v = leading_number(&fields.bpm).unwrap_or(0);
            let _ = tag.insert_text(ItemKey::IntegerBpm, v.to_string());
        }
    }
    if has(Field::Compilation) {
        match fields.compilation {
            Some(true) => {
                let _ = tag.insert_text(ItemKey::FlagCompilation, "1".to_string());
            }
            Some(false) => {
                tag.remove_key(ItemKey::FlagCompilation);
            }
            None => {}
        }
    }

    // Keep the file's timestamp unchanged when saving tags (the original's
    // "Don't change file timestamp on saving tags" option, on by default).
    let times = std::fs::metadata(path).ok().and_then(|m| {
        m.accessed()
            .ok()
            .and_then(|a| m.modified().ok().map(|mo| (a, mo)))
    });
    let res = tagged
        .save_to_path(path, write_options())
        .map_err(|e| {
            format!(
                "Error while working with music file:\r\n{e}\r\nFile name: {}",
                path.display()
            )
        });
    let res = res.and_then(|_| match (has(Field::Track), leading_digits(&fields.track)) {        (true, Some(v)) if v.len() > 1 && v.starts_with('0') && tagged.file_type() == FileType::Mpeg => {
            // Keep the leading zero *and* an xx/xx total in the one ID3v2
            // TRCK frame. Writing only the number here was silently
            // undoing Format Track # to xx/xx for every padded track.
            let raw = if has(Field::TrackTotal) {
                match leading_digits(&fields.track_total) {
                    Some(total) => format!("{v}/{total}"),
                    None => v,
                }
            } else {
                v
            };
            write_id3v2_track_text(path, &raw)
        }
        _ => Ok(()),
    });
    let res = res.and_then(|_| {
        if tagged.file_type() == FileType::Mpeg && has(Field::Genre) {
            let values: Vec<String> = fields
                .genre
                .split(';')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
            // An empty genre is handled by the main save; only a real list
            // gets the multi-value layout.
            if !values.is_empty() {
                return write_id3v2_genre_values(path, &values);
            }
        }
        Ok(())
    });
    let user_text = [
        (MB_ALBUM_STATUS_TXXX, &fields.mb_album_status, has(Field::MbAlbumStatus)),
        (MB_RELEASE_TYPE_TXXX, &fields.mb_release_type, has(Field::MbReleaseType)),
        (MB_ALBUM_RELEASE_COUNTRY_TXXX, &fields.mb_album_release_country, has(Field::MbAlbumReleaseCountry)),
    ];
    let res = res.and_then(|_| {
        if tagged.file_type() == FileType::Mpeg && user_text.iter().any(|t| t.2) {
            write_id3v2_user_text(path, &user_text)
        } else {
            Ok(())
        }
    });
    if let Some((a, m)) = times {
        restore_times(path, a, m);
    }
    res
}

fn leading_number(s: &str) -> Option<u32> {
    let digits: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

fn leading_digits(s: &str) -> Option<String> {
    let digits: String = s.trim().chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        Some(digits)
    }
}

#[cfg(unix)]
fn restore_times(path: &Path, atime: std::time::SystemTime, mtime: std::time::SystemTime) {
    use std::fs::FileTimes;
    let times = FileTimes::new().set_accessed(atime).set_modified(mtime);
    if let Ok(f) = std::fs::OpenOptions::new().write(true).open(path) {
        let _ = f.set_times(times);
    }
}

#[cfg(not(unix))]
fn restore_times(_path: &Path, _a: std::time::SystemTime, _m: std::time::SystemTime) {}

/// Remove every tag from the file (Remove Tags).
pub fn remove_tags(path: &Path) -> Result<(), String> {
    if asf::is_asf(path) {
        return asf::clear(path).map_err(|e| format!("Error while working with music file:\r\n{e}"));
    }
    let mut tagged: TaggedFile = Probe::open(path)
        .map_err(|e| e.to_string())?
        .read()
        .map_err(|e| e.to_string())?;
    tagged.clear();
    tagged
        .save_to_path(path, write_options())
        .map_err(|e| format!("Error while working with music file:\r\n{e}"))
}

fn clear_pictures(tag: &mut Tag) {
    while !tag.pictures().is_empty() {
        tag.remove_picture(0);
    }
}

fn mime_of(bytes: &[u8]) -> MimeType {
    match image::guess_format(bytes) {
        Ok(image::ImageFormat::Jpeg) => MimeType::Jpeg,
        Ok(image::ImageFormat::Png) => MimeType::Png,
        Ok(image::ImageFormat::Gif) => MimeType::Gif,
        Ok(image::ImageFormat::Bmp) => MimeType::Bmp,
        Ok(image::ImageFormat::WebP) => MimeType::Unknown("image/webp".into()),
        _ => MimeType::Png,
    }
}

/// Replace the embedded cover art of a file with the given picture bytes.
pub fn set_cover(path: &Path, data: Vec<u8>) -> Result<(), String> {
    if asf::is_asf(path) {
        return Err("Embedded cover art is not supported for WMA files.".into());
    }
    let mime = mime_of(&data);
    let mut tagged: TaggedFile = Probe::open(path)
        .map_err(|e| e.to_string())?
        .read()
        .map_err(|e| e.to_string())?;
    let file_type = tagged.file_type();
    if tagged.primary_tag().is_none() {
        let tag = Tag::new(file_type.primary_tag_type());
        let _ = tagged.insert_tag(tag);
    }
    let tag = match tagged.primary_tag_mut() {
        Some(t) => t,
        None => return Err("no tag to write into".into()),
    };
    clear_pictures(tag);
    let pic = Picture::unchecked(data)
        .pic_type(PictureType::CoverFront)
        .mime_type(mime)
        .build();
    tag.push_picture(pic);
    tagged
        .save_to_path(path, write_options())
        .map_err(|e| e.to_string())
}

/// Remove the embedded cover art from a file.
pub fn remove_cover(path: &Path) -> Result<(), String> {
    if asf::is_asf(path) {
        return Err("Embedded cover art is not supported for WMA files.".into());
    }
    let mut tagged: TaggedFile = Probe::open(path)
        .map_err(|e| e.to_string())?
        .read()
        .map_err(|e| e.to_string())?;
    if let Some(tag) = tagged.primary_tag_mut() {
        clear_pictures(tag);
    }
    tagged
        .save_to_path(path, write_options())
        .map_err(|e| e.to_string())
}

/// A plain sample row for the unit tests below (not shown in the app).
#[cfg(test)]
pub fn sample_file() -> MusicFile {
    let fields = TagFields {
        title: "Northern Lights".into(),
        artist: "Aurora Skyline".into(),
        album: "Polar Drift".into(),
        year: "2024".into(),
        track: "1".into(),
        track_total: "10".into(),
        genre: "Ambient".into(),
        ..TagFields::default()
    };
    MusicFile {
        path: PathBuf::from("Sample/01 - Northern Lights.mp3"),
        name: "01 - Northern Lights.mp3".into(),
        is_dir: false,
        tag_kind: "ID3v2".into(),
        has_cover: false,
        subfolder_count: 0,
        fields,
        duration_secs: 254.0,
        bitrate_kbps: 320,
        sample_rate: 44100,
        channels: 2,
        bit_depth: None,
        size_bytes: 254 * 320 * 128,
        modified_secs: 0,
        is_vbr: false,
        cover: None,
    }
}

#[cfg(test)]
mod track_zero_tests {
    use super::*;

    fn id3v24_with_track(track: &[u8]) -> Vec<u8> {
        let mut body = vec![3u8];
        body.extend_from_slice(track);
        let mut frame = b"TRCK".to_vec();
        frame.extend_from_slice(&[0, 0, 0, body.len() as u8]);
        frame.extend_from_slice(&[0, 0]);
        frame.extend_from_slice(&body);
        let mut out = b"ID3\x04\x00\x00".to_vec();
        out.extend_from_slice(&[0, 0, 0, (frame.len() as u8) & 0x7f]);
        out.extend_from_slice(&frame);
        out
    }

    #[test]
    fn mp3_track_keeps_its_leading_zero() {
        let path = std::env::temp_dir().join("tagrename-track-zero-test.mp3");
        std::fs::write(&path, id3v24_with_track(b"01/12")).unwrap();
        assert_eq!(id3v2_read_extras(&path).unwrap().track.as_deref(), Some("01/12"));
        std::fs::write(&path, id3v24_with_track(b"3")).unwrap();
        assert_eq!(id3v2_read_extras(&path).unwrap().track.as_deref(), Some("3"));
        let _ = std::fs::remove_file(&path);
    }

    fn id3v23_with_text_frame(id: &[u8; 4], text: &[u8]) -> Vec<u8> {
        let mut body = vec![0u8];
        body.extend_from_slice(text);
        body.push(0);
        let mut frame = id.to_vec();
        frame.extend_from_slice(&(body.len() as u32).to_be_bytes());
        frame.extend_from_slice(&[0, 0]);
        frame.extend_from_slice(&body);
        let mut out = b"ID3\x03\x00\x00".to_vec();
        out.extend_from_slice(&[
            0,
            ((frame.len() >> 14) & 0x7f) as u8,
            ((frame.len() >> 7) & 0x7f) as u8,
            (frame.len() & 0x7f) as u8,
        ]);
        out.extend_from_slice(&frame);
        out
    }

    fn id3v23_file_with_frames(frames: Vec<Vec<u8>>) -> Vec<u8> {
        let mut out = b"ID3\x03\x00\x00".to_vec();
        let frames_len: u32 = frames.iter().map(|f| f.len() as u32).sum();
        out.extend_from_slice(&[
            0,
            ((frames_len >> 14) & 0x7f) as u8,
            ((frames_len >> 7) & 0x7f) as u8,
            (frames_len & 0x7f) as u8,
        ]);
        for frame in frames {
            out.extend_from_slice(&frame);
        }
        out
    }

    fn txxx_frame(encoding: u8, desc: &[u8], value: &[u8]) -> Vec<u8> {
        let mut body = vec![encoding];
        body.extend_from_slice(desc);
        // UTF-16 strings end with a two-byte terminator.
        if encoding == 1 || encoding == 2 {
            body.extend_from_slice(&[0, 0]);
        } else {
            body.push(0);
        }
        body.extend_from_slice(value);
        if encoding == 1 || encoding == 2 {
            body.extend_from_slice(&[0, 0]);
        } else {
            body.push(0);
        }
        let mut frame = b"TXXX".to_vec();
        frame.extend_from_slice(&(body.len() as u32).to_be_bytes());
        frame.extend_from_slice(&[0, 0]);
        frame.extend_from_slice(&body);
        frame
    }

    #[test]
    fn mp3_user_text_reads_utf8_utf16_and_utf16be() {
        let path = std::env::temp_dir().join("tagrename-txxx-test.mp3");

        // ISO-8859-1 (encoding 0) and UTF-8 (encoding 3) look the same here.
        std::fs::write(
            &path,
            id3v23_file_with_frames(vec![txxx_frame(0, b"MusicBrainz Album Status", b"Promotion")]),
        )
        .unwrap();
        let extras = id3v2_read_extras(&path).unwrap();
        assert_eq!(
            extras.user_text,
            vec![("MusicBrainz Album Status".to_string(), "Promotion".to_string())]
        );

        // UTF-16 (encoding 1) with a BOM on the description and the value.
        let utf16 = |text: &str| {
            let mut out = vec![0xFF, 0xFE];
            for u in text.encode_utf16() {
                out.extend_from_slice(&u.to_le_bytes());
            }
            out
        };
        std::fs::write(
            &path,
            id3v23_file_with_frames(vec![txxx_frame(
                1,
                &utf16("MusicBrainz Release Type"),
                &utf16("Album"),
            )]),
        )
        .unwrap();
        let extras = id3v2_read_extras(&path).unwrap();
        assert_eq!(
            extras.user_text,
            vec![("MusicBrainz Release Type".to_string(), "Album".to_string())]
        );

        // UTF-16BE (encoding 2), no BOM on either string.
        let utf16be = |text: &str| {
            let mut out = vec![];
            for u in text.encode_utf16() {
                out.extend_from_slice(&u.to_be_bytes());
            }
            out
        };
        std::fs::write(
            &path,
            id3v23_file_with_frames(vec![txxx_frame(
                2,
                &utf16be("SCRIPT"),
                &utf16be("Latn"),
            )]),
        )
        .unwrap();
        let extras = id3v2_read_extras(&path).unwrap();
        assert_eq!(extras.user_text, vec![("SCRIPT".to_string(), "Latn".to_string())]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn read_file_maps_user_text_to_the_musicbrainz_fields() {
        let path = std::env::temp_dir().join("tagrename-mb-txxx-read-test.mp3");
        let mut bytes = id3v23_file_with_frames(vec![
            txxx_frame(3, b"MusicBrainz Album Status", b"Official"),
            txxx_frame(3, b"MusicBrainz Release Type", b"Album"),
            txxx_frame(3, b"SCRIPT", b"Latn"),
        ]);
        for _ in 0..400 {
            bytes.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
            bytes.extend_from_slice(&[0u8; 413]);
        }
        std::fs::write(&path, &bytes).unwrap();

        let fields = read_file(&path).unwrap().fields;
        assert_eq!(fields.mb_album_status, "Official");
        assert_eq!(fields.mb_release_type, "Album");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn mp3_year_reads_full_timestamp_from_tdrc() {
        let path = std::env::temp_dir().join("tagrename-year-tdrc-test.mp3");
        std::fs::write(&path, id3v23_with_text_frame(b"TDRC", b"2003-01-01")).unwrap();
        assert_eq!(id3v2_read_extras(&path).unwrap().year.as_deref(), Some("2003-01-01"));
        std::fs::write(&path, id3v23_with_text_frame(b"TYER", b"1987")).unwrap();
        assert_eq!(id3v2_read_extras(&path).unwrap().year.as_deref(), Some("1987"));
        let _ = std::fs::remove_file(&path);
    }
}

#[cfg(test)]
mod track_save_tests {
    use super::*;

    #[test]
    fn saved_track_keeps_its_leading_zero_in_mp3() {
        let path = std::env::temp_dir().join("tagrename-track-save-test.mp3");
        let mut bytes = b"ID3\x04\x00\x00\x00\x00\x00\x00".to_vec();
        let mut frame = b"TRCK".to_vec();
        frame.extend_from_slice(&[0, 0, 0, 2, 0, 0, 3, b'1']);
        bytes[9] = frame.len() as u8;
        bytes.extend_from_slice(&frame);
        for _ in 0..400 {
            bytes.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
            bytes.extend_from_slice(&[0u8; 413]);
        }
        std::fs::write(&path, &bytes).unwrap();
        let mut fields = read_file(&path).unwrap().fields;
        assert_eq!(fields.track, "1");
        fields.track = "03".into();
        save_fields(&path, &fields, &[Field::Track]).unwrap();
        assert_eq!(read_file(&path).unwrap().fields.track, "03");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn saves_mp3_with_over_1kib_of_padding_after_the_id3_tag() {
        // Files written by MusicBrainz Picard can carry ~1.2 KiB of zero
        // padding between the ID3v2 tag and the first audio frame. lofty's
        // save-time format check only skips its default 1024 junk bytes, so
        // every save on such files failed with "no format could be
        // determined from the provided file". The save must raise that
        // limit (see `write_options`) instead.
        let path = std::env::temp_dir().join("tagrename-junk-after-tag-save-test.mp3");
        let mut bytes = b"ID3\x04\x00\x00\x00\x00\x00\x00".to_vec();
        let mut frame = b"TRCK".to_vec();
        frame.extend_from_slice(&[0, 0, 0, 2, 0, 0, 3, b'1']);
        // The padding is folded into the header's syncsafe tag size.
        let size = frame.len() as u32 + 1211;
        for (index, shift) in [(6, 21), (7, 14), (8, 7), (9, 0)] {
            bytes[index] = ((size >> shift) & 0x7F) as u8;
        }
        bytes.extend_from_slice(&frame);
        bytes.extend_from_slice(&[0u8; 1211]);
        for _ in 0..400 {
            bytes.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
            bytes.extend_from_slice(&[0u8; 413]);
        }
        std::fs::write(&path, &bytes).unwrap();

        let fields = read_file(&path).unwrap().fields;
        assert_eq!(fields.track, "1");
        let mut fields = fields;
        fields.title = "Test Title".into();
        save_fields(&path, &fields, &[Field::Track, Field::Title]).unwrap();
        assert_eq!(read_file(&path).unwrap().fields.title, "Test Title");
        assert_eq!(read_file(&path).unwrap().fields.track, "1");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn clearing_track_total_removes_the_slash_from_mp3() {
        let path = std::env::temp_dir().join("tagrename-track-total-clear-test.mp3");
        let mut bytes = b"ID3\x04\x00\x00\x00\x00\x00\x00".to_vec();
        let mut frame = b"TRCK".to_vec();
        frame.extend_from_slice(&[0, 0, 0, 6, 0, 0, 3, b'0', b'1', b'/', b'1', b'4']);
        bytes[9] = frame.len() as u8;
        bytes.extend_from_slice(&frame);
        for _ in 0..400 {
            bytes.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
            bytes.extend_from_slice(&[0u8; 413]);
        }
        std::fs::write(&path, &bytes).unwrap();

        let mut fields = read_file(&path).unwrap().fields;
        assert_eq!(fields.track, "01");
        assert_eq!(fields.track_total, "14");
        // This is what Tools > Format Track # to 0x now produces for an
        // xx/xx value: track stays "01" and the total is cleared.
        fields.track_total.clear();
        save_fields(&path, &fields, &[Field::Track, Field::TrackTotal]).unwrap();

        assert_eq!(id3v2_read_extras(&path).unwrap().track.as_deref(), Some("01"));
        let after = read_file(&path).unwrap().fields;
        assert_eq!(after.track, "01");
        assert_eq!(after.track_total, "");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn saving_xx_xx_keeps_the_total_in_mp3() {
        let path = std::env::temp_dir().join("tagrename-track-total-save-test.mp3");
        let mut bytes = b"ID3\x04\x00\x00\x00\x00\x00\x00".to_vec();
        let mut frame = b"TRCK".to_vec();
        frame.extend_from_slice(&[0, 0, 0, 2, 0, 0, 3, b'1']);
        bytes[9] = frame.len() as u8;
        bytes.extend_from_slice(&frame);
        for _ in 0..400 {
            bytes.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
            bytes.extend_from_slice(&[0u8; 413]);
        }
        std::fs::write(&path, &bytes).unwrap();

        let mut fields = read_file(&path).unwrap().fields;
        assert_eq!(fields.track, "1");
        // What Tools > Format Track # to xx/xx produces for track 1.
        fields.track = "01".into();
        fields.track_total = "14".into();
        save_fields(&path, &fields, &[Field::Track, Field::TrackTotal]).unwrap();

        assert_eq!(id3v2_read_extras(&path).unwrap().track.as_deref(), Some("01/14"));
        let after = read_file(&path).unwrap().fields;
        assert_eq!(after.track, "01");
        assert_eq!(after.track_total, "14");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn musicbrainz_fields_round_trip_in_mp3() {
        let path = std::env::temp_dir().join("tagrename-musicbrainz-test.mp3");
        let mut bytes = b"ID3\x04\x00\x00\x00\x00\x00\x00".to_vec();
        let mut frame = b"TRCK".to_vec();
        frame.extend_from_slice(&[0, 0, 0, 2, 0, 0, 3, b'1']);
        bytes[9] = frame.len() as u8;
        bytes.extend_from_slice(&frame);
        for _ in 0..400 {
            bytes.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
            bytes.extend_from_slice(&[0u8; 413]);
        }
        std::fs::write(&path, &bytes).unwrap();
        let fields = TagFields {
            mb_album_type: "album".into(),
            mb_album_artist_id: "aa-1".into(),
            mb_album_id: "rel-1".into(),
            mb_album_status: "official".into(),
            mb_artist_id: "art-1".into(),
            mb_recording_id: "rec-1".into(),
            mb_release_group_id: "grp-1".into(),
            mb_release_track_id: "trk-1".into(),
            mb_release_type: "album".into(),
            mb_album_release_country: "GB".into(),
            mb_work_id: "work-1".into(),
            ..TagFields::default()
        };
        let checked = [
            Field::MbAlbumType,
            Field::MbAlbumArtistId,
            Field::MbAlbumId,
            Field::MbAlbumStatus,
            Field::MbArtistId,
            Field::MbRecordingId,
            Field::MbReleaseGroupId,
            Field::MbReleaseTrackId,
            Field::MbReleaseType,
            Field::MbAlbumReleaseCountry,
            Field::MbWorkId,
        ];
        save_fields(&path, &fields, &checked).unwrap();
        let back = read_file(&path).unwrap().fields;
        assert_eq!(back.mb_album_type, "album");
        assert_eq!(back.mb_album_artist_id, "aa-1");
        assert_eq!(back.mb_album_id, "rel-1");
        assert_eq!(back.mb_album_status, "official");
        assert_eq!(back.mb_artist_id, "art-1");
        assert_eq!(back.mb_recording_id, "rec-1");
        assert_eq!(back.mb_track_id, "rec-1");
        assert_eq!(back.mb_release_group_id, "grp-1");
        assert_eq!(back.mb_release_track_id, "trk-1");
        assert_eq!(back.mb_release_type, "album");
        assert_eq!(back.mb_album_release_country, "GB");
        assert_eq!(back.mb_work_id, "work-1");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn clearing_common_fields_writes_blanks() {
        let path = std::env::temp_dir().join("tagrename-clear-fields-test.mp3");
        let mut bytes = b"ID3\x04\x00\x00\x00\x00\x00\x00".to_vec();
        for _ in 0..400 {
            bytes.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
            bytes.extend_from_slice(&[0u8; 413]);
        }
        std::fs::write(&path, &bytes).unwrap();

        let checked = [
            Field::Title,
            Field::Artist,
            Field::Album,
            Field::Year,
            Field::Genre,
            Field::Comment,
            Field::Track,
            Field::TrackTotal,
            Field::Disc,
            Field::DiscTotal,
        ];
        let mut fields = TagFields {
            title: "Title".into(),
            artist: "Artist".into(),
            album: "Album".into(),
            year: "2024".into(),
            genre: "Genre".into(),
            comment: "Comment".into(),
            track: "3".into(),
            track_total: "12".into(),
            disc: "1".into(),
            disc_total: "2".into(),
            ..TagFields::default()
        };
        save_fields(&path, &fields, &checked).unwrap();
        let back = read_file(&path).unwrap().fields;
        assert_eq!(back.title, "Title");
        assert_eq!(back.year, "2024");
        assert_eq!(back.disc, "1");

        for f in checked {
            fields.set(f, "");
        }
        save_fields(&path, &fields, &checked).unwrap();
        let back = read_file(&path).unwrap().fields;
        assert_eq!(back.title, "", "title");
        assert_eq!(back.artist, "", "artist");
        assert_eq!(back.album, "", "album");
        assert_eq!(back.year, "", "year");
        assert_eq!(back.genre, "", "genre");
        assert_eq!(back.comment, "", "comment");
        assert_eq!(back.track, "", "track");
        assert_eq!(back.track_total, "", "track total");
        assert_eq!(back.disc, "", "disc");
        assert_eq!(back.disc_total, "", "disc total");
        let _ = std::fs::remove_file(&path);
    }
}

#[cfg(test)]
mod asf_tests {
    use super::*;

    #[test]
    fn wma_files_are_read_and_tags_round_trip() {
        let dir = std::env::temp_dir().join(format!("tagrename-wma-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("roundtrip.wma");
        std::fs::write(&path, crate::asf::fixture()).unwrap();

        let file = read_file(&path).unwrap();
        assert_eq!(file.tag_kind, "WMA");
        assert_eq!(file.fields.title, "Original Title");
        assert_eq!(file.fields.artist, "Original Artist");
        assert_eq!(file.fields.album, "Test Album");
        assert_eq!(file.fields.year, "2024");
        assert_eq!(file.fields.track, "3");
        assert_eq!(file.fields.track_total, "12");
        assert_eq!(file.duration_secs, 120.0);
        assert_eq!(file.bitrate_kbps, 192);
        assert_eq!(file.sample_rate, 44_100);
        assert_eq!(file.channels, 2);

        let mut fields = file.fields.clone();
        fields.title = "Changed Title".into();
        fields.artist = "Changed Artist".into();
        fields.album.clear();
        save_fields(
            &path,
            &fields,
            &[Field::Title, Field::Artist, Field::Album],
        )
        .unwrap();

        let back = read_file(&path).unwrap();
        assert_eq!(back.fields.title, "Changed Title");
        assert_eq!(back.fields.artist, "Changed Artist");
        assert_eq!(back.fields.album, "");
        assert_eq!(back.duration_secs, 120.0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod real_file_repro {
    use super::*;

    // Manual reproduction harness: run with
    //   TAGRENAME_REPRO_FILE=<path> TAGRENAME_REPRO_GENRE=<genre> cargo test real_file_repro -- --nocapture
    #[test]
    fn repro_save_genre() {
        let path = match std::env::var("TAGRENAME_REPRO_FILE") {
            Ok(p) => PathBuf::from(p),
            Err(_) => return,
        };
        let genre = std::env::var("TAGRENAME_REPRO_GENRE").unwrap_or_default();
        let mut fields = read_file(&path).unwrap().fields;
        println!("BEFORE: genre={:?} tag_kind={:?}", fields.genre, "mp3");
        fields.genre = genre.clone();
        save_fields(&path, &fields, &[Field::Genre]).unwrap();
        let after = read_file(&path).unwrap().fields;
        println!("AFTER: genre={:?}", after.genre);
        assert_eq!(after.genre, genre);
    }
}

#[cfg(test)]
mod real_file_probe {
    use super::*;
    #[test]
    fn probe_pool_file_read_only() {
        let Some(p) = std::env::var_os("TAGRENAME_PROBE_FILE") else { return };
        let path = PathBuf::from(p);
        match read_file_opts(&path, true) {
            Some(f) => println!("PROBE OK: genre={:?} title={:?} has_cover={} kind={}", f.fields.genre, f.fields.title, f.has_cover, f.tag_kind),
            None => println!("PROBE FAILED: read_file returned None"),
        }
    }
}

#[cfg(test)]
mod multi_value_genre_tests {
    use super::*;

    fn syncsafe(n: u32) -> [u8; 4] {
        [(n >> 21) as u8, ((n >> 14) & 0x7f) as u8, ((n >> 7) & 0x7f) as u8, (n & 0x7f) as u8]
    }

    /// An ID3v2.4 file whose TCON holds two null-separated values, the
    /// layout Lidarr writes and the genre browsers want.
    fn mp3_with_multivalue_genre() -> Vec<u8> {
        let mut body = vec![0x03u8];
        body.extend_from_slice(b"Alpha\x00Beta\x00");
        let mut frames = b"TCON".to_vec();
        frames.extend_from_slice(&syncsafe(body.len() as u32));
        frames.extend_from_slice(&[0, 0]);
        frames.extend_from_slice(&body);
        let mut out = b"ID3\x04\x00\x00".to_vec();
        out.extend_from_slice(&syncsafe(frames.len() as u32));
        out.extend_from_slice(&frames);
        for _ in 0..400 {
            out.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
            out.extend_from_slice(&[0u8; 413]);
        }
        out
    }

    #[test]
    fn read_file_joins_multivalue_genres() {
        let path = std::env::temp_dir().join("tagrename-mv-genre-read-test.mp3");
        std::fs::write(&path, mp3_with_multivalue_genre()).unwrap();
        let fields = read_file(&path).unwrap().fields;
        assert_eq!(fields.genre, "Alpha;Beta", "both values must surface");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn save_writes_multivalue_genre_frame() {
        let path = std::env::temp_dir().join("tagrename-mv-genre-write-test.mp3");
        std::fs::write(&path, mp3_with_multivalue_genre()).unwrap();
        let mut fields = read_file(&path).unwrap().fields;
        fields.genre = "Gamma;Delta".into();
        fields.title = "Retagged".into();
        save_fields(&path, &fields, &[Field::Genre, Field::Title]).unwrap();

        // The frame body must now hold the null-separated values.
        let data = std::fs::read(&path).unwrap();
        let tcon = data.windows(4).position(|w| w == b"TCON").unwrap();
        let enc = data[tcon + 10];
        assert_eq!(enc, 3, "UTF-8 encoding");
        let body = &data[tcon + 11..tcon + 17];
        assert_eq!(body, b"Gamma\x00");

        // And the reader joins them back.
        let fields = read_file(&path).unwrap().fields;
        assert_eq!(fields.genre, "Gamma;Delta");
        let _ = std::fs::remove_file(&path);
    }
}

#[cfg(test)]
mod tcon_debug {
    use super::*;

    #[test]
    fn debug_tcon_values_utf16() {
        // The exact TCON body from the UR file (UTF-16LE with BOM,
        // trailing space, frame size 17).
        let body: Vec<u8> = vec![
            0x01, 0xff, 0xfe, 0x54, 0x00, 0x65, 0x00, 0x63, 0x00, 0x68, 0x00,
            0x6e, 0x00, 0x6f, 0x00, 0x20, 0x00,
        ];
        let values = id3v2_text_values(&body);
        println!("VALUES: {:?}", values);
        assert_eq!(values, vec!["Techno ".to_string()]);
    }

    #[test]
    fn debug_tcon_values_multi_utf16() {
        // Two UTF-16 values in one frame: "Techno" and "House".
        let body: Vec<u8> = vec![
            0x01, 0xff, 0xfe, 0x54, 0x00, 0x65, 0x00, 0x63, 0x00, 0x68, 0x00,
            0x6e, 0x00, 0x6f, 0x00, 0x00, 0x00, 0x48, 0x00, 0x6f, 0x00, 0x75,
            0x00, 0x73, 0x00, 0x65, 0x00, 0x00, 0x00,
        ];
        let values = id3v2_text_values(&body);
        println!("VALUES: {:?}", values);
        assert_eq!(values, vec!["Techno".to_string(), "House".to_string()]);
    }

    #[test]
    fn debug_tcon_values_trailing_space_utf16() {
        // UTF-16 value with a trailing space before the terminator: the
        // byte stream o(6f 00) space(20 00) terminator(00 00) must not
        // truncate the value at the o's low byte. The space belongs to
        // the value; only the zero unit terminates it.
        let body: Vec<u8> = vec![
            0x01, 0xff, 0xfe, 0x54, 0x00, 0x65, 0x00, 0x63, 0x00, 0x68, 0x00,
            0x6e, 0x00, 0x6f, 0x00, 0x20, 0x00, 0x00, 0x00,
        ];
        let values = id3v2_text_values(&body);
        println!("VALUES: {:?}", values);
        assert_eq!(values, vec!["Techno ".to_string()]);
    }
}

#[cfg(test)]
mod subfolder_count_tests {
    use super::*;

    #[test]
    fn folder_row_counts_direct_subfolders() {
        let root = std::env::temp_dir().join("tagrename-subfolder-count-test");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("Album A")).unwrap();
        std::fs::create_dir_all(root.join("Album B")).unwrap();
        std::fs::create_dir_all(root.join("Album C").join("nested")).unwrap();
        std::fs::write(root.join("loose.wav"), silent_wav_for_test(1)).unwrap();
        let row = read_folder_row(&root).unwrap();
        assert_eq!(row.subfolder_count, 3, "direct subfolders only (Album C's nested child is not direct)");
        let _ = std::fs::remove_dir_all(&root);
    }

    fn silent_wav_for_test(secs: u32) -> Vec<u8> {
        let samples = 44_100 * secs;
        let data_len = samples * 2;
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + data_len).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&44_100u32.to_le_bytes());
        out.extend_from_slice(&88_200u32.to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        out.resize(out.len() + data_len as usize, 0);
        out
    }
}

#[cfg(test)]
mod scan_repro {
    use super::*;

    // TAGRENAME_SCAN_TEST=<library root> cargo test scan_repro_sub -- --nocapture
    // (runs the checkbox flow's folder scan over the real library)
    #[test]
    fn scan_repro_sub() {
        let Some(root) = std::env::var_os("TAGRENAME_SCAN_TEST") else { return };
        let root = PathBuf::from(root);
        let start = std::time::Instant::now();
        let result = std::panic::catch_unwind(|| {
            let (tx, rx) = std::sync::mpsc::channel();
            let rows = crate::ui::scan_folder_rows_pub(&root, true, &tx);
            println!("sub rows: {}", rows.0.len());
        });
        println!("scan finished in {:?} (ok={})", start.elapsed(), result.is_ok());
    }
}

#[cfg(test)]
mod folder_aggregate_tests {
    use super::*;

    fn wav(secs: u32) -> Vec<u8> {
        let samples = 44_100 * secs;
        let data_len = samples * 2;
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + data_len).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&44_100u32.to_le_bytes());
        out.extend_from_slice(&88_200u32.to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        out.resize(out.len() + data_len as usize, 0);
        out
    }

    fn syncsafe(n: u32) -> [u8; 4] {
        [(n >> 21) as u8, ((n >> 14) & 0x7f) as u8, ((n >> 7) & 0x7f) as u8, (n & 0x7f) as u8]
    }

    fn tcon_frame(genre: &str) -> Vec<u8> {
        let mut body = vec![0x03u8];
        body.extend_from_slice(genre.as_bytes());
        let mut frame = b"TCON".to_vec();
        frame.extend_from_slice(&syncsafe(body.len() as u32));
        frame.extend_from_slice(&[0, 0]);
        frame.extend_from_slice(&body);
        frame
    }

    fn make_tree(tag: &str, genres: &[&str]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("tagrename-folder-aggregate-{}", tag));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        for (i, genre) in genres.iter().enumerate() {
            let name = format!("{} - Track {}.mp3", i + 1, i + 1);
            let path = root.join(name);
            let mut frames = tcon_frame(genre);
            let tbody = vec![0x03u8];
            frames.extend_from_slice(b"TRCK");
            frames.extend_from_slice(&syncsafe(tbody.len() as u32));
            frames.extend_from_slice(&[0, 0]);
            frames.extend_from_slice(&tbody);
            let mut bytes = b"ID3\x04\x00\x00".to_vec();
            bytes.extend_from_slice(&syncsafe(frames.len() as u32));
            bytes.extend_from_slice(&frames);
            for _ in 0..400 {
                bytes.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
                bytes.extend_from_slice(&[0u8; 413]);
            }
            std::fs::write(&path, bytes).unwrap();
        }
        root
    }

    #[test]
    fn folder_row_shows_genre_only_when_all_tracks_agree() {
        let root = make_tree("uniform", &["Techno", "Techno", "Techno"]);
        let row = read_folder_row(&root).unwrap();
        assert_eq!(row.fields.genre, "Techno", "uniform genres show at the folder level");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn folder_row_blanks_genre_when_tracks_differ() {
        let root = make_tree("differing", &["Techno", "House", "Techno"]);
        let row = read_folder_row(&root).unwrap();
        assert_eq!(row.fields.genre, "", "differing genres leave the field blank");
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod expand_repro {
    use super::*;

    // TAGRENAME_EXPAND_TEST=<library root> cargo test expand_repro -- --nocapture
    // Runs the checkbox-flow load, then expands and re-expands the folder
    // with the most subfolders, catching panics with a backtrace.
    #[test]
    fn expand_repro() {
        let Some(root) = std::env::var_os("TAGRENAME_EXPAND_TEST") else { return };
        let root = PathBuf::from(root);
        let result = std::panic::catch_unwind(|| {
            let (tx, rx) = std::sync::mpsc::channel();
            let rows = crate::ui::scan_folder_rows_pub(&root, true, &tx);
            println!("rows: {}", rows.0.len());
            rows
        });
        let rows = match result {
            Ok(r) => r,
            Err(e) => { println!("SCAN PANIC: {:?}", e); return; }
        };
        // the folder with the most subfolders
        let biggest = rows.0.iter().filter(|r| r.is_dir).max_by_key(|r| r.subfolder_count);
        let Some(biggest) = biggest else { println!("no folder rows"); return; };
        println!("expanding {:?} ({} subfolders)", biggest.name, biggest.subfolder_count);
        let result = std::panic::catch_unwind(|| {
            let children = crate::ui::read_child_rows_pub(&biggest.path);
            println!("child rows: {}", children.len());
            let folder_row = crate::data::aggregate_folder_row(&biggest.path, &children);
            println!("aggregate ok: {:?}", folder_row.as_ref().map(|r| &r.fields.genre));
        });
        if let Err(e) = result {
            println!("EXPAND PANIC: {:?}", e);
            return;
        }
        // Exercise collapse/re-expand cycles like double-clicking folders.
        for cycle in 0..3 {
            let action = if cycle % 2 == 0 { "collapse" } else { "expand" };
            println!("cycle {}: {}", cycle, action);
            let result = std::panic::catch_unwind(|| {
                let children = crate::ui::read_child_rows_pub(&biggest.path);
                let folder_row = crate::data::aggregate_folder_row(&biggest.path, &children);
                println!("  cycle ok: {} child rows, genre={:?}", children.len(), folder_row.as_ref().map(|r| &r.fields.genre));
            });
            if let Err(e) = result {
                println!("CYCLE PANIC: {:?}", e);
                return;
            }
        }
        println!("cycles complete without panic");
    }
}

#[cfg(test)]
mod genre_format_probe {
    use super::*;

    // TAGRENAME_GENRE_PROBE=<dir with t.flac and t.mp3> cargo test genre_format_probe -- --nocapture
    #[test]
    fn probe() {
        let Some(dir) = std::env::var_os("TAGRENAME_GENRE_PROBE") else { return };
        for name in ["t.flac", "t.mp3", "t.m4a"] {
            let p = PathBuf::from(&dir).join(name);
            if !p.exists() { continue; }
            let mut fields = read_file(&p).unwrap().fields;
            fields.set(Field::Genre, "Synth Pop;Dream Pop;Downtempo");
            save_fields(&p, &fields, &[Field::Genre]).unwrap();
        }
    }
}

#[cfg(test)]
mod genre_read_probe {
    use super::*;
    // TAGRENAME_GENRE_READ_PROBE=<flac path> cargo test genre_read_probe -- --nocapture
    #[test]
    fn probe() {
        let Some(p) = std::env::var_os("TAGRENAME_GENRE_READ_PROBE") else { return };
        let f = read_file(&PathBuf::from(p)).unwrap();
        println!("APP READS GENRE AS: {:?}", f.fields.genre);
    }
}
