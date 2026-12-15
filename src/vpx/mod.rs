//! Library for reading and writing [Visual Pinball](https://github.com/vpinball/vpinball/) `vpx` files and working with exploded vpx directories.
//!
//! # Example
//!
//! ```no_run
//! use std::io;
//! use std::path::PathBuf;
//! use vpin::vpx::{read, version};
//!
//! let path = PathBuf::from("testdata/completely_blank_table_10_7_4.vpx");
//! let vpx = read(&path).unwrap();
//! println!("version: {}", vpx.version);
//! println!("table name: {}", vpx.info.table_name.unwrap_or("unknown".to_string()));
//! ```
//!

use std::fs::OpenOptions;
use std::io::{self, Error, Read, Seek, Write};
use std::path::MAIN_SEPARATOR_STR;
use std::{
    fs::File,
    path::{Path, PathBuf},
};

use crate::vpx::biff::BiffReader;
use cfb::CompoundFile;
use log::{debug, info, warn};
use md2::{Digest, Md2};
use tracing::{info_span, instrument};

use crate::vpx::tableinfo::read_tableinfo;
use tableinfo::{TableInfo, write_tableinfo};
use version::Version;

use self::biff::{BiffError, BiffRead, BiffWrite, BiffWriter};
use self::collection::Collection;
use self::custominfotags::CustomInfoTags;
use self::gamedata::GameData;
use self::gameitem::GameItemEnum;
use self::image::ImageData;
use self::pinbinary::PinBinary;
use self::sound::SoundData;
use self::version::{read_version, write_version};

/// Internal BIFF record reading and writing
pub mod audit;
pub(crate) mod biff;
/// Collections: named groups of game items that share event handling.
pub mod collection;
/// The RGBA color value used by materials, lights and other items.
pub mod color;
pub(crate) mod compat;
/// The custom info tag names stored in the `GameStg/CustomInfoTags` stream.
pub mod custominfotags;
pub mod diff;
pub mod expanded;
pub mod fix;
pub mod gamedata;
/// The game items (walls, ramps, flippers, lights, ...) that make up a
/// table, one submodule per item type.
pub mod gameitem;
/// Images embedded in a table, either as encoded files or as raw bitmaps.
pub mod image;
pub mod images;
/// Deprecated re-exports of the JSON conversions, which now live next to
/// the types they convert.
pub mod jsonmodel;
pub(crate) mod le;
pub mod math;
/// Value types shared across the format: vertices and strings that
/// remember their original encoding.
pub mod model;
/// Files embedded in a table unchanged: the fonts and the original file of
/// every image.
pub mod pinbinary;
/// Sounds embedded in a table and their playback settings.
pub mod sound;
/// The table metadata (name, author, rules, screenshot, ...) stored in
/// the `TableInfo` storage.
pub mod tableinfo;
pub(crate) mod ttf;
pub mod units;
/// The file format version stored in the `GameStg/Version` stream.
pub mod version;

pub(crate) mod utf16;

/// Materials and physics materials, stored as part of the game data.
pub mod material;

/// Render probes (reflection and refraction planes), stored as part of
/// the game data.
pub mod renderprobe;

pub(crate) mod json;

// we have to make this public for the integration tests
/// Exporting table geometry to OBJ and glTF/GLB files.
pub mod export;

pub(crate) mod gltf;
#[cfg(any(feature = "wasm", test))]
pub(crate) mod gltf_mesh;
pub mod lzw;
pub mod mesh;
pub(crate) mod obj;
#[cfg(test)]
pub(crate) mod test_support;
pub(crate) mod wav;

/// In-memory representation of a VPX file
///
/// *We guarantee an exact copy when reading and writing this. Exact as in the same structure and data, the underlying compound file will be a bit different on the binary level.*
///
/// # Example
///
/// ```no_run
/// use std::io;
/// use std::path::PathBuf;
/// use vpin::vpx::{read, version};
///
/// let path = PathBuf::from("testdata/completely_blank_table_10_7_4.vpx");
/// let vpx = read(&path).unwrap();
/// println!("version: {}", vpx.version);
/// println!("table name: {}", vpx.info.table_name.unwrap_or("unknown".to_string()));
/// ```

#[derive(Debug, PartialEq, Default)]
pub struct VPX {
    /// This is mainly here to have an ordering for custom info tags
    pub custominfotags: CustomInfoTags, // this is a bit redundant
    /// Table metadata, read from the streams in the `TableInfo` storage.
    pub info: TableInfo,
    /// File format version, read from the `GameStg/Version` stream.
    pub version: Version,
    /// Table settings, materials, render probes and the script, read from
    /// the `GameStg/GameData` stream.
    pub gamedata: GameData,
    /// Game items in file order, read from the `GameStg/GameItemN` streams.
    pub gameitems: Vec<GameItemEnum>,
    /// Images in file order, read from the `GameStg/ImageN` streams.
    pub images: Vec<ImageData>,
    /// Sounds in file order, read from the `GameStg/SoundN` streams.
    pub sounds: Vec<SoundData>,
    /// Fonts in file order, read from the `GameStg/FontN` streams.
    pub fonts: Vec<PinBinary>,
    /// Collections in file order, read from the `GameStg/CollectionN`
    /// streams.
    pub collections: Vec<Collection>,
}

/// Outcome of [`VPX::add_or_replace_image`].
pub enum AddImageResult {
    /// No image with that name existed; the image was appended.
    Added,
    /// An image with the same name (compared ignoring ASCII case) existed and
    /// was overwritten. The boxed value is the image that was replaced.
    Replaced(Box<ImageData>),
}

impl VPX {
    /// Appends a game item and updates the game item count in the game data.
    pub fn add_game_item(&mut self, item: GameItemEnum) -> &Self {
        self.gameitems.push(item);
        self.gamedata.gameitems_size = self.gameitems.len() as u32;
        self
    }

    /// Replaces the table script stored in the game data.
    pub fn set_script(&mut self, script: String) -> &Self {
        self.gamedata.set_code(script);
        self
    }

    /// Adds an image, or replaces the existing image with the same name.
    ///
    /// Names are compared ignoring ASCII case, as vpinball does. The image
    /// count in the game data is updated when an image is added.
    pub fn add_or_replace_image(&mut self, image: ImageData) -> AddImageResult {
        // make sure there is a unique name
        let existing_pos = self
            .images
            .iter()
            .position(|i| i.name.eq_ignore_ascii_case(&image.name));
        match existing_pos {
            Some(pos) => {
                let existing = self.images[pos].clone();
                self.images[pos] = image;
                AddImageResult::Replaced(Box::new(existing))
            }
            None => {
                self.gamedata.images_size += 1;
                self.images.push(image);
                AddImageResult::Added
            }
        }
    }
}

/// Outcome of [`extractvbs`].
#[derive(Debug)]
pub enum ExtractResult {
    /// The script was written to the sidecar `.vbs` file at this path.
    Extracted(PathBuf),
    /// A sidecar `.vbs` file already existed at this path and was left as is.
    Existed(PathBuf),
}

/// Outcome of [`verify`].
#[derive(Eq, PartialEq, Debug)]
pub enum VerifyResult {
    /// The MAC signature of the VPX file at this path matches its contents.
    Ok(PathBuf),
    /// The VPX file at this path could not be read or its MAC signature does
    /// not match; the string describes the failure.
    Failed(PathBuf, String),
}

/// Handle to an underlying VPX file
///
/// [`VpxFile::open`] only needs a `Read + Seek` source, so a byte slice
/// works. The mutating methods such as [`VpxFile::lock_table`] and
/// [`VpxFile::write_gamedata`] are only available when the source also
/// implements `Write`. Like [`std::fs::File`], a file opened read-only still
/// satisfies `Write` at the type level; use [`open_rw`] to get a handle whose
/// file was opened with write access.
///
/// # Example
///
/// ```no_run
/// use std::io;
/// use std::path::PathBuf;
/// use vpin::vpx::{open, read, version};
///
/// let path = PathBuf::from("testdata/completely_blank_table_10_7_4.vpx");
/// let mut vpx = open(&path).unwrap();
/// let version = vpx.read_version().unwrap();
/// println!("version: {}", version);
/// let images = vpx.read_images().unwrap();
/// for image in images {
///    println!("image: {}", image.name);
/// }
/// ```
///
pub struct VpxFile<F> {
    // keep this private
    compound_file: CompoundFile<F>,
}

impl<F: Read + Seek> VpxFile<F> {
    /// Opens an existing VPX file, using the underlying reader. If the reader
    /// also implements `Write` the mutating methods become available.
    pub fn open(inner: F) -> io::Result<Self> {
        let compound_file = CompoundFile::open_strict(inner)?;
        Ok(VpxFile { compound_file })
    }
}

