use std::num::ParseIntError;
use std::path::PathBuf;
use std::{
    cmp,
    fmt::Display,
    io::{self, Read, Seek, Write},
    path::{MAIN_SEPARATOR_STR, Path},
};

use crate::vpx::le::{ReadLe, WriteLe};
use cfb::{CompoundFile, Stream};

/// The file format version of a table.
///
/// vpinball writes its `CURRENT_FILE_FORMAT_VERSION`
/// (`src/core/vpversion.h`) as a little endian `u32` when it saves a
/// table, and reads it back before anything else to know how to parse
/// the rest. The number is the release version with the dots removed:
/// 10.7.2 is 1072 and 10.8.1 is 1081. Versions 601 and 1000 were written
/// by the VP10 beta builds of 2013 to 2015. vpinball refuses files
/// below 100 (Tech Beta 3 and older) and warns when a file is newer
/// than itself. Displays as `10.81`. Default: 1080.
///
/// Stream `GameStg/Version`
#[derive(Debug, Clone, PartialEq)]
pub struct Version(u32);

impl Version {
    /// Parses the number form of a version, for example `1080`; the
    /// inverse of [`Version::to_u32_string`].
    ///
    /// # Errors
    ///
    /// Fails when `version` is not an unsigned decimal integer.
    pub fn parse(version: &str) -> Result<Version, ParseIntError> {
        // TODO can we make more precise assumptions about the format?
        let version = version.parse::<u32>()?;
        Ok(Version(version))
    }

    /// The version as its decimal number, for example `1080`, as opposed
    /// to the `10.8` of `Display`.
    pub fn to_u32_string(&self) -> String {
        self.0.to_string()
    }
}

impl Default for Version {
    fn default() -> Self {
        Version(1080)
    }
}

impl Version {
    /// A version from its number, for example 1081 for 10.8.1.
    pub fn new(version: u32) -> Self {
        Version(version)
    }

    /// The version number as stored in the file, for example 1081.
    pub fn u32(&self) -> u32 {
        self.0
    }

    fn version_float(&self) -> f32 {
        (self.0 as f32) / 100f32
    }
}
impl Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let version_float = self.version_float();
        write!(f, "{version_float}")
    }
}
impl From<Version> for u32 {
    fn from(val: Version) -> Self {
        val.0
    }
}
impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

fn vpx_version_path() -> PathBuf {
    Path::new(MAIN_SEPARATOR_STR)
        .join("GameStg")
        .join("Version")
}

pub(crate) fn read_version<F: Read + Seek>(comp: &mut CompoundFile<F>) -> io::Result<Version> {
    let version_path = vpx_version_path();
    let mut stream = comp.open_stream(version_path)?;
    read_version_data(&mut stream)
}

pub(crate) fn write_version<F: Read + Write + Seek>(
    comp: &mut CompoundFile<F>,
    version: &Version,
) -> io::Result<()> {
    // we expect GameStg to exist
    let version_path = vpx_version_path();
    let mut stream = comp.create_stream(version_path)?;
    write_version_data(version, &mut stream)?;
    stream.flush()
}

fn read_version_data<F: Read + Seek>(stream: &mut Stream<F>) -> io::Result<Version> {
    let version = stream.read_u32_le()?;
    Ok(Version(version))
}

fn write_version_data<F: Read + Write + Seek>(
    version: &Version,
    stream: &mut Stream<F>,
) -> io::Result<()> {
    stream.write_u32_le(version.0)?;
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    use pretty_assertions::assert_eq;
    use testresult::TestResult;

    #[test]
    pub fn test_parse_invalid() {
        let version_string = "invalid";
        let parsed_version = Version::parse(version_string);
        assert!(parsed_version.is_err());
        let message = parsed_version.unwrap_err().to_string();
        assert_eq!(message, "invalid digit found in string");
    }

    #[test]
    pub fn test_to_string_parse() -> TestResult {
        let version = Version::new(1080);
        let version_string = version.to_u32_string();
        let parsed_version = Version::parse(&version_string)?;
        assert_eq!(version, parsed_version);
        Ok(())
    }

    #[test]
    pub fn test_parse_to_string() -> TestResult {
        let version_string = "1080";
        let parsed_version = Version::parse(version_string)?;
        let version_string2 = parsed_version.to_u32_string();
        assert_eq!(version_string, version_string2);
        Ok(())
    }
}
