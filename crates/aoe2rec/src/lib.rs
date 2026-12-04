pub mod actions;
pub mod header;
pub mod minimal;
mod primitives;
pub mod summary;

pub use primitives::{
    Bool, Bool32, DeString, LenPrefixedString, LenString, LenString16, LengthPrefix, MyNullString,
};

use binrw::helpers::until_eof;
use binrw::io::{BufReader, Cursor, SeekFrom, TakeSeekExt};
use binrw::{args, binrw, BinReaderExt, BinResult, BinWriterExt};
use chrono::{DateTime, Utc};
use header::{decompress, RecHeader};
use serde::Serialize;
use std::error::Error;
use std::fs::File;
use summary::GameTeam;

use crate::header::Player;

/// Controls how the parser handles unsupported action payloads.
#[derive(Clone, Copy, Debug, Default)]
pub struct ParseOptions {
    /// Recover the raw payload of a length-delimited action the parser cannot decode.
    /// Disabled by default so missing support produces a parse error.
    pub keep_unknown_actions: bool,
}

#[binrw]
#[derive(Serialize)]
#[br(import { options: ParseOptions = ParseOptions::default() })]
pub struct Savegame {
    #[br(parse_with = until_eof, args { options })]
    pub chapters: Vec<Chapter>,
}

impl Savegame {
    pub fn header(&self) -> Option<&RecHeader> {
        if self.chapters.is_empty() {
            None
        } else {
            Some(&self.chapters[0].zheader)
        }
    }

    pub fn operations(&self) -> impl Iterator<Item = &Operation> {
        self.chapters.iter().flat_map(|c| c.operations.iter())
    }
    pub fn played_at(&self) -> DateTime<Utc> {
        DateTime::from_timestamp_secs(self.header().unwrap().timestamp.into()).unwrap()
    }

    pub fn is_restored(&self) -> bool {
        self.world_time() > 0
    }

    pub fn world_time(&self) -> u32 {
        self.header().unwrap().replay.world_time
    }

    pub fn players(&self) -> &Vec<Player> {
        self.header().unwrap().players()
    }
}

fn chapter_size(current_offset: u64, next_offset: u64) -> u64 {
    if next_offset == 0 {
        return u32::MAX as u64;
    }
    next_offset.saturating_sub(current_offset)
}

#[binrw]
#[derive(Serialize)]
#[br(stream = s, import { options: ParseOptions = ParseOptions::default() })]
pub struct Chapter {
    pub header_end: u32,
    #[br(calc=<u64>::from(header_end) - s.stream_position().unwrap())]
    header_len: u64,
    pub next_chapter_address: u32,
    // #[br(if(next_chapter_address >0), parse_with=binrw::FilePtr32::parse, ski)]
    // pub next_chapter: Option<Box<Savegame>>,
    #[br(count = header_len - 4, map = decompress)]
    pub zheader: RecHeader,
    #[br(temp, try_calc= s.stream_position())]
    #[bw(ignore)]
    current_address: u64,
    #[br(map_stream = |r| r.take_seek(chapter_size(current_address, next_chapter_address as u64)))]
    #[br(parse_with = until_eof, args { major: zheader.version_major, options })]
    pub operations: Vec<Operation>,
}

#[binrw]
#[br(stream = s)]
#[derive(Serialize, Debug)]
pub struct ChapterData {
    chapter_end: u32,
    chapter_address: u32,
    #[br(calc=s.stream_position().unwrap())]
    current_position: u64,
    #[br(count = (chapter_end as u64) - current_position)]
    chapter_data: Vec<u8>,
}

#[binrw]
#[derive(Serialize, Debug)]
#[br(import { major: u16, options: ParseOptions = ParseOptions::default() })]
#[allow(clippy::large_enum_variant)]
pub enum Operation {
    #[br(magic = 1u32)]
    Action {
        #[br(assert(length > 0, "action is missing its ID"))]
        length: u32,
        #[br(pad_size_to = length, map_stream = |reader| reader.take_seek(length.into()), args { length, major, options })]
        action_data: actions::ActionData,
        world_time: u32,
    },
    #[br(magic = 2u32)]
    Sync {
        time_increment: u32,
        #[br(restore_position)]
        next: u32,
        #[br(if (next == 0))]
        checksum: Option<SyncChecksum>,
    },
    #[br(magic = 3u32)]
    Viewlock { x: f32, y: f32, player_id: u32 },
    #[br(magic = 4u32)]
    Chat { padding: [u8; 4], text: LenString },
    #[br(magic = 5u32)]
    Pregame {
        checksum_interval: u32,
        multiplayer: Bool32,
        rec_owner: u32,
        reveal_map: Bool32,
        use_sequence_numbers: Bool32,
        number_of_chapters: u32,
        aok_or_de: Bool32,
    },
    #[br(magic = 6u32)]
    PostGame {
        #[br(seek_before = SeekFrom::End(-12))]
        version: u32,
        #[br(seek_before = SeekFrom::Current(-8))]
        num_blocks: u32,
        #[br(count = num_blocks, seek_before = SeekFrom::Current(-8), restore_position)]
        blocks: Vec<PostGameBlock>,
        version_repeat: u32,
        #[br(magic = b"\xce\xa4\x59\xb1\x05\xdb\x7b\x43")]
        end_bit: (),
    },
}