impl<F: Read + Seek + Write> VpxFile<F> {
    /// Overwrite the GameData stream and refresh the file's MAC signature.
    ///
    /// All other streams (gameitems, images, sounds, fonts, collections,
    /// table info, version, script) are left untouched, so this is the
    /// efficient path for surgical edits like toggling the lock counter
    /// (`gamedata.locked`) without re-encoding the entire file.
    pub fn write_gamedata(&mut self, gamedata: &GameData) -> io::Result<()> {
        let version = self.read_version()?;
        write_game_data(
            &mut self.compound_file,
            gamedata,
            &version,
            &gamedata::StreamCounts::stored(gamedata),
        )?;
        let mac = generate_mac(&mut self.compound_file)?;
        write_mac(&mut self.compound_file, &mac)?;
        self.compound_file.flush()
    }

    /// Lock the table if it isn't already, mirroring vpinball's
    /// `ToggleLock()` (single increment of the `TLCK` counter, preserving
    /// the audit trail).
    ///
    /// This is vpinball's editor lock stored in the table, not a file lock.
    ///
    /// This is vpinball's editor lock stored in the table, unrelated to
    /// the read/write mode of this handle.
    ///
    /// Returns `true` if the call actually modified the file, `false` if
    /// the table was already locked and nothing was written.
    pub fn lock_table(&mut self) -> io::Result<bool> {
        let mut gamedata = self.read_gamedata()?;
        let counter = gamedata.locked.unwrap_or(0);
        if counter & 1 != 0 {
            return Ok(false);
        }
        gamedata.locked = Some(counter.wrapping_add(1));
        self.write_gamedata(&gamedata)?;
        Ok(true)
    }

    /// Unlock the table if it is currently locked. Like `lock_table`, this
    /// increments the `TLCK` counter rather than resetting it, to
    /// preserve the audit trail.
    ///
    /// Returns `true` if the call actually modified the file, `false` if
    /// the table was already unlocked and nothing was written.
    pub fn unlock_table(&mut self) -> io::Result<bool> {
        let mut gamedata = self.read_gamedata()?;
        let counter = gamedata.locked.unwrap_or(0);
        if counter & 1 == 0 {
            return Ok(false);
        }
        gamedata.locked = Some(counter.wrapping_add(1));
        self.write_gamedata(&gamedata)?;
        Ok(true)
    }

    /// Converts the bitmap images to lossless webp, and the pngs where the
    /// webp is smaller, writing them back to the vpx file in place. Images
    /// that fail to decode are skipped with a warning. Unlike
    /// [`fix::pngs_to_webp`] this does not spare the images the script
    /// hands to FlexDMD, which cannot read webp.
    ///
    /// Note: this will not shrink the vpx file, that requires compacting
    /// the file. [`fix::bitmaps_to_webp`] and [`fix::pngs_to_webp`] do the
    /// same on a parsed table.
    ///
    /// Returns a list of conversions that were made.
    pub fn images_to_webp(&mut self) -> io::Result<Vec<ImageToWebpConversion>> {
        let gamedata = self.read_gamedata()?;
        let results = images_to_webp(&mut self.compound_file, &gamedata)?;
        self.compound_file.flush()?;
        Ok(results)
    }
}

impl<F: Read + Seek> VpxFile<F> {
    /// Reads the file format version from the `GameStg/Version` stream.
    ///
    /// # Errors
    ///
    /// Fails when the stream is missing or cannot be parsed.
    pub fn read_version(&mut self) -> io::Result<Version> {
        read_version(&mut self.compound_file)
    }

    /// Reads the table metadata from the `TableInfo` storage.
    ///
    /// # Errors
    ///
    /// Fails when a stream in the storage cannot be read.
    pub fn read_tableinfo(&mut self) -> io::Result<TableInfo> {
        read_tableinfo(&mut self.compound_file)
    }

    /// Reads the game data from the `GameStg/GameData` stream.
    ///
    /// # Errors
    ///
    /// Fails when the version or game data stream is missing or invalid.
    pub fn read_gamedata(&mut self) -> io::Result<GameData> {
        let version = self.read_version()?;
        read_gamedata(&mut self.compound_file, &version)
    }

    /// Reads the MAC stored in the `GameStg/MAC` stream: the MD2 signature
    /// vpinball writes when saving. It covers the file format version, the
    /// table info (save date and revision excluded), the custom info tags,
    /// the game data with the script, and the collections. Parts, images,
    /// sounds and fonts are not part of it, so tables that differ only in
    /// those share a MAC.
    ///
    /// # Errors
    ///
    /// Fails when the stream is missing or cannot be read.
    pub fn read_mac(&mut self) -> io::Result<Vec<u8>> {
        read_mac(&mut self.compound_file)
    }

    /// Computes the MAC of the current file content, as vpinball does when
    /// saving. It equals [`VpxFile::read_mac`] for a table whose signed
    /// content is unchanged since it was saved.
    ///
    /// # Errors
    ///
    /// Fails when a signed stream cannot be read.
    pub fn compute_mac(&mut self) -> io::Result<Vec<u8>> {
        generate_mac(&mut self.compound_file)
    }

    /// Whether the table is currently locked.
    ///
    /// vpinball stores `TLCK` as a monotonic counter; the lock bit is the
    /// counter's parity (odd = locked, even or absent = unlocked).
    pub fn is_table_locked(&mut self) -> io::Result<bool> {
        Ok(self.read_gamedata()?.locked.unwrap_or(0) & 1 != 0)
    }

    /// Reads all game items from the `GameStg/GameItemN` streams, in
    /// file order.
    ///
    /// # Errors
    ///
    /// Fails when the game data or a game item stream is missing or
    /// invalid.
    pub fn read_gameitems(&mut self) -> io::Result<Vec<GameItemEnum>> {
        let gamedata = self.read_gamedata()?;
        read_gameitems(&mut self.compound_file, &gamedata)
    }

    /// Reads all images from the `GameStg/ImageN` streams, in file order.
    ///
    /// # Errors
    ///
    /// Fails when the game data or an image stream is missing or invalid.
    pub fn read_images(&mut self) -> io::Result<Vec<ImageData>> {
        let gamedata = self.read_gamedata()?;
        read_images(&mut self.compound_file, &gamedata)
    }

    /// Reads all sounds from the `GameStg/SoundN` streams, in file order.
    ///
    /// # Errors
    ///
    /// Fails when the game data or a sound stream is missing or invalid.
    pub fn read_sounds(&mut self) -> io::Result<Vec<SoundData>> {
        let version = self.read_version()?;
        let gamedata = self.read_gamedata()?;
        read_sounds(&mut self.compound_file, &gamedata, &version)
    }

    /// Reads all fonts from the `GameStg/FontN` streams, in file order.
    ///
    /// # Errors
    ///
    /// Fails when the game data or a font stream is missing or invalid.
    pub fn read_fonts(&mut self) -> io::Result<Vec<PinBinary>> {
        let gamedata = self.read_gamedata()?;
        read_fonts(&mut self.compound_file, &gamedata)
    }

    /// Reads all collections from the `GameStg/CollectionN` streams, in
    /// file order.
    ///
    /// # Errors
    ///
    /// Fails when the game data or a collection stream is missing or
    /// invalid.
    pub fn read_collections(&mut self) -> io::Result<Vec<Collection>> {
        let gamedata = self.read_gamedata()?;
        read_collections(&mut self.compound_file, &gamedata)
    }

    /// Reads the custom info tag names from the `GameStg/CustomInfoTags`
    /// stream.
    ///
    /// # Errors
    ///
    /// Fails when the stream is missing or invalid.
    pub fn read_custominfotags(&mut self) -> io::Result<CustomInfoTags> {
        read_custominfotags(&mut self.compound_file)
    }
}

/// Tries to reduce the size of the VPX file by rewriting it.
/// Useful after removing or replacing data in the vpx file
pub fn compact<P: AsRef<Path>>(path: P) -> io::Result<()> {
    compact_cfb(path)
}

/// Rewrites the whole compound file with the same data causing the file to be compacted.
fn compact_cfb<P: AsRef<Path>>(in_path: P) -> io::Result<()> {
    let out_path: PathBuf = in_path.as_ref().with_extension("compacting");
    let mut original = cfb::open(&in_path)?;
    let out_file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(&out_path)?;
    let mut duplicate = original.copy_to(out_file)?;
    duplicate.flush()?;
    drop(original);
    std::fs::remove_file(&in_path)?;
    std::fs::rename(&out_path, &in_path)
}

/// Opens a handle to an existing VPX file with read access only.
///
/// The mutating methods compile against it, because [`File`] always
/// implements `Write`, but fail at runtime. Use [`open_rw()`] to modify a
/// table.
pub fn open<P: AsRef<Path>>(path: P) -> io::Result<VpxFile<File>> {
    VpxFile::open(File::open(path)?)
}

/// Opens a handle to an existing VPX file with read and write access
///
/// see also [`open()`]
pub fn open_rw<P: AsRef<Path>>(path: P) -> io::Result<VpxFile<File>> {
    let file = OpenOptions::new().read(true).write(true).open(path)?;
    VpxFile::open(file)
}

/// Reads a VPX file from disk to memory
///
/// see also [`write()`]
///
/// **Note:** This might take up a lot of memory depending on the size of the VPX file.
#[instrument]
pub fn read(path: &Path) -> io::Result<VPX> {
    if !path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("File not found: {}", path.display()),
        ));
    }
    let file = File::open(path)?;
    let mut comp = CompoundFile::open_strict(file)?;
    read_vpx(&mut comp)
}

/// Reads a VPX file from bytes to memory
///
/// see also [`write()`]
///
/// **Note:** This might take up a lot of memory depending on the size of the VPX file.
#[instrument(skip(slice))]
pub fn from_bytes(slice: &[u8]) -> io::Result<VPX> {
    let mut comp = CompoundFile::open_strict(std::io::Cursor::new(slice))?;
    read_vpx(&mut comp)
}

/// Writes a VPX file from memory to an in-memory byte buffer.
///
/// see also [`from_bytes()`]
///
/// # Errors
///
/// Fails when the compound file or one of its streams cannot be written.
#[instrument(skip(vpx))]
pub fn to_bytes(vpx: &VPX) -> io::Result<Vec<u8>> {
    let buffer = std::io::Cursor::new(Vec::with_capacity(estimated_file_size(vpx)));
    let mut comp = CompoundFile::create(buffer)?;
    write_vpx(&mut comp, vpx)?;
    comp.flush()?;
    Ok(comp.into_inner().into_inner())
}

/// A little more than the bytes of the large blobs in a table: images,
/// sounds, fonts, meshes and the script. Sizing the output up front saves
/// growing it, and copying it, while the file is written.
fn estimated_file_size(vpx: &VPX) -> usize {
    let images: usize = vpx.images.iter().map(ImageData::data_len).sum();
    let sounds: usize = vpx.sounds.iter().map(|s| s.data.len()).sum();
    let fonts: usize = vpx.fonts.iter().map(|f| f.data.len()).sum();
    let meshes: usize = vpx
        .gameitems
        .iter()
        .map(|item| match item {
            GameItemEnum::Primitive(primitive) => primitive.mesh_data_len(),
            _ => 0,
        })
        .sum();
    let blobs = images + sounds + fonts + meshes + vpx.gamedata.code.string.len();
    // room for the records, the directory and the allocation tables
    blobs + blobs / 32 + 1024 * 1024
}

/// Writes a VPX file from memory to disk
///
/// see also [`read()`]/// ///
#[instrument(skip(vpx))]
pub fn write(path: &Path, vpx: &VPX) -> io::Result<()> {
    let file = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    let mut comp = CompoundFile::create(file)?;
    let result = write_vpx(&mut comp, vpx);
    info!("Wrote {}", path.display());
    result
}

fn read_vpx<F: Read + Seek>(comp: &mut CompoundFile<F>) -> io::Result<VPX> {
    let custominfotags = read_custominfotags(comp)?;
    let info = read_tableinfo(comp)?;
    let version = read_version(comp)?;
    let gamedata = read_gamedata(comp, &version)?;
    let gameitems = read_gameitems(comp, &gamedata)?;
    let images = read_images(comp, &gamedata)?;
    let sounds = read_sounds(comp, &gamedata, &version)?;
    let fonts = read_fonts(comp, &gamedata)?;
    let collections = read_collections(comp, &gamedata)?;
    info!("Loaded VPX");
    Ok(VPX {
        custominfotags,
        info,
        version,
        gamedata,
        gameitems,
        images,
        sounds,
        fonts,
        collections,
    })
}

fn write_vpx<F: Read + Write + Seek>(comp: &mut CompoundFile<F>, vpx: &VPX) -> io::Result<()> {
    create_game_storage(comp)?;
    write_custominfotags(comp, &vpx.custominfotags)?;
    write_tableinfo(comp, &vpx.info)?;
    write_version(comp, &vpx.version)?;
    // a reader loads as many streams as the game data counts, so write the
    // lists' lengths whatever the stored counters say
    let counts = gamedata::StreamCounts {
        gameitems: vpx.gameitems.len() as u32,
        sounds: vpx.sounds.len() as u32,
        images: vpx.images.len() as u32,
        fonts: vpx.fonts.len() as u32,
        collections: vpx.collections.len() as u32,
    };
    write_game_data(comp, &vpx.gamedata, &vpx.version, &counts)?;
    debug!("Wrote gamedata");
    // Validate part group ordering before writing
    for warning in gameitem::validate_part_group_order(&vpx.gameitems) {
        warn!("{}", warning);
    }
    write_game_items(comp, &vpx.gameitems)?;
    debug!("Wrote {} gameitems", vpx.gameitems.len());
    write_images(comp, &vpx.images)?;
    debug!("Wrote {} images", vpx.images.len());
    write_sounds(comp, &vpx.sounds, &vpx.version)?;
    debug!("Wrote {} sounds", vpx.sounds.len());
    write_fonts(comp, &vpx.fonts)?;
    debug!("Wrote {} fonts", vpx.fonts.len());
    write_collections(comp, &vpx.collections)?;
    debug!("Wrote {} collections", vpx.collections.len());
    let mac = generate_mac(comp)?;
    write_mac(comp, &mac)?;
    info!("Wrote VPX");
    Ok(())
}

/// Writes a minimal `vpx` file
pub fn new_minimal_vpx<P: AsRef<Path>>(vpx_file_path: P) -> io::Result<()> {
    let file = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(&vpx_file_path)?;
    let mut comp = CompoundFile::create(file)?;
    write_minimal_vpx(&mut comp)
}

fn write_minimal_vpx<F: Read + Write + Seek>(comp: &mut CompoundFile<F>) -> io::Result<()> {
    let table_info = TableInfo::new();
    write_tableinfo(comp, &table_info)?;
    create_game_storage(comp)?;
    let version = Version::new(1072);
    write_version(comp, &version)?;
    let gamedata = GameData::default();
    write_game_data(
        comp,
        &gamedata,
        &version,
        &gamedata::StreamCounts::stored(&gamedata),
    )?;
    // to be more efficient we could generate the mac while writing the different parts
    let mac = generate_mac(comp)?;
    write_mac(comp, &mac)
}

fn create_game_storage<F: Read + Write + Seek>(comp: &mut CompoundFile<F>) -> io::Result<()> {
    let game_stg_path = Path::new(MAIN_SEPARATOR_STR).join("GameStg");
    comp.create_storage(&game_stg_path)
}

/// Extracts the script from an existing `vpx` file.
///
/// # Arguments
/// * `vpx_file_path` Path to the VPX file
/// * `vbs_file_path` Optional path to the script file to write. Defaults to the VPX sidecar script location.
/// * `overwrite` If true, the script will be extracted even if it already exists
pub fn extractvbs(
    vpx_file_path: &Path,
    vbs_file_path: Option<PathBuf>,
    overwrite: bool,
) -> io::Result<ExtractResult> {
    let script_path = match vbs_file_path {
        Some(vbs_file_path) => vbs_file_path,
        None => vbs_path_for(vpx_file_path),
    };

    if !script_path.exists() || (script_path.exists() && overwrite) {
        let mut comp = cfb::open(vpx_file_path)?;
        let version = read_version(&mut comp)?;
        let gamedata = read_gamedata(&mut comp, &version)?;
        extract_script(&gamedata, &script_path)?;
        Ok(ExtractResult::Extracted(script_path))
    } else {
        Ok(ExtractResult::Existed(script_path))
    }
}

/// Imports a script into the provided `vpx` file.
///
/// # Arguments
/// * `vpx_file_path` Path to the VPX file
/// * `vbs_file_path` Optional path to the script file to import. Defaults to the VPX sidecar script location.
///
/// see also [extractvbs]
pub fn importvbs(vpx_file_path: &Path, vbs_file_path: Option<PathBuf>) -> io::Result<PathBuf> {
    let script_path = match vbs_file_path {
        Some(vbs_file_path) => vbs_file_path,
        None => vbs_path_for(vpx_file_path),
    };
    if !script_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("Script file not found: {}", script_path.display()),
        ));
    }
    let mut comp = cfb::open_rw(vpx_file_path)?;
    let version = read_version(&mut comp)?;
    let mut gamedata = read_gamedata(&mut comp, &version)?;
    // Reading with encoding detection keeps an extractvbs/importvbs round
    // trip byte-identical.
    gamedata.code = read_script_file(&script_path)?;
    write_game_data(
        &mut comp,
        &gamedata,
        &version,
        &gamedata::StreamCounts::stored(&gamedata),
    )?;
    let mac = generate_mac(&mut comp)?;
    write_mac(&mut comp, &mac)?;
    comp.flush()?;
    Ok(script_path)
}