#[binrw]
#[derive(Serialize, Debug)]
pub enum PostGameBlock {
    #[br(magic = 1u32)]
    WorldTime {
        #[br(seek_before=SeekFrom::Current(-8))]
        length: u32,
        #[br(seek_before=SeekFrom::Current(-(length as i64) - 4))]
        world_time: u32,
    },
    #[br(magic = 2u32)]
    Leaderboards {
        #[br(seek_before = SeekFrom::Current(-8))]
        length: u32,
        #[br(seek_before = SeekFrom::Current(-(length as i64) - 4))]
        num_leaderboards: u32,
        #[br(count = num_leaderboards)]
        leaderboards: Vec<Leaderboard>,
        #[br(seek_before = SeekFrom::Current(-(length as i64) - 4))]
        realignment_field: (),
    },
}

#[binrw]
#[derive(Serialize, Debug)]
pub struct Leaderboard {
    pub id: u32,
    pub unknown1: u16,
    pub num_players: u32,
    #[br(count = num_players)]
    pub players: Vec<LeaderboardPlayer>,
}

#[binrw]
#[derive(Serialize, Debug)]
pub struct LeaderboardPlayer {
    pub player_number: i32,
    pub rank: i32,
    pub elo: i32,
}

#[binrw]
#[derive(Serialize, Debug)]
pub struct SyncChecksum {
    pub unknown1: [u8; 8],
    pub sync: u32,
    pub unknown2: [u8; 4],
    pub sequence: u32,
    #[serde(skip_serializing)]
    #[br(if (sequence > 0))]
    pub unknown3: Option<[u8; 332]>,
    pub unknown4: [u8; 8],
}

#[binrw]
#[derive(Serialize)]
#[br(repr = u32)]
#[bw(repr = u32)]
pub enum OperationType {
    Action = 1,
    Sync,
    Viewlock,
    Chat,
}

#[binrw]
#[derive(Serialize)]
pub struct SyncOperation {}

impl Savegame {
    pub fn from_reader<R: std::io::Read + std::io::Seek>(
        reader: R,
    ) -> Result<Savegame, Box<dyn Error>> {
        Self::from_reader_with_options(reader, ParseOptions::default())
    }

    pub fn from_reader_with_options<R: std::io::Read + std::io::Seek>(
        mut reader: R,
        options: ParseOptions,
    ) -> Result<Savegame, Box<dyn Error>> {
        Ok(reader.read_le_args::<Savegame>(args! { options })?)
    }

    pub fn from_slice(data: &[u8]) -> Result<Savegame, Box<dyn Error>> {
        Self::from_reader(Cursor::new(data))
    }

    pub fn from_slice_with_options(
        data: &[u8],
        options: ParseOptions,
    ) -> Result<Savegame, Box<dyn Error>> {
        Self::from_reader_with_options(Cursor::new(data), options)
    }

    pub fn from_bytes(data: bytes::Bytes) -> Result<Savegame, Box<dyn Error>> {
        Self::from_slice(&data)
    }

    pub fn from_bytes_with_options(
        data: bytes::Bytes,
        options: ParseOptions,
    ) -> Result<Savegame, Box<dyn Error>> {
        Self::from_slice_with_options(&data, options)
    }

    pub fn from_file(path: &std::path::Path) -> Result<Savegame, Box<dyn Error>> {
        Self::from_reader(BufReader::new(File::open(path)?))
    }

    pub fn from_file_with_options(
        path: &std::path::Path,
        options: ParseOptions,
    ) -> Result<Savegame, Box<dyn Error>> {
        Self::from_reader_with_options(BufReader::new(File::open(path)?), options)
    }

    pub fn get_duration(&self) -> u32 {
        self.operations().fold(
            self.chapters[0].zheader.replay.world_time,
            |duration, operation| match operation {
                Operation::Sync { time_increment, .. } => duration + time_increment,
                _ => duration,
            },
        )
    }

    pub fn get_resignations(&self) -> Vec<u8> {
        self.chapters
            .iter()
            .flat_map(|chapter| {
                chapter.operations.iter().map(|operation| match operation {
                    Operation::Action {
                        action_data: actions::ActionData::Resign { player_id, .. },
                        ..
                    } => *player_id,
                    _ => 100,
                })
            })
            .filter(|player_id| *player_id < 100)
            .collect()
    }

    pub fn get_summary(&self) -> summary::SavegameSummary<'_> {
        summary::SavegameSummary {
            header: summary::SummaryHeader {
                game: &self.chapters[0].zheader.game,
                version_minor: self.chapters[0].zheader.version_minor,
                version_major: self.chapters[0].zheader.version_major,
                build: self.chapters[0].zheader.build,
                timestamp: self.chapters[0].zheader.timestamp,
                game_settings: &self.chapters[0].zheader.game_settings,
                replay: &self.chapters[0].zheader.replay,
            },
            duration: self.get_duration(),
            resignations: self.get_resignations(),
            teams: GameTeam::from_savegame(self),
        }
    }
}

#[binrw::parser(reader, endian)]
fn read_strings_of_length() -> BinResult<Vec<DeString>> {
    let mut strings: Vec<DeString> = Vec::new();
    loop {
        let crc: u32 = reader.read_type(endian)?;
        if crc > 0 && crc < 255 {
            break;
        }
        let string: DeString = reader.read_type(endian)?;
        strings.push(string);
    }
    Ok(strings)
}

#[binrw::writer(writer, endian)]
fn write_len_and_string(strings: &Vec<DeString>) -> BinResult<()> {
    for string in strings {
        writer.write_type(&string, endian)?;
    }
    writer.write_type(&0u32, endian)?;
    Ok(())
}