/// Verifies the MAC signature of a VPX file
pub fn verify(vpx_file_path: &Path) -> VerifyResult {
    let result = move || -> io::Result<_> {
        let mut vpx_file = VpxFile {
            compound_file: cfb::open(vpx_file_path)?,
        };
        let mac = vpx_file.read_mac()?;
        let generated_mac = vpx_file.compute_mac()?;
        Ok((mac, generated_mac))
    }();
    match result {
        Ok((mac, generated_mac)) => {
            if mac == generated_mac {
                VerifyResult::Ok(vpx_file_path.to_path_buf())
            } else {
                VerifyResult::Failed(
                    vpx_file_path.to_path_buf(),
                    format!("MAC mismatch: {mac:?} != {generated_mac:?}"),
                )
            }
        }
        Err(e) => VerifyResult::Failed(
            vpx_file_path.to_path_buf(),
            format!("Failed to read VPX file {}: {}", vpx_file_path.display(), e),
        ),
    }
}

/// Returns the path to the sidecar script for a given `vpx` file
pub fn vbs_path_for(vpx_file_path: &Path) -> PathBuf {
    path_for(vpx_file_path, "vbs")
}

/// Returns the path to table `ini` file
pub fn ini_path_for(vpx_file_path: &Path) -> PathBuf {
    path_for(vpx_file_path, "ini")
}

fn path_for(vpx_file_path: &Path, extension: &str) -> PathBuf {
    PathBuf::from(vpx_file_path).with_extension(extension)
}

fn read_mac<F: Read + Seek>(comp: &mut CompoundFile<F>) -> io::Result<Vec<u8>> {
    let mac_path = Path::new(MAIN_SEPARATOR_STR).join("GameStg").join("MAC");
    if !comp.exists(&mac_path) {
        // fail
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "MAC stream not found",
        ));
    }
    let mut mac_stream = comp.open_stream(mac_path)?;
    let mut mac = Vec::new();
    mac_stream.read_to_end(&mut mac)?;
    Ok(mac)
}

fn write_mac<F: Read + Write + Seek>(comp: &mut CompoundFile<F>, mac: &[u8]) -> io::Result<()> {
    let mac_path = Path::new(MAIN_SEPARATOR_STR).join("GameStg").join("MAC");
    write_stream(comp, mac_path, mac)
}

/// Writes `data` as the stream at `path`, replacing any stream there.
///
/// The stream is flushed before it is dropped: a stream buffers small
/// writes, and an error while writing them out on drop would be lost.
pub(crate) fn write_stream<F: Read + Write + Seek, P: AsRef<Path>>(
    comp: &mut CompoundFile<F>,
    path: P,
    data: &[u8],
) -> io::Result<()> {
    let mut stream = comp.create_stream(path)?;
    stream.write_all(data)?;
    stream.flush()
}

#[derive(Clone, Debug)]
enum FileType {
    UnstructuredBytes,
    Biff,
}

#[derive(Debug)]
struct FileStructureItem {
    path: PathBuf,
    file_type: FileType,
    hashed: bool,
}
// contructor with default values
impl FileStructureItem {
    fn new(path: &str, file_type: FileType, hashed: bool) -> Self {
        FileStructureItem {
            path: PathBuf::from(path),
            file_type,
            hashed,
        }
    }
}

fn generate_mac<F: Read + Seek>(comp: &mut CompoundFile<F>) -> io::Result<Vec<u8>> {
    // Regarding mac generation, see
    //  https://github.com/freezy/VisualPinball.Engine/blob/ec1e9765cd4832c134e889d6e6d03320bc404bd5/VisualPinball.Engine/VPT/Table/TableWriter.cs#L42
    //  https://github.com/vbousquet/vpx_lightmapper/blob/ca5fddd4c2a0fbe817fd546c5f4db609f9d0da9f/addons/vpx_lightmapper/vlm_export.py#L906-L913
    //  https://github.com/vpinball/vpinball/blob/d9d22a5923ad5a9902a27fae296bc6b2e9ed95ca/pintable.cpp#L2634-L2667
    //  ordering of writes is important co come up with the correct hash

    fn item_path(path: &Path, index: i32) -> PathBuf {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        path.with_file_name(format!("{name}{index}"))
    }

    fn append_structure<F: Seek + Read>(
        file_structure: &mut Vec<FileStructureItem>,
        comp: &mut CompoundFile<F>,
        src_path: &str,
        file_type: FileType,
        hashed: bool,
    ) {
        let mut index = 0;
        let path = PathBuf::from(src_path);
        while comp.exists(item_path(&path, index)) {
            file_structure.push(FileStructureItem {
                path: item_path(&path, index),
                file_type: file_type.clone(),
                hashed,
            });
            index += 1;
        }
    }

    use FileType::*;

    // above pythin code converted to rust
    let mut file_structure: Vec<FileStructureItem> = vec![
        FileStructureItem::new("GameStg/Version", UnstructuredBytes, true),
        FileStructureItem::new("TableInfo/TableName", UnstructuredBytes, true),
        FileStructureItem::new("TableInfo/AuthorName", UnstructuredBytes, true),
        FileStructureItem::new("TableInfo/TableVersion", UnstructuredBytes, true),
        FileStructureItem::new("TableInfo/ReleaseDate", UnstructuredBytes, true),
        FileStructureItem::new("TableInfo/AuthorEmail", UnstructuredBytes, true),
        FileStructureItem::new("TableInfo/AuthorWebSite", UnstructuredBytes, true),
        FileStructureItem::new("TableInfo/TableBlurb", UnstructuredBytes, true),
        FileStructureItem::new("TableInfo/TableDescription", UnstructuredBytes, true),
        FileStructureItem::new("TableInfo/TableRules", UnstructuredBytes, true),
        FileStructureItem::new("TableInfo/TableSaveDate", UnstructuredBytes, false),
        FileStructureItem::new("TableInfo/TableSaveRev", UnstructuredBytes, false),
        FileStructureItem::new("TableInfo/Screenshot", UnstructuredBytes, true),
        FileStructureItem::new("GameStg/CustomInfoTags", Biff, true), // custom info tags must be hashed just after this stream
        FileStructureItem::new("GameStg/GameData", Biff, true),
    ];
    // //append_structure(&mut file_structure, comp, "GameStg/GameItem", Biff, false);
    //append_structure(&mut file_structure, comp, "GameStg/Sound", Biff, false);
    // //append_structure(&mut file_structure, comp, "GameStg/Image", Biff, false);
    //append_structure(&mut file_structure, comp, "GameStg/Font", Biff, false);
    append_structure(&mut file_structure, comp, "GameStg/Collection", Biff, true);

    let mut hasher = Md2::new();

    // header is always there.
    hasher.update(b"Visual Pinball");

    for item in file_structure {
        if !item.hashed {
            continue;
        }
        if !comp.exists(&item.path) {
            continue;
        }
        match item.file_type {
            UnstructuredBytes => {
                let bytes = read_bytes_at(&item.path, comp)?;
                hasher.update(&bytes);
            }
            Biff => {
                // println!("reading biff: {:?}", item.path);
                let bytes = read_bytes_at(&item.path, comp)?;
                let mut biff = BiffReader::new(&bytes);

                let ctx = |e: BiffError| with_context(e.into(), &item.path.display());
                loop {
                    if biff.is_eof() {
                        break;
                    }
                    biff.next(biff::WARN).map_err(ctx)?;
                    // println!("reading biff: {:?} {}", item.path, biff.tag());
                    let tag = biff.tag();
                    let tag_str = tag.as_str();
                    match tag_str {
                        "CODE" => {
                            //  For some reason, the code length info is not hashed, just the tag and code string
                            hasher.update(b"CODE");
                            // code is a special case, it indicates a length of 4 (only the tag)
                            // so already 0 bytes remaining
                            let code_length = biff.get_u32_no_remaining_update().map_err(ctx)?;
                            let code = biff
                                .get_no_remaining_update(code_length as usize)
                                .map_err(ctx)?;
                            hasher.update(code);
                        }
                        _other => {
                            // Biff tags and data are hashed but not their size
                            hasher.update(biff.get_record_data(true).map_err(ctx)?);
                        }
                    }
                }
            }
        }

        if item.path.ends_with("CustomInfoTags") {
            let bytes = read_bytes_at(&item.path, comp)?;
            let mut biff = BiffReader::new(&bytes);

            let ctx = |e: BiffError| with_context(e.into(), &item.path.display());
            loop {
                if biff.is_eof() {
                    break;
                }
                biff.next(biff::WARN).map_err(ctx)?;
                if biff.tag() == "CUST" {
                    let cust_name = biff.get_string().map_err(ctx)?;
                    //println!("Hashing custom information block {}", cust_name);
                    let path = format!("TableInfo/{cust_name}");
                    if comp.exists(&path) {
                        let data = read_bytes_at(&path, comp)?;
                        hasher.update(&data);
                    }
                } else {
                    biff.skip_tag().map_err(ctx)?;
                }
            }
        }
    }
    let result = hasher.finalize();
    Ok(result.to_vec())
}

// TODO this is not very efficient as we copy the bytes around a lot
fn read_bytes_at<F: Read + Seek, P: AsRef<Path>>(
    path: P,
    comp: &mut CompoundFile<F>,
) -> Result<Vec<u8>, io::Error> {
    // println!("reading bytes at: {:?}", path.as_ref());
    let mut bytes = Vec::new();
    let mut stream = comp.open_stream(&path)?;
    stream.read_to_end(&mut bytes).map_err(|e| {
        io::Error::other(
            format!("Failed to read bytes at {:?}, this might be because the file is open in write only mode. {}", path.as_ref(), e),
        )
    })?;
    Ok(bytes)
}

/// Reads a sidecar script file the way Visual Pinball does: utf8 if valid,
/// latin1 otherwise. Visual Pinball's `-ExtractVBS` writes the raw script
/// bytes, so legacy tables can produce latin1 sidecar scripts.
pub fn read_script_file(vbs_path: &Path) -> io::Result<model::StringWithEncoding> {
    let bytes = std::fs::read(vbs_path)?;
    Ok(bytes.into())
}

/// Writes a sidecar script file in the encoding the script came with, so a
/// latin1 script stays latin1 instead of being transcoded to utf8.
pub fn write_script_file(vbs_path: &Path, script: &model::StringWithEncoding) -> io::Result<()> {
    let bytes: Vec<u8> = script.clone().into();
    std::fs::write(vbs_path, bytes)
}

/// Write the script to file, preserving the bytes as they are stored in the
/// VPX file (Visual Pinball does the same for `-ExtractVBS`, so legacy latin1
/// scripts stay latin1 instead of being transcoded to utf8).
pub fn extract_script<P: AsRef<Path>>(gamedata: &GameData, vbs_path: &P) -> Result<(), io::Error> {
    write_script_file(vbs_path.as_ref(), &gamedata.code)
}

fn read_gamedata<F: Seek + Read>(
    comp: &mut CompoundFile<F>,
    version: &Version,
) -> io::Result<GameData> {
    let mut game_data_vec = Vec::new();
    let game_data_path = Path::new(MAIN_SEPARATOR_STR)
        .join("GameStg")
        .join("GameData");
    let mut stream = comp.open_stream(&game_data_path)?;
    stream.read_to_end(&mut game_data_vec)?;
    gamedata::read_all_gamedata_records(&game_data_vec[..], version)
        .map_err(|e| with_context(e, &game_data_path.display()))
}

/// Prefix an error with the stream or item it came from, keeping its kind
fn with_context(e: io::Error, context: &dyn std::fmt::Display) -> io::Error {
    io::Error::new(e.kind(), format!("{context}: {e}"))
}

fn write_game_data<F: Read + Write + Seek>(
    comp: &mut CompoundFile<F>,
    gamedata: &GameData,
    version: &Version,
    counts: &gamedata::StreamCounts,
) -> Result<(), io::Error> {
    let game_data_path = Path::new(MAIN_SEPARATOR_STR)
        .join("GameStg")
        .join("GameData");
    // we expect GameStg to exist
    let data = gamedata::write_gamedata_records(gamedata, version, counts);
    write_stream(comp, &game_data_path, &data)
}

#[instrument(skip(comp, gamedata), fields(gameitem_count = gamedata.gameitems_size))]
fn read_gameitems<F: Read + Seek>(
    comp: &mut CompoundFile<F>,
    gamedata: &GameData,
) -> io::Result<Vec<GameItemEnum>> {
    let gamestg = Path::new(MAIN_SEPARATOR_STR).join("GameStg");
    (0..gamedata.gameitems_size)
        .map(|index| {
            let path = gamestg.join(format!("GameItem{index}"));
            let mut input = Vec::new();
            let mut stream = comp.open_stream(&path)?;
            stream.read_to_end(&mut input)?;
            gameitem::read(&input).map_err(|e| with_context(e, &path.display()))
        })
        .collect()
}

#[instrument(skip(comp, gameitems), fields(gameitem_count = gameitems.len()))]
fn write_game_items<F: Read + Write + Seek>(
    comp: &mut CompoundFile<F>,
    gameitems: &[GameItemEnum],
) -> io::Result<()> {
    let game_storage_path = Path::new(MAIN_SEPARATOR_STR).join("GameStg");
    for (index, gameitem) in gameitems.iter().enumerate() {
        let path = game_storage_path.join(format!("GameItem{index}"));
        write_gameitem(comp, &path, gameitem)?;
    }
    Ok(())
}

#[instrument(skip(comp, path, gameitem), fields(name = ?gameitem.name()))]
fn write_gameitem<F: Read + Write + Seek>(
    comp: &mut CompoundFile<F>,
    path: &Path,
    gameitem: &GameItemEnum,
) -> Result<(), Error> {
    let data = gameitem::write(gameitem);
    write_stream(comp, path, &data)
}

#[instrument(skip(comp, gamedata), fields(sound_count = gamedata.sounds_size))]
fn read_sounds<F: Read + Seek>(
    comp: &mut CompoundFile<F>,
    gamedata: &GameData,
    file_version: &Version,
) -> io::Result<Vec<SoundData>> {
    (0..gamedata.sounds_size)
        .map(|index| read_sound(comp, file_version, index)?)
        .collect()
}

#[instrument(skip(comp, file_version), fields(index))]
fn read_sound<F: Read + Seek>(
    comp: &mut CompoundFile<F>,
    file_version: &Version,
    index: u32,
) -> Result<Result<SoundData, Error>, Error> {
    let path = Path::new(MAIN_SEPARATOR_STR)
        .join("GameStg")
        .join(format!("Sound{index}"));
    let mut input = Vec::new();
    let span = info_span!("read_sound_stream", ?path);
    let mut stream = comp.open_stream(&path)?;
    stream.read_to_end(&mut input)?;
    drop(span);
    let mut reader = BiffReader::new(&input);
    let sound = sound::read(file_version, &mut reader)
        .map_err(|e| with_context(e.into(), &path.display()))?;
    Ok(Ok(sound))
}

#[instrument(skip(comp, sounds), fields(sound_count = sounds.len()))]
fn write_sounds<F: Read + Write + Seek>(
    comp: &mut CompoundFile<F>,
    sounds: &[SoundData],
    file_version: &Version,
) -> io::Result<()> {
    for (index, sound) in sounds.iter().enumerate() {
        let path = Path::new(MAIN_SEPARATOR_STR)
            .join("GameStg")
            .join(format!("Sound{index}"));
        let mut writer = BiffWriter::with_capacity(
            sound.data.len() + sound.name.len() + sound.path.len() + 1024,
        );
        sound::write(file_version, sound, &mut writer);
        write_stream(comp, &path, writer.get_data())?;
    }
    Ok(())
}

fn read_collections<F: Read + Seek>(
    comp: &mut CompoundFile<F>,
    gamedata: &GameData,
) -> io::Result<Vec<Collection>> {
    (0..gamedata.collections_size)
        .map(|index| {
            let path = Path::new(MAIN_SEPARATOR_STR)
                .join("GameStg")
                .join(format!("Collection{index}"));
            let mut input = Vec::new();
            let mut stream = comp.open_stream(&path)?;
            stream.read_to_end(&mut input)?;
            collection::read(&input).map_err(|e| with_context(e, &path.display()))
        })
        .collect()
}

fn write_collections<F: Read + Write + Seek>(
    comp: &mut CompoundFile<F>,
    collections: &[Collection],
) -> io::Result<()> {
    for (index, collection) in collections.iter().enumerate() {
        let path = Path::new(MAIN_SEPARATOR_STR)
            .join("GameStg")
            .join(format!("Collection{index}"));
        let data = collection::write(collection);
        write_stream(comp, &path, &data)?;
    }
    Ok(())
}

#[instrument(skip(comp, gamedata), fields(image_count = gamedata.images_size))]
fn read_images<F: Read + Seek>(
    comp: &mut CompoundFile<F>,
    gamedata: &GameData,
) -> io::Result<Vec<ImageData>> {
    (0..gamedata.images_size)
        .map(|index| read_image(comp, index))
        .collect()
}

fn read_image<F: Read + Seek>(comp: &mut CompoundFile<F>, index: u32) -> Result<ImageData, Error> {
    let path = format!("GameStg/Image{index}");
    let mut input = Vec::new();
    let mut stream = comp.open_stream(&path)?;
    stream.read_to_end(&mut input)?;
    let mut reader = BiffReader::new(&input);
    let image = ImageData::biff_read(&mut reader).map_err(|e| with_context(e.into(), &path))?;
    Ok(image)
}

#[instrument(skip(comp, images), fields(image_count = images.len()))]
fn write_images<F: Read + Write + Seek>(
    comp: &mut CompoundFile<F>,
    images: &[ImageData],
) -> io::Result<()> {
    for (index, image) in images.iter().enumerate() {
        write_image(comp, index, image, false)?;
    }
    Ok(())
}

fn write_image<F: Read + Write + Seek>(
    comp: &mut CompoundFile<F>,
    index: usize,
    image: &ImageData,
    overwrite: bool,
) -> Result<(), Error> {
    let path = format!("GameStg/Image{index}");

    let mut stream = if overwrite {
        comp.create_stream(&path)?
    } else {
        comp.create_new_stream(&path)?
    };
    let mut writer = BiffWriter::with_capacity(image.data_len() + 1024);
    image.biff_write(&mut writer);
    stream.write_all(writer.get_data())?;
    stream.flush()
}

/// One image converted by [`VpxFile::images_to_webp`].
#[derive(Debug, PartialEq, Clone)]
pub struct ImageToWebpConversion {
    /// Name of the image in the table.
    pub name: String,
    /// File extension of the image before conversion, for example `png`.
    pub old_extension: String,
    /// File extension of the image after conversion, `webp`.
    pub new_extension: String,
}

fn images_to_webp<F: Read + Write + Seek>(
    comp: &mut CompoundFile<F>,
    gamedata: &GameData,
) -> io::Result<Vec<ImageToWebpConversion>> {
    let mut conversions = Vec::new();
    for index in 0..gamedata.images_size {
        let mut image_data = read_image(comp, index)?;
        match image_data.ext().to_lowercase().as_str() {
            "png" => match image_data.png_to_webp() {
                Ok(true) => {
                    write_image(comp, index as usize, &image_data, true)?;
                    conversions.push(ImageToWebpConversion {
                        name: image_data.name.clone(),
                        old_extension: "png".to_string(),
                        new_extension: "webp".to_string(),
                    });
                }
                Ok(false) => {}
                Err(e) => warn!("Skipping image {}: {e}", image_data.name),
            },
            "bmp" => match image_data.bitmap_to_webp() {
                Ok(true) => {
                    write_image(comp, index as usize, &image_data, true)?;
                    conversions.push(ImageToWebpConversion {
                        name: image_data.name.clone(),
                        old_extension: "bmp".to_string(),
                        new_extension: "webp".to_string(),
                    });
                }
                Ok(false) => {}
                Err(e) => warn!("Skipping image {}: {e}", image_data.name),
            },
            _ => {}
        }
    }
    Ok(conversions)
}

fn read_fonts<F: Read + Seek>(
    comp: &mut CompoundFile<F>,
    gamedata: &GameData,
) -> io::Result<Vec<PinBinary>> {
    (0..gamedata.fonts_size)
        .map(|index| {
            let path = format!("GameStg/Font{index}");
            let mut input = Vec::new();
            let mut stream = comp.open_stream(&path)?;
            stream.read_to_end(&mut input)?;
            pinbinary::read(&input).map_err(|e| with_context(e, &path))
        })
        .collect()
}

fn write_fonts<F: Read + Write + Seek>(
    comp: &mut CompoundFile<F>,
    fonts: &[PinBinary],
) -> io::Result<()> {
    for (index, font) in fonts.iter().enumerate() {
        let path = format!("GameStg/Font{index}");
        let data = pinbinary::write(font);
        write_stream(comp, &path, &data)?;
    }
    Ok(())
}

fn read_custominfotags<F: Read + Seek>(comp: &mut CompoundFile<F>) -> io::Result<CustomInfoTags> {
    let path = Path::new(MAIN_SEPARATOR_STR)
        .join("GameStg")
        .join("CustomInfoTags");
    let mut tags_data = Vec::new();
    let tags = if comp.is_stream(&path) {
        let mut stream = comp.open_stream(&path)?;
        stream.read_to_end(&mut tags_data)?;
        custominfotags::read_custominfotags(&tags_data)
            .map_err(|e| with_context(e, &path.display()))?
    } else {
        CustomInfoTags::default()
    };
    Ok(tags)
}

fn write_custominfotags<F: Read + Write + Seek>(
    comp: &mut CompoundFile<F>,
    tags: &CustomInfoTags,
) -> io::Result<()> {
    let path = Path::new(MAIN_SEPARATOR_STR)
        .join("GameStg")
        .join("CustomInfoTags");

    let data = custominfotags::write_custominfotags(tags);
    write_stream(comp, path, &data)
}

/// Table dimensions for UV coordinate calculation
/// Used for world-space texture mapping in walls, ramps, and flashers
#[derive(Debug, Clone, Copy)]
pub struct TableDimensions {
    /// Left edge of the playfield, in VPU.
    pub left: f32,
    /// Top edge of the playfield, in VPU.
    pub top: f32,
    /// Right edge of the playfield, in VPU.
    pub right: f32,
    /// Bottom edge of the playfield, in VPU.
    pub bottom: f32,
}

impl TableDimensions {
    /// Playfield bounds from the four edge coordinates, in VPU.
    pub fn new(left: f32, top: f32, right: f32, bottom: f32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    /// The playfield bounds stored in the table's game data, in VPU.
    pub fn from_gamedata(gamedata: &gamedata::GameData) -> Self {
        Self {
            left: gamedata.left,
            top: gamedata.top,
            right: gamedata.right,
            bottom: gamedata.bottom,
        }
    }
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    use crate::vpx::image::ImageDataBits;
    #[cfg(not(target_family = "wasm"))]
    use ::image::ImageFormat;
    use pretty_assertions::assert_eq;
    use std::io::Cursor;
    #[cfg(not(target_family = "wasm"))]
    use testdir::testdir;

    use super::*;

    #[test]
    fn test_write_read() -> io::Result<()> {
        let buff = Cursor::new(vec![0; 15]);
        let mut comp = CompoundFile::create(buff)?;
        write_minimal_vpx(&mut comp)?;

        let version = read_version(&mut comp)?;
        let tableinfo = read_tableinfo(&mut comp)?;
        let game_data = read_gamedata(&mut comp, &version)?;

        assert_eq!(tableinfo, TableInfo::new());
        assert_eq!(version, Version::new(1072));
        let expected = GameData::default();
        assert_eq!(game_data, expected);
        Ok(())
    }

    /// Entries pushed to the lists without touching the game data counters
    /// are written, read back and counted
    #[test]
    fn test_write_counts_the_lists() -> io::Result<()> {
        let mut vpx = from_bytes(TEST_TABLE_BYTES)?;
        let (sounds, fonts, collections) =
            (vpx.sounds.len(), vpx.fonts.len(), vpx.collections.len());
        vpx.sounds.push(crate::vpx::sound::SoundData {
            name: "hit".to_string(),
            path: "hit.ogg".to_string(),
            data: b"OggS".to_vec(),
            wave_form: Default::default(),
            internal_name: String::new(),
            fade: 0,
            volume: 0,
            balance: 0,
            output_target: crate::vpx::sound::OutputTarget::Table,
        });
        vpx.fonts.push(PinBinary {
            name: "font".to_string(),
            internal_name: None,
            path: "font.ttf".to_string(),
            data: vec![1, 2, 3],
        });
        vpx.collections.push(collection::Collection {
            name: "lights".to_string(),
            items: vec![],
            fire_events: false,
            stop_single_events: false,
            group_elements: true,
        });

        let read = from_bytes(&to_bytes(&vpx)?)?;

        assert_eq!(
            (read.sounds.len(), read.fonts.len(), read.collections.len()),
            (sounds + 1, fonts + 1, collections + 1)
        );
        assert_eq!(read.gamedata.sounds_size as usize, sounds + 1);
        assert_eq!(read.sounds.last().map(|s| s.name.as_str()), Some("hit"));
        Ok(())
    }

    #[test]
    fn test_write_read_unknown_gameitem() -> io::Result<()> {
        let generic = gameitem::generic::Generic {
            name: "future item".to_string(),
            fields: vec![
                ("ABCD".to_string(), vec![1, 2, 3, 4]),
                ("NAME".to_string(), vec![]),
                ("EFGH".to_string(), vec![5, 6]),
            ],
        };
        let mut vpx = VPX::default();
        vpx.add_game_item(GameItemEnum::Generic(0x7FFF_FFFF, generic));

        let bytes = to_bytes(&vpx)?;
        let read = from_bytes(&bytes)?;

        assert_eq!(read.gameitems, vpx.gameitems);
        Ok(())
    }

    const TEST_TABLE_BYTES: &[u8] =
        include_bytes!("../../testdata/completely_blank_table_10_7_4.vpx");

    /// A read-only handle only needs `Read + Seek`, a borrowed byte slice
    /// does not implement `Write`.
    #[test]
    fn test_open_read_only_from_slice() -> io::Result<()> {
        let mut vpx = VpxFile::open(Cursor::new(TEST_TABLE_BYTES))?;
        assert_eq!(vpx.read_version()?, Version::new(1072));
        assert!(!vpx.is_table_locked()?);
        assert_eq!(
            vpx.read_gameitems()?.len(),
            vpx.read_gamedata()?.gameitems_size as usize
        );
        Ok(())
    }

    #[test]
    fn test_read_and_compute_mac() -> io::Result<()> {
        let mut vpx = VpxFile::open(Cursor::new(TEST_TABLE_BYTES))?;
        let stored = vpx.read_mac()?;
        assert_eq!(stored.len(), 16);
        assert_eq!(vpx.compute_mac()?, stored);

        // a script change is signed, so the computed MAC no longer matches
        let mut writable = VpxFile::open(Cursor::new(TEST_TABLE_BYTES.to_vec()))?;
        let mut gamedata = writable.read_gamedata()?;
        gamedata.code.string.push_str("' changed");
        let version = writable.read_version()?;
        write_game_data(
            &mut writable.compound_file,
            &gamedata,
            &version,
            &gamedata::StreamCounts::stored(&gamedata),
        )?;
        assert_eq!(writable.read_mac()?, stored);
        assert_ne!(writable.compute_mac()?, stored);
        Ok(())
    }

    /// Truncate every BIFF stream of the blank table in turn and check that
    /// reading reports an error naming the stream instead of panicking.
    #[test]
    fn test_truncated_streams_fail_instead_of_panicking() -> io::Result<()> {
        let comp = CompoundFile::open(Cursor::new(TEST_TABLE_BYTES.to_vec()))?;
        let paths: Vec<std::path::PathBuf> = comp
            .walk_storage("/GameStg")?
            .filter(|entry| entry.is_stream())
            .map(|entry| entry.path().to_path_buf())
            .collect();
        let mut checked = Vec::new();
        for path in paths {
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            let biff = name == "GameData"
                || name == "CustomInfoTags"
                || ["GameItem", "Image", "Sound", "Font", "Collection"]
                    .iter()
                    .any(|prefix| name.starts_with(prefix));
            if !biff {
                continue;
            }
            let mut comp = CompoundFile::open(Cursor::new(TEST_TABLE_BYTES.to_vec()))?;
            let mut stream = comp.open_stream(&path)?;
            let len = stream.len();
            stream.set_len(len / 2)?;
            drop(stream);
            comp.flush()?;
            let bytes = comp.into_inner().into_inner();
            let err = match from_bytes(&bytes) {
                Ok(_) => panic!("truncated {name} should fail"),
                Err(e) => e,
            };
            assert_eq!(err.kind(), io::ErrorKind::InvalidData, "{name}: {err}");
            assert!(err.to_string().contains(&name), "{name}: {err}");
            checked.push(name);
        }
        assert!(checked.iter().any(|n| n == "GameData"), "{checked:?}");
        Ok(())
    }

    #[test]
    fn test_mac_generation() -> io::Result<()> {
        let cursor = Cursor::new(TEST_TABLE_BYTES.to_vec());
        let mut comp = CompoundFile::open_strict(cursor)?;

        let expected = [
            231, 121, 242, 251, 174, 227, 247, 90, 58, 105, 13, 92, 13, 73, 151, 86,
        ];

        let mac = read_mac(&mut comp)?;
        assert_eq!(mac, expected);

        let generated_mac = generate_mac(&mut comp)?;
        assert_eq!(mac, generated_mac);
        Ok(())
    }

    #[test]
    fn test_minimal_mac() -> io::Result<()> {
        let buff = Cursor::new(vec![0; 15]);
        let mut comp = CompoundFile::create(buff)?;
        write_minimal_vpx(&mut comp)?;

        let mac = read_mac(&mut comp)?;
        // the value follows the bytes a minimal table is written as
        let expected = [
            184, 23, 76, 105, 11, 66, 112, 155, 107, 128, 217, 79, 62, 9, 110, 224,
        ];
        assert_eq!(mac, expected);
        Ok(())
    }

    #[test]
    fn read_write_gamedata() -> io::Result<()> {
        let cursor = Cursor::new(TEST_TABLE_BYTES.to_vec());
        let mut comp = CompoundFile::open_strict(cursor)?;
        let version = read_version(&mut comp)?;
        let original = read_gamedata(&mut comp, &version)?;

        let buff = Cursor::new(vec![0; 15]);
        let mut comp2 = CompoundFile::create(buff)?;
        create_game_storage(&mut comp2)?;
        write_version(&mut comp2, &version)?;
        write_game_data(
            &mut comp2,
            &original,
            &version,
            &gamedata::StreamCounts::stored(&original),
        )?;

        let read = read_gamedata(&mut comp2, &version)?;

        assert_eq!(original, read);
        Ok(())
    }

    #[test]
    fn vpx_file_write_gamedata_round_trip() -> io::Result<()> {
        // Surgical update: open an existing vpx, mutate one gamedata field,
        // write only the GameData stream + refresh the MAC. The change must
        // round-trip and the MAC must remain valid for the (mostly unchanged)
        // compound document.
        let cursor = Cursor::new(TEST_TABLE_BYTES.to_vec());
        let mut vpx = VpxFile::open(cursor)?;

        let original_locked = vpx.read_gamedata()?.locked.unwrap_or(0);

        let mut gamedata = vpx.read_gamedata()?;
        gamedata.locked = Some(original_locked.wrapping_add(1));
        vpx.write_gamedata(&gamedata)?;

        let read_back = vpx.read_gamedata()?;
        assert_eq!(read_back.locked, Some(original_locked.wrapping_add(1)));

        // The stored MAC matches what generate_mac would compute now, so
        // verify() against this file would still pass.
        let stored_mac = read_mac(&mut vpx.compound_file)?;
        let computed_mac = generate_mac(&mut vpx.compound_file)?;
        assert_eq!(stored_mac, computed_mac);
        Ok(())
    }

    #[test]
    fn vpx_file_lock_unlock() -> io::Result<()> {
        // Walks the lock/unlock surface in one go: idempotence, the bool
        // return reporting whether a write actually happened, and monotonic
        // counter preservation.
        let cursor = Cursor::new(TEST_TABLE_BYTES.to_vec());
        let mut vpx = VpxFile::open(cursor)?;

        // Normalise to a known unlocked state without losing test independence.
        if vpx.is_table_locked()? {
            assert!(vpx.unlock_table()?);
        }
        let unlocked_counter = vpx.read_gamedata()?.locked.unwrap_or(0);
        assert!(!vpx.is_table_locked()?);

        // unlock on an already-unlocked table is a no-op (no write, counter unchanged).
        assert!(!vpx.unlock_table()?);
        assert_eq!(vpx.read_gamedata()?.locked.unwrap_or(0), unlocked_counter);
        assert!(!vpx.is_table_locked()?);

        // lock advances by 1 and reports it wrote.
        assert!(vpx.lock_table()?);
        assert!(vpx.is_table_locked()?);
        assert_eq!(
            vpx.read_gamedata()?.locked.unwrap_or(0),
            unlocked_counter.wrapping_add(1)
        );

        // lock on an already-locked table is a no-op (no write).
        assert!(!vpx.lock_table()?);
        assert_eq!(
            vpx.read_gamedata()?.locked.unwrap_or(0),
            unlocked_counter.wrapping_add(1)
        );

        // unlock advances by 1 and reports it wrote.
        assert!(vpx.unlock_table()?);
        assert!(!vpx.is_table_locked()?);
        assert_eq!(
            vpx.read_gamedata()?.locked.unwrap_or(0),
            unlocked_counter.wrapping_add(2)
        );

        Ok(())
    }

    #[test]
    fn read_write_gameitems() -> io::Result<()> {
        let cursor = Cursor::new(TEST_TABLE_BYTES.to_vec());
        let mut comp = CompoundFile::open_strict(cursor)?;
        let version = read_version(&mut comp)?;
        let gamedata = read_gamedata(&mut comp, &version)?;
        let original = read_gameitems(&mut comp, &gamedata)?;

        let buff = Cursor::new(vec![0; 15]);
        let mut comp = CompoundFile::create(buff)?;
        create_game_storage(&mut comp)?;
        write_game_items(&mut comp, &original)?;

        let read = read_gameitems(&mut comp, &gamedata)?;

        assert_eq!(original.len(), read.len());
        assert_eq!(original, read);
        // TODO match original bytes and written bytes for each item
        Ok(())
    }

    #[test]
    #[cfg(not(target_family = "wasm"))]
    fn read() -> io::Result<()> {
        let path = PathBuf::from("testdata/completely_blank_table_10_7_4.vpx");
        let mut comp = cfb::open(path)?;
        let original = read_vpx(&mut comp)?;

        let mut expected_info = TableInfo::new();
        expected_info.table_name = Some(String::from("Visual Pinball Demo Table"));
        expected_info.table_save_rev = Some(String::from("10"));
        expected_info.table_version = Some(String::from("1.2"));

        expected_info.author_website = Some(String::from("http://www.vpforums.org/"));
        expected_info.table_save_date = Some(String::from("Tue Jul 11 15:48:49 2023"));
        expected_info.table_description = Some(String::from(
            "Press C to enable manual Ball Control via the arrow keys and B",
        ));

        assert_eq!(original.version, Version::new(1072));
        assert_eq!(original.info, expected_info);
        assert_eq!(original.gamedata.collections_size, 9);
        assert_eq!(original.gamedata.images_size, 1);
        assert_eq!(original.gamedata.sounds_size, 0);
        assert_eq!(original.gamedata.fonts_size, 0);
        assert_eq!(original.gamedata.gameitems_size, 73);
        assert_eq!(original.gameitems.len(), 73);
        assert_eq!(original.images.len(), 1);
        assert_eq!(original.sounds.len(), 0);
        assert_eq!(original.fonts.len(), 0);
        assert_eq!(original.collections.len(), 9);
        Ok(())
    }

    #[test]
    #[cfg(not(target_family = "wasm"))]
    fn create_minimal_vpx_and_read() -> io::Result<()> {
        let dir: PathBuf = testdir!();
        let test_vpx_path = dir.join("test.vpx");
        let mut comp = cfb::create(test_vpx_path)?;
        write_minimal_vpx(&mut comp)?;
        comp.flush()?;
        let vpx = read_vpx(&mut comp)?;
        assert_eq!(vpx.info.table_name, None);
        assert_eq!(vpx.info.table_version, None);
        Ok(())
    }

    #[test]
    #[cfg(not(target_family = "wasm"))]
    fn images_to_webp_and_compact() -> io::Result<()> {
        let dir: PathBuf = testdir!();
        let test_vpx_path = dir.join("test.vpx");
        let mut vpx = VPX::default();
        // noisy pixels so the image does not compress to nothing
        let random_pixels = (0..1000u32 * 1000 * 4)
            .map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8)
            .collect::<Vec<u8>>();
        let bmp_image = ImageData {
            name: "bpmimage".to_string(),
            path: "test.bmp".to_string(),
            width: 1000,
            height: 1000,
            bits: Some(ImageDataBits {
                lzw_compressed_data: lzw::to_lzw_blocks(&random_pixels),
            }),
            ..Default::default()
        };
        let dynamic_image = ::image::RgbaImage::from_raw(1000, 1000, random_pixels).unwrap();
        // write the image to a png file in memory
        let mut png_data = Vec::new();
        let mut cursor = io::Cursor::new(&mut png_data);
        dynamic_image
            .write_to(&mut cursor, ImageFormat::Png)
            .unwrap();
        let png_image = ImageData {
            name: "pngimage".to_string(),
            path: "test.png".to_string(),
            width: 1000,
            height: 1000,
            jpeg: Some(PinBinary {
                path: "pngimage".to_string(),
                name: "test.png".to_string(),
                internal_name: None,
                data: png_data,
            }),
            ..Default::default()
        };
        vpx.add_or_replace_image(bmp_image);
        vpx.add_or_replace_image(png_image);
        write(&test_vpx_path, &vpx)?;

        let initial_size = test_vpx_path.metadata()?.len();

        let mut vpx = open_rw(&test_vpx_path)?;
        let updates = vpx.images_to_webp()?;

        compact(&test_vpx_path)?;

        let final_size = test_vpx_path.metadata()?.len();
        assert_eq!(
            updates,
            vec!(
                ImageToWebpConversion {
                    name: "bpmimage".to_string(),
                    old_extension: "bmp".to_string(),
                    new_extension: "webp".to_string(),
                },
                ImageToWebpConversion {
                    name: "pngimage".to_string(),
                    old_extension: "png".to_string(),
                    new_extension: "webp".to_string(),
                },
            )
        );
        println!("Initial size: {initial_size}, Final size: {final_size}");
        assert!(
            final_size < initial_size,
            "Final size: {final_size} >= Initial size: {initial_size}!"
        );

        Ok(())
    }

    #[test]
    #[cfg(not(target_family = "wasm"))]
    fn test_read_write_script_file_latin1_roundtrip() -> io::Result<()> {
        let dir: PathBuf = testdir!();
        let vbs_path = dir.join("test.vbs");
        // "cafe" with a latin1 e-acute (0xE9), not valid utf8
        let latin1_script = vec![b'c', b'a', b'f', 0xE9, b'\r', b'\n'];
        std::fs::write(&vbs_path, &latin1_script)?;

        let script = read_script_file(&vbs_path)?;
        assert_eq!(script.encoding, model::StringEncoding::Latin1);
        assert_eq!(script.string, "caf\u{e9}\r\n");

        let out_path = dir.join("out.vbs");
        write_script_file(&out_path, &script)?;
        assert_eq!(std::fs::read(&out_path)?, latin1_script);
        Ok(())
    }

    #[test]
    #[cfg(not(target_family = "wasm"))]
    fn test_importvbs_extractvbs_latin1_roundtrip() -> io::Result<()> {
        let dir: PathBuf = testdir!();
        let test_vpx_path = dir.join("test.vpx");
        new_minimal_vpx(&test_vpx_path)?;
        // "cafe" with a latin1 e-acute (0xE9), not valid utf8
        let latin1_script = vec![b'c', b'a', b'f', 0xE9, b'\r', b'\n'];
        let vbs_path = vbs_path_for(&test_vpx_path);
        std::fs::write(&vbs_path, &latin1_script)?;
        importvbs(&test_vpx_path, None)?;

        let vpx = super::read(&test_vpx_path)?;
        assert_eq!(vpx.gamedata.code.encoding, model::StringEncoding::Latin1);

        std::fs::remove_file(&vbs_path)?;
        extractvbs(&test_vpx_path, None, false)?;
        let extracted = std::fs::read(&vbs_path)?;
        assert_eq!(extracted, latin1_script);
        Ok(())
    }

    #[test]
    #[cfg(not(target_family = "wasm"))]
    fn test_extractvbs_empty_file() {
        let dir: PathBuf = testdir!();
        let test_vpx_path = dir.join("test.vpx");
        // make an empty file
        File::create(&test_vpx_path).unwrap();
        let result = extractvbs(&test_vpx_path, None, false);
        let script_path = vbs_path_for(&test_vpx_path);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().to_string(),
            "Invalid CFB file (0 bytes is too small)",
        );
        assert!(!script_path.exists());
    }

    #[test]
    #[cfg(not(target_family = "wasm"))]
    fn test_verify_empty_file() {
        let dir: PathBuf = testdir!();
        let test_vpx_path = dir.join("test.vpx");
        // make an empty file
        File::create(&test_vpx_path).unwrap();
        let result = verify(&test_vpx_path);
        let script_path = vbs_path_for(&test_vpx_path);
        assert_eq!(
            result,
            VerifyResult::Failed(
                test_vpx_path.clone(),
                format!(
                    "Failed to read VPX file {}: Invalid CFB file (0 bytes is too small)",
                    test_vpx_path.display()
                )
            ),
        );
        assert!(!script_path.exists());
    }

    /// A file that accepts the first `budget` bytes written and fails every
    /// write after that.
    struct FailingFile {
        inner: Cursor<Vec<u8>>,
        budget: usize,
    }

    impl Read for FailingFile {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.inner.read(buf)
        }
    }

    impl Seek for FailingFile {
        fn seek(&mut self, pos: io::SeekFrom) -> io::Result<u64> {
            self.inner.seek(pos)
        }
    }

    impl Write for FailingFile {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if buf.len() > self.budget {
                return Err(io::Error::other("disk full"));
            }
            self.budget -= buf.len();
            self.inner.write(buf)
        }

        fn flush(&mut self) -> io::Result<()> {
            self.inner.flush()
        }
    }

    #[test]
    fn write_stream_returns_the_error_of_a_small_write() -> io::Result<()> {
        let mut comp = CompoundFile::create(Cursor::new(Vec::new()))?;
        comp.create_storage("/GameStg")?;
        comp.flush()?;
        let bytes = comp.into_inner().into_inner();

        // Measure what creating the empty stream writes, then allow exactly
        // that, so only writing the stream's data fails.
        let file = FailingFile {
            inner: Cursor::new(bytes.clone()),
            budget: usize::MAX,
        };
        let mut comp = CompoundFile::open(file)?;
        comp.create_stream("/GameStg/Version")?;
        let budget = usize::MAX - comp.into_inner().budget;

        let file = FailingFile {
            inner: Cursor::new(bytes),
            budget,
        };
        let mut comp = CompoundFile::open(file)?;
        let result = write_stream(&mut comp, "/GameStg/Version", &[1, 2, 3, 4]);
        assert_eq!(
            result.map_err(|e| e.to_string()),
            Err("disk full".to_string())
        );
        Ok(())
    }
}
