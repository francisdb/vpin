# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.44.0](https://github.com/francisdb/vpin/compare/v0.43.1...v0.44.0) - 2026-12-21

### Added

- *(gate)* add the wire height scale ([#635](https://github.com/francisdb/vpin/pull/635))

## [0.43.1](https://github.com/francisdb/vpin/compare/v0.43.0...v0.43.1) - 2026-12-15

### Fixed

- return write errors of small streams ([#629](https://github.com/francisdb/vpin/pull/629))

### Other

- *(deps)* bump taiki-e/install-action from 2.90.13 to 2.91.0 ([#631](https://github.com/francisdb/vpin/pull/631))
- *(deps)* update cfb requirement from 0.16.0 to 0.17.0 ([#630](https://github.com/francisdb/vpin/pull/630))
- *(deps)* update walkdir requirement from 2.5.0 to 3.1.0 ([#632](https://github.com/francisdb/vpin/pull/632))

## [0.43.0](https://github.com/francisdb/vpin/compare/v0.42.0...v0.43.0) - 2026-12-08

### Added

- *(light)* add the light radius ([#627](https://github.com/francisdb/vpin/pull/627))

### Other

- *(deps)* bump taiki-e/install-action from 2.90.11 to 2.90.13 ([#626](https://github.com/francisdb/vpin/pull/626))

## [0.42.0](https://github.com/francisdb/vpin/compare/v0.41.1...v0.42.0) - 2026-12-03

### Added

- *(audit)* add the checks of the vpinball 10.9 table audit ([#624](https://github.com/francisdb/vpin/pull/624))
- *(audit)* report primitive meshes vpinball drops at load ([#623](https://github.com/francisdb/vpin/pull/623))

### Fixed

- *(audit)* name the vpinball version in the 10.9 findings ([#625](https://github.com/francisdb/vpin/pull/625))
- *(obj)* validate mesh files when assembling a table ([#622](https://github.com/francisdb/vpin/pull/622))
- *(partgroup)* [**breaking**] renumber the space reference like vpinball 10.9 ([#621](https://github.com/francisdb/vpin/pull/621))

### Other

- *(deps)* bump taiki-e/install-action from 2.90.2 to 2.90.11 ([#619](https://github.com/francisdb/vpin/pull/619))

## [0.41.1](https://github.com/francisdb/vpin/compare/v0.41.0...v0.41.1) - 2026-11-15

### Fixed

- *(vpz)* convert pack mesh units like vpinball ([#615](https://github.com/francisdb/vpin/pull/615))
- *(vpz)* drop the legacy image md5 in conversions ([#614](https://github.com/francisdb/vpin/pull/614))

## [0.41.0](https://github.com/francisdb/vpin/compare/v0.40.2...v0.41.0) - 2026-11-15

### Added

- read and write the table physics profile ([#613](https://github.com/francisdb/vpin/pull/613))

### Other

- *(deps)* bump taiki-e/install-action from 2.88.1 to 2.90.2 ([#611](https://github.com/francisdb/vpin/pull/611))
- *(deps)* update cfb requirement from 0.15.0 to 0.16.0 ([#610](https://github.com/francisdb/vpin/pull/610))

## [0.40.2](https://github.com/francisdb/vpin/compare/v0.40.1...v0.40.2) - 2026-11-06

### Fixed

- update opus-rs to 0.1.41, take the pre-skip from the encoder ([#607](https://github.com/francisdb/vpin/pull/607))

## [0.40.1](https://github.com/francisdb/vpin/compare/v0.40.0...v0.40.1) - 2026-11-03

### Added

- *(wasm)* forward library warnings to a log callback ([#606](https://github.com/francisdb/vpin/pull/606))

### Fixed

- *(expanded)* warn about unknown keys when reading the extracted JSON ([#605](https://github.com/francisdb/vpin/pull/605))
- *(expanded)* name every derived mesh <stem>[-<part>]-generated.obj ([#603](https://github.com/francisdb/vpin/pull/603))
- *(vpz)* carry the state source link of flashers, lights, primitives and triggers ([#602](https://github.com/francisdb/vpin/pull/602))
- *(sound)* reject sound offsets outside -100..100 in the JSON ([#600](https://github.com/francisdb/vpin/pull/600))

## [0.40.0](https://github.com/francisdb/vpin/compare/v0.39.3...v0.40.0) - 2026-11-03

### Fixed

- *(sound)* [**breaking**] keep sound volume, balance and fade offsets signed ([#599](https://github.com/francisdb/vpin/pull/599))
- *(vpz)* convert legacy sounds centered, like vpinball ([#597](https://github.com/francisdb/vpin/pull/597))

## [0.39.3](https://github.com/francisdb/vpin/compare/v0.39.2...v0.39.3) - 2026-11-03

### Added

- *(fix)* re-encode FLAC sounds as Opus too ([#596](https://github.com/francisdb/vpin/pull/596))
- *(fix)* re-encode PCM WAV sounds as Opus behind the opus feature ([#594](https://github.com/francisdb/vpin/pull/594))

### Other

- *(deps)* bump taiki-e/install-action from 2.87.31 to 2.88.1 ([#595](https://github.com/francisdb/vpin/pull/595))
- *(deps)* bump taiki-e/install-action from 2.87.29 to 2.87.31 ([#591](https://github.com/francisdb/vpin/pull/591))
- *(deps)* bump Swatinem/rust-cache from 2.9.2 to 2.9.3 ([#592](https://github.com/francisdb/vpin/pull/592))

## [0.39.2](https://github.com/francisdb/vpin/compare/v0.39.1...v0.39.2) - 2026-10-26

### Fixed

- clamp builtin primitive sides to 3..=100 like vpinball ([#590](https://github.com/francisdb/vpin/pull/590))

### Other

- *(deps)* bump taiki-e/install-action from 2.87.27 to 2.87.29 ([#588](https://github.com/francisdb/vpin/pull/588))

## [0.39.1](https://github.com/francisdb/vpin/compare/v0.39.0...v0.39.1) - 2026-10-14

### Other

- *(deps)* drop the nom dev-dependency ([#587](https://github.com/francisdb/vpin/pull/587))
- *(deps)* update zip requirement from 8.6.0 to 9.0.1 ([#584](https://github.com/francisdb/vpin/pull/584))
- *(deps)* update proptest-derive requirement from 0.8.0 to 0.9.0 ([#583](https://github.com/francisdb/vpin/pull/583))
- *(deps)* bump taiki-e/install-action from 2.87.22 to 2.87.27 ([#582](https://github.com/francisdb/vpin/pull/582))

## [0.39.0](https://github.com/francisdb/vpin/compare/v0.38.4...v0.39.0) - 2026-10-12

### Added

- add the state link of lights, triggers, flashers and primitives ([#577](https://github.com/francisdb/vpin/pull/577))
- *(fix)* store the gain vpinball applies to a downmixed playfield sound ([#579](https://github.com/francisdb/vpin/pull/579))

### Fixed

- *(ci)* enable getrandom 0.4's wasm_js backend for the wasm tests ([#578](https://github.com/francisdb/vpin/pull/578))

### Other

- follow vpinball dropping the AgX punchy tone mapper ([#581](https://github.com/francisdb/vpin/pull/581))

## [0.38.4](https://github.com/francisdb/vpin/compare/v0.38.3...v0.38.4) - 2026-10-07

### Added

- *(fix)* scale images down for devices with a texture size limit ([#574](https://github.com/francisdb/vpin/pull/574))

## [0.38.3](https://github.com/francisdb/vpin/compare/v0.38.2...v0.38.3) - 2026-10-06

### Fixed

- write the stream counters from the table's lists ([#570](https://github.com/francisdb/vpin/pull/570))

## [0.38.2](https://github.com/francisdb/vpin/compare/v0.38.1...v0.38.2) - 2026-10-06

### Added

- *(fix)* downmix stereo playfield sounds to vpinball's mono ([#569](https://github.com/francisdb/vpin/pull/569))
- *(audit)* report stereo FLAC, Ogg and MP3 playfield sounds ([#568](https://github.com/francisdb/vpin/pull/568))
- *(fix)* give backglass marker sounds a .wav path ([#565](https://github.com/francisdb/vpin/pull/565))

### Other

- *(fix)* rename add_wav_extensions to rename_backglass_marker_sounds ([#567](https://github.com/francisdb/vpin/pull/567))
- *(deps)* bump taiki-e/install-action from 2.87.15 to 2.87.22 ([#562](https://github.com/francisdb/vpin/pull/562))

## [0.38.1](https://github.com/francisdb/vpin/compare/v0.38.0...v0.38.1) - 2026-10-06

### Fixed

- *(vpz)* write a zip only for a .vpz name ([#563](https://github.com/francisdb/vpin/pull/563))

## [0.38.0](https://github.com/francisdb/vpin/compare/v0.37.4...v0.38.0) - 2026-10-05

### Added

- *(vpz)* read what describes a pack without decoding it ([#561](https://github.com/francisdb/vpin/pull/561))
- read and compute the table MAC ([#560](https://github.com/francisdb/vpin/pull/560))
- *(audit)* report sound paths without extension as their own finding ([#559](https://github.com/francisdb/vpin/pull/559))
- *(vpz)* convert a pack to the vpx table vpinball saves ([#555](https://github.com/francisdb/vpin/pull/555))
- *(export)* primitive animation frames as glTF morph targets and animation ([#554](https://github.com/francisdb/vpin/pull/554))
- *(vpz)* convert a vpx table to the pack vpinball saves ([#553](https://github.com/francisdb/vpin/pull/553))
- *(vpz)* read and write the vpinball VPZ table pack ([#550](https://github.com/francisdb/vpin/pull/550))

### Fixed

- *(vpz)* write unit length normals in pack meshes ([#558](https://github.com/francisdb/vpin/pull/558))
- *(export)* pass the official glTF validator ([#556](https://github.com/francisdb/vpin/pull/556))
- *(vpz)* write packs byte for byte as vpinball does ([#552](https://github.com/francisdb/vpin/pull/552))

### Other

- [**breaking**] extract primitive meshes as OBJ only ([#548](https://github.com/francisdb/vpin/pull/548))

## [0.37.4](https://github.com/francisdb/vpin/compare/v0.37.3...v0.37.4) - 2026-10-03

### Added

- *(fix)* re-encode PCM WAV sounds as FLAC, opt-in ([#545](https://github.com/francisdb/vpin/pull/545))

## [0.37.3](https://github.com/francisdb/vpin/compare/v0.37.2...v0.37.3) - 2026-09-28

### Added

- *(audit)* name the format and size of a large screenshot ([#542](https://github.com/francisdb/vpin/pull/542))
- audit the screenshot by use and convert a png one to webp ([#540](https://github.com/francisdb/vpin/pull/540))

## [0.37.2](https://github.com/francisdb/vpin/compare/v0.37.1...v0.37.2) - 2026-09-28

### Added

- *(audit)* report a color grade LUT stored in a lossy format
- *(fix)* report the images the webp converters leave alone
- *(audit)* check the content of sounds stored as files
- *(audit)* check image content against its name and readability
- *(fix)* re-encode tga images as webp on the parsed table
- *(fix)* re-encode png images as webp on the parsed table
- *(fix)* convert bitmap images to webp on the parsed table ([#414](https://github.com/francisdb/vpin/pull/414))
- *(fix)* add the fix module with drop_unused_fonts ([#526](https://github.com/francisdb/vpin/pull/526))

### Fixed

- *(images)* keep sniffing the content of an image named .tga

### Other

- *(deps)* bump taiki-e/install-action from 2.87.11 to 2.87.15
- *(audit)* split the audit module by area ([#525](https://github.com/francisdb/vpin/pull/525))

## [0.37.1](https://github.com/francisdb/vpin/compare/v0.37.0...v0.37.1) - 2026-09-23

### Added

- *(audit)* report writes to a ball's read-only ID ([#523](https://github.com/francisdb/vpin/pull/523))

### Other

- drop the unused getrandom 0.4 dev-dependency ([#521](https://github.com/francisdb/vpin/pull/521))

## [0.37.0](https://github.com/francisdb/vpin/compare/v0.36.0...v0.37.0) - 2026-09-21

### Added

- *(audit)* report references the file cannot store ([#517](https://github.com/francisdb/vpin/pull/517))

### Fixed

- *(flasher)* [**breaking**] make the stored center optional

### Other

- [**breaking**] model the view setups as an array of ViewSetup ([#516](https://github.com/francisdb/vpin/pull/516))
- [**breaking**] share one PinBinary struct between image blobs and fonts

## [0.36.0](https://github.com/francisdb/vpin/compare/v0.35.0...v0.36.0) - 2026-09-20

### Added

- *(audit)* locate the findings about a name the script declares
- audit primitives whose translucency vpinball discards
- name the game item an audit finding is about

### Fixed

- *(audit)* see the item of a built event through parentheses
- *(audit)* scan the properties of a class
- drop translucency of pre-10.8 primitives without a material in the glb export
- *(audit)* take the parse error position from the parser

### Other

- update vbscript to 0.5.0
- run only the integration test targets in the integration job
- *(audit)* scan the script with the vbscript visitor
- update vbscript to 0.3.1

## [0.35.0](https://github.com/francisdb/vpin/compare/v0.34.1...v0.35.0) - 2026-09-19

### Added

- [**breaking**] read and write the flasher absorb blend mode

### Fixed

- build without warnings when the script-audit or parallel feature is off

### Other

- write the obj texture coordinates with the Zmij shortest formatter
- fail on warnings with the default features, without them and for wasm
- copy less and size buffers up front when reading and writing vpx files
- wavefront-obj-io 0.3.1

## [0.34.1](https://github.com/francisdb/vpin/compare/v0.34.0...v0.34.1) - 2026-09-19

### Fixed

- make the moved json conversions public

## [0.34.0](https://github.com/francisdb/vpin/compare/v0.33.1...v0.34.0) - 2026-09-19

### Added

- [**breaking**] select exported items with a shared item filter
- [**breaking**] report audit findings as severity, code, message and script location
- *(audit)* report script variables that are never used
- *(audit)* tone down static primitives when the script toggles prerendering
- leave dead records out of the extracted json when absent
- make the GameData default follow vpinball's load defaults

### Fixed

- *(audit)* skip playfield references when the playfield mesh is hidden
- *(audit)* skip the font check for DMD textboxes
- read the font style bits as the OLE StdFont format and vpinball define them
- describe duplicate materials as vpinball handles them since its September 2026 fix, and export the last one like vpinball ([#465](https://github.com/francisdb/vpin/pull/465))

### Other

- cfb 0.15.0
- *(deps)* bump taiki-e/install-action from 2.87.5 to 2.87.11
- *(audit)* say when a static primitive in the script is harmless
- replace the fake based round trips with proptest
- keep the moved json conversions crate-private
- move the json conversions next to the types they convert
- drop the file record comments from the json models
- build the expected mesh paths with the platform separator
- cover the derived meshes, animation frames and error paths of the expanded primitives
- round trip every optional game data record through bytes and json
- cover the ball and part group json and every item type in the game item helpers
- document the audit findings, diff types, filesystem and wasm bindings, and guard docs with the missing_docs lint
- document the table info, collection, version, font, color, render probe and value types
- document the game item structs, fields and enums
- document the game data, table, image, sound and material public items
- say vpinball drops duplicate images and sounds of any case at load since September 2026 ([#469](https://github.com/francisdb/vpin/pull/469))
- *(deps)* update dirs requirement from 6.0.0 to 7.0.0 ([#468](https://github.com/francisdb/vpin/pull/468))

## [0.33.1](https://github.com/francisdb/vpin/compare/v0.33.0...v0.33.1) - 2026-09-11

### Other

- compare same data audit assets by length before bytes ([#464](https://github.com/francisdb/vpin/pull/464))
- release v0.33.0 ([#438](https://github.com/francisdb/vpin/pull/438))

## [0.33.0](https://github.com/francisdb/vpin/compare/v0.32.1...v0.33.0) - 2026-09-11

### Added

- audit images and sounds that hold the same data under different names ([#457](https://github.com/francisdb/vpin/pull/457))
- keep the overhang record of spinners saved before October 2015 ([#455](https://github.com/francisdb/vpin/pull/455))
- keep the table elasticity records absent when the file has none ([#451](https://github.com/francisdb/vpin/pull/451))
- keep primitive meshes that early vpinball builds stored uncompressed ([#450](https://github.com/francisdb/vpin/pull/450))
- filter which files an expanded write produces ([#445](https://github.com/francisdb/vpin/pull/445))
- warn about name conflicts vpinball resolves when reading an expanded directory ([#446](https://github.com/francisdb/vpin/pull/446))
- audit lights whose fade speed cannot move the intensity ([#424](https://github.com/francisdb/vpin/pull/424))
- audit game items and collections named like a script keyword, builtin or table global ([#443](https://github.com/francisdb/vpin/pull/443))
- apply vpinball's 31 character name limit when reading an expanded directory ([#440](https://github.com/francisdb/vpin/pull/440))
- reject material names vpinball cannot store when reading an expanded directory ([#437](https://github.com/francisdb/vpin/pull/437))
- warn about game items without a name ([#439](https://github.com/francisdb/vpin/pull/439))
- audit materials that share a name ([#436](https://github.com/francisdb/vpin/pull/436))

### Fixed

- read a sound without the output target byte, as files before April 2015 store it ([#449](https://github.com/francisdb/vpin/pull/449))
- write the material record only when there are materials
- match collection items and part groups by exact name like vpinball ([#444](https://github.com/francisdb/vpin/pull/444))
- keep long material names and references vpinball loads ([#442](https://github.com/francisdb/vpin/pull/442))
- encode strings outside Latin-1 with question marks instead of undefined bytes ([#441](https://github.com/francisdb/vpin/pull/441))

### Other

- set the version to 0.33.0 for the API changes in this release ([#461](https://github.com/francisdb/vpin/pull/461))
- declare the library as lib so release-plz sees a library and checks its API ([#460](https://github.com/francisdb/vpin/pull/460))
- let release-plz check the API against the last release ([#459](https://github.com/francisdb/vpin/pull/459))
- Revert "fix: read a sound without the output target byte, as files before April 2015 store it ([#449](https://github.com/francisdb/vpin/pull/449))"
- Revert "feat: keep the table elasticity records absent when the file has none ([#451](https://github.com/francisdb/vpin/pull/451))"
- round trip one table per file format version from the vpinball history ([#454](https://github.com/francisdb/vpin/pull/454))
- run the integration tests over the freely available tables on every pull request

## [0.32.1](https://github.com/francisdb/vpin/compare/v0.32.0...v0.32.1) - 2026-09-10

### Fixed

- leave the layer visibility of drag points out of the semantic diff too
- leave the editor layer visibility out of the semantic diff

## [0.32.0](https://github.com/francisdb/vpin/compare/v0.31.1...v0.32.0) - 2026-09-09

### Added

- audit static primitives the script refers to ([#418](https://github.com/francisdb/vpin/pull/418))
- audit image records whose stored size differs from the picture ([#423](https://github.com/francisdb/vpin/pull/423))
- audit sounds the script plays or stops that the table does not have ([#426](https://github.com/francisdb/vpin/pull/426))
- audit images, sounds and materials nothing refers to
- audit primitives with a huge mesh ([#421](https://github.com/francisdb/vpin/pull/421))
- audit deprecated VPinMAME controller properties
- audit deprecated table properties used by the script
- audit enabled timers without a handler, and handlers without an item ([#431](https://github.com/francisdb/vpin/pull/431))
- audit script names that hide items, and Rnd without Randomize ([#420](https://github.com/francisdb/vpin/pull/420))
- audit textbox and decal fonts that are neither embedded nor core ([#429](https://github.com/francisdb/vpin/pull/429))
- audit embedded fonts nothing uses ([#417](https://github.com/francisdb/vpin/pull/417))
- tell missing table images with a built-in fallback apart ([#415](https://github.com/francisdb/vpin/pull/415))
- add a semantic diff of two tables ([#412](https://github.com/francisdb/vpin/pull/412))
- [**breaking**] report only mixed script line endings, as a suggestion ([#413](https://github.com/francisdb/vpin/pull/413))

### Fixed

- [**breaking**] report a duplicate name once, with a count ([#425](https://github.com/francisdb/vpin/pull/425))

### Other

- optimize only dependencies in the test profile and run tests once ([#432](https://github.com/francisdb/vpin/pull/432))

## [0.31.1](https://github.com/francisdb/vpin/compare/v0.31.0...v0.31.1) - 2026-09-08

### Other

- build docs and fail on broken links
- document all game item struct fields

## [0.31.0](https://github.com/francisdb/vpin/compare/v0.30.0...v0.31.0) - 2026-09-08

### Added

- add script-level audit checks behind a feature ([#409](https://github.com/francisdb/vpin/pull/409))
- add a table consistency audit ([#403](https://github.com/francisdb/vpin/pull/403))
- add a vpx diff API ([#396](https://github.com/francisdb/vpin/pull/396))

### Fixed

- report a mismatched bitmap extension instead of asserting ([#406](https://github.com/francisdb/vpin/pull/406))
- don't panic in release on a negative quantize input ([#405](https://github.com/francisdb/vpin/pull/405))
- report mesh count mismatches instead of panicking ([#404](https://github.com/francisdb/vpin/pull/404))
- don't panic on a bad font version ([#392](https://github.com/francisdb/vpin/pull/392))

### Other

- explain the deprecated lzw bitmap format
- note the vpinball source for ported modules
- reduce the memory use of the corpus tests ([#407](https://github.com/francisdb/vpin/pull/407))
- *(deps)* bump taiki-e/install-action from 2.87.0 to 2.87.5 ([#402](https://github.com/francisdb/vpin/pull/402))
- [**breaking**] forbid panicking code in the library ([#400](https://github.com/francisdb/vpin/pull/400))
- add fuzz targets for the parse path ([#391](https://github.com/francisdb/vpin/pull/391))
- compare records in place and decompress only when needed ([#399](https://github.com/francisdb/vpin/pull/399))
- run the corpus tests in parallel and report all failures ([#397](https://github.com/francisdb/vpin/pull/397))
- [**breaking**] make the internal biff API crate private ([#395](https://github.com/francisdb/vpin/pull/395))
- drop unused biff reader and writer methods ([#398](https://github.com/francisdb/vpin/pull/398))
- [**breaking**] biff reading returns errors instead of using a failbit ([#393](https://github.com/francisdb/vpin/pull/393))

## [0.30.0](https://github.com/francisdb/vpin/compare/v0.29.0...v0.30.0) - 2026-09-04

### Added

- [**breaking**] keep unknown enum values instead of panicking ([#380](https://github.com/francisdb/vpin/pull/380))
- [**breaking**] rename the table lock methods ([#378](https://github.com/francisdb/vpin/pull/378))
- *(wasm)* add export_obj for whole-table OBJ export ([#377](https://github.com/francisdb/vpin/pull/377))

### Fixed

- flasher world-aligned UVs must not subtract the table origin ([#384](https://github.com/francisdb/vpin/pull/384))
- derived meshes use the actual table dimensions ([#383](https://github.com/francisdb/vpin/pull/383))
- glTF cameras follow the units option ([#382](https://github.com/francisdb/vpin/pull/382))
- open VpxFile from any Read + Seek source ([#374](https://github.com/francisdb/vpin/pull/374))
- hand-edited expanded files fail with errors instead of panics ([#376](https://github.com/francisdb/vpin/pull/376))
- *(gameitem)* warn when reading an unknown game item type
- *(gameitem)* write unknown game item types instead of panicking
- *(mesh)* static ramps and rubbers use 13 ring segments ([#368](https://github.com/francisdb/vpin/pull/368))
- [**breaking**] report corrupt vpx streams as errors instead of panicking ([#371](https://github.com/francisdb/vpin/pull/371))

### Other

- fix the README and expanded module doc ([#390](https://github.com/francisdb/vpin/pull/390))
- drop a stale allow(unused) on calculate_light_range ([#389](https://github.com/francisdb/vpin/pull/389))
- guard the pick_at obj parsing helper like pick_extreme_vertex ([#388](https://github.com/francisdb/vpin/pull/388))
- drop the obsolete module-wide dead_code allow in gamedata ([#387](https://github.com/francisdb/vpin/pull/387))
- box the Primitive variant of GameItemEnum ([#386](https://github.com/francisdb/vpin/pull/386))
- drop the stale DirectB2S / POV claim from the crate doc ([#379](https://github.com/francisdb/vpin/pull/379))
- drop the byteorder dependency ([#373](https://github.com/francisdb/vpin/pull/373))
- compare written vpx against the original ([#369](https://github.com/francisdb/vpin/pull/369))

## [0.29.0](https://github.com/francisdb/vpin/compare/v0.28.2...v0.29.0) - 2026-09-04

### Added

- expose GLB export to wasm, whole table and single mesh ([#367](https://github.com/francisdb/vpin/pull/367))
- [**breaking**] replace convert_to_left_handed with a MeshIoOptions object in wasm mesh I/O ([#366](https://github.com/francisdb/vpin/pull/366))
- make the obj export axis convention selectable ([#363](https://github.com/francisdb/vpin/pull/363))
- add AxisConvention and use it in the gltf export ([#358](https://github.com/francisdb/vpin/pull/358))

### Fixed

- make the gltf export output deterministic ([#359](https://github.com/francisdb/vpin/pull/359))

### Other

- *(deps)* bump taiki-e/install-action from 2.86.5 to 2.87.0 ([#364](https://github.com/francisdb/vpin/pull/364))
- exporter groundwork for the obj axis convention work ([#361](https://github.com/francisdb/vpin/pull/361))

## [0.28.2](https://github.com/francisdb/vpin/compare/v0.28.1...v0.28.2) - 2026-08-27

### Fixed

- tolerate Unicode normalization changes in expanded read ([#356](https://github.com/francisdb/vpin/pull/356))

## [0.28.1](https://github.com/francisdb/vpin/compare/v0.28.0...v0.28.1) - 2026-08-27

### Added

- add read_script_file/write_script_file helpers

### Fixed

- extractvbs/importvbs preserve original script bytes

## [0.28.0](https://github.com/francisdb/vpin/compare/v0.27.0...v0.28.0) - 2026-08-25

### Other

- add msrv check job
- [**breaking**] raise MSRV to 1.98
- *(deps)* bump wavefront-obj-io from 0.2.0 to 0.3.0
- *(deps)* bump taiki-e/install-action from 2.85.5 to 2.86.5 ([#349](https://github.com/francisdb/vpin/pull/349))
- *(deps)* bump Swatinem/rust-cache from 2.9.1 to 2.9.2 ([#346](https://github.com/francisdb/vpin/pull/346))
- drop unused itoa dependency ([#350](https://github.com/francisdb/vpin/pull/350))
- pin clippy job toolchain so new stable releases don't break CI
- apply clippy 1.98 as_chunks suggestions
- *(deps)* bump taiki-e/install-action from 2 to 2.85.5 ([#344](https://github.com/francisdb/vpin/pull/344))

## [0.27.0](https://github.com/francisdb/vpin/compare/v0.26.10...v0.27.0) - 2026-07-27

### Fixed

- handle wav chunks that come before the fmt chunk ([#341](https://github.com/francisdb/vpin/pull/341))
- [**breaking**] derive wav cbSize presence from the fmt chunk size ([#340](https://github.com/francisdb/vpin/pull/340))

### Other

- resolve the wasm-bindgen cli version from cargo ([#343](https://github.com/francisdb/vpin/pull/343))
- install wasmtime and wasm-bindgen as prebuilt binaries ([#342](https://github.com/francisdb/vpin/pull/342))
- *(deps)* bump actions/setup-node from 6 to 7 ([#338](https://github.com/francisdb/vpin/pull/338))

## [0.26.10](https://github.com/francisdb/vpin/compare/v0.26.9...v0.26.10) - 2026-07-18

### Fixed

- handle unknown GateType values instead of panicking ([#335](https://github.com/francisdb/vpin/pull/335))

### Other

- fix clippy redundant reference warnings
- *(deps)* bump actions/checkout from 6 to 7 ([#332](https://github.com/francisdb/vpin/pull/332))

## [0.26.9](https://github.com/francisdb/vpin/compare/v0.26.8...v0.26.9) - 2026-06-12

### Added

- make the gameitem mesh modules public ([#330](https://github.com/francisdb/vpin/pull/330))

## [0.26.8](https://github.com/francisdb/vpin/compare/v0.26.7...v0.26.8) - 2026-06-11

### Added

- make material physics properties public

## [0.26.7](https://github.com/francisdb/vpin/compare/v0.26.6...v0.26.7) - 2026-06-10

### Fixed

- preserve vertex bytes that obj text cannot represent ([#326](https://github.com/francisdb/vpin/pull/326))
- make the obj V texture coordinate flip lossless ([#324](https://github.com/francisdb/vpin/pull/324))

### Other

- name the byte preservation decision
- start the flipped V precision search at an estimate

## [0.26.6](https://github.com/francisdb/vpin/compare/v0.26.5...v0.26.6) - 2026-06-10

### Fixed

- make internal_name optional when reading sounds.json ([#322](https://github.com/francisdb/vpin/pull/322))

## [0.26.5](https://github.com/francisdb/vpin/compare/v0.26.4...v0.26.5) - 2026-06-02

### Added

- expose spinner mesh module ([#320](https://github.com/francisdb/vpin/pull/320))

## [0.26.4](https://github.com/francisdb/vpin/compare/v0.26.3...v0.26.4) - 2026-05-30

### Added

- make the mesh module public ([#319](https://github.com/francisdb/vpin/pull/319))

### Other

- *(deps)* update weezl requirement from 0.1.12 to 0.2.1 ([#317](https://github.com/francisdb/vpin/pull/317))

## [0.26.3](https://github.com/francisdb/vpin/compare/v0.26.2...v0.26.3) - 2026-05-14

### Added

- *(obj)* include plunger meshes by default ([#316](https://github.com/francisdb/vpin/pull/316))

### Fixed

- *(mesh)* match vpinball plunger geometry ([#314](https://github.com/francisdb/vpin/pull/314))

## [0.26.2](https://github.com/francisdb/vpin/compare/v0.26.1...v0.26.2) - 2026-05-14

### Other

- disable rust-cache cache-bin to fix macOS build ([#312](https://github.com/francisdb/vpin/pull/312))
- *(filesystem)* move buffering policy into FileSystem trait ([#311](https://github.com/francisdb/vpin/pull/311))
- *(expanded)* buffer JSON writes and flush explicitly ([#308](https://github.com/francisdb/vpin/pull/308))

## [0.26.1](https://github.com/francisdb/vpin/compare/v0.26.0...v0.26.1) - 2026-05-13

### Added

- *(gameitem)* expose image/material/visibility accessors on GameItemEnum ([#306](https://github.com/francisdb/vpin/pull/306))

### Fixed

- *(export)* apply pre-10.8 playfield-visibility override on export ([#304](https://github.com/francisdb/vpin/pull/304))

## [0.26.0](https://github.com/francisdb/vpin/compare/v0.25.0...v0.26.0) - 2026-05-08

### Added

- *(wasm)* obj_to_mesh / mesh_to_obj / generate_builtin_primitive
- *(vpx)* port Primitive::CalculateBuiltinOriginal to Rust ([#302](https://github.com/francisdb/vpin/pull/302))
- *(vpx)* [**breaking**] configurable output units for OBJ and glTF export ([#299](https://github.com/francisdb/vpin/pull/299))
- [**breaking**] full table obj export ([#296](https://github.com/francisdb/vpin/pull/296))

### Fixed

- *(vpx)* apply primitive position after scale + rotation in OBJ export ([#300](https://github.com/francisdb/vpin/pull/300))
- *(vpx)* vpinball mesh-generation parity for ramps, rubbers and walls ([#297](https://github.com/francisdb/vpin/pull/297))

### Other

- *(vpx)* [**breaking**] type Primitive AABB fields as Vertex3D ([#303](https://github.com/francisdb/vpin/pull/303))
- *(vpx)* document Primitive fields with BIFF tags and caveats ([#301](https://github.com/francisdb/vpin/pull/301))

## [0.25.0](https://github.com/francisdb/vpin/compare/v0.24.0...v0.25.0) - 2026-05-06

### Added

- *(vpx)* [**breaking**] match vpinball OBJ format and accept Blender-style input ([#293](https://github.com/francisdb/vpin/pull/293))

### Other

- add crates.io, docs.rs and npm badges to README ([#291](https://github.com/francisdb/vpin/pull/291))
- depend on published wavefront-obj-io crate ([#290](https://github.com/francisdb/vpin/pull/290))

## [0.24.0](https://github.com/francisdb/vpin/compare/v0.23.6...v0.24.0) - 2026-05-04

### Added

- *(vpx)* add VpxFile gamedata write + lock helpers ([#287](https://github.com/francisdb/vpin/pull/287))

### Other

- *(vpx)* [**breaking**] drop VpxFile::toggle_lock ([#289](https://github.com/francisdb/vpin/pull/289))

## [0.23.6](https://github.com/francisdb/vpin/compare/v0.23.5...v0.23.6) - 2026-05-03

### Fixed

- *(clippy)* satisfy clippy 1.95 collapsible_match

### Other

- explain Light TimerInterval lamp-number convention
- *(deps)* update md2 requirement from 0.10.2 to 0.11.0 ([#283](https://github.com/francisdb/vpin/pull/283))
- *(deps)* update testdir requirement from 0.9.3 to 0.10.0 ([#281](https://github.com/francisdb/vpin/pull/281))

## [0.23.5](https://github.com/francisdb/vpin/compare/v0.23.4...v0.23.5) - 2026-03-19

### Added

- *(flasher)* add render style enums and improve docs ([#280](https://github.com/francisdb/vpin/pull/280))

### Other

- *(deps)* bump Swatinem/rust-cache from 2.8.2 to 2.9.1 ([#278](https://github.com/francisdb/vpin/pull/278))

## [0.23.4](https://github.com/francisdb/vpin/compare/v0.23.3...v0.23.4) - 2026-03-16

### Other

- *(deps)* update fake dependency to 5.1.0

## [0.23.3](https://github.com/francisdb/vpin/compare/v0.23.2...v0.23.3) - 2026-03-16

### Other

- *(deps)* update rand dependency to 0.10 ([#275](https://github.com/francisdb/vpin/pull/275))

## [0.23.2](https://github.com/francisdb/vpin/compare/v0.23.1...v0.23.2) - 2026-02-28

### Fixed

- remove unnecessary warnings for non-PCM wave formats ([#272](https://github.com/francisdb/vpin/pull/272))

## [0.23.1](https://github.com/francisdb/vpin/compare/v0.23.0...v0.23.1) - 2026-02-26

### Fixed

- correct gate timer BIFF writing methods to respect order ([#270](https://github.com/francisdb/vpin/pull/270))

## [0.23.0](https://github.com/francisdb/vpin/compare/v0.22.0...v0.23.0) - 2026-02-26

### Added

- grouping & custom props in glTF export ([#266](https://github.com/francisdb/vpin/pull/266))
- [**breaking**] json flipper return_ -> return ([#264](https://github.com/francisdb/vpin/pull/264))
- flipper texture for gltf export ([#263](https://github.com/francisdb/vpin/pull/263))
- [**breaking**] refactor timers to avoid duplication ([#261](https://github.com/francisdb/vpin/pull/261))

### Fixed

- wall smoothing ([#267](https://github.com/francisdb/vpin/pull/267))
- ensure vertex normals consistency with geometric face normals after glTF transform ([#265](https://github.com/francisdb/vpin/pull/265))

### Other

- add incandescent light example ([#269](https://github.com/francisdb/vpin/pull/269))
- lighting documentation ([#268](https://github.com/francisdb/vpin/pull/268))

## [0.22.0](https://github.com/francisdb/vpin/compare/v0.21.1...v0.22.0) - 2026-02-25

### Added

- ramp surface height interpolation
- [**breaking**] light insert mesh
- add support for exporting invisible items in glTF/GLB ([#258](https://github.com/francisdb/vpin/pull/258))
- proper translate for gltf ([#254](https://github.com/francisdb/vpin/pull/254))
- gltf export ([#251](https://github.com/francisdb/vpin/pull/251))
- better transparent pixels check

### Fixed

- ramp mesh smoothing ([#257](https://github.com/francisdb/vpin/pull/257))

### Other

- document light related fields

## [0.21.1](https://github.com/francisdb/vpin/compare/v0.21.0...v0.21.1) - 2026-02-16

### Added

- part group order warnings ([#249](https://github.com/francisdb/vpin/pull/249))

### Fixed

- update DILI handling to use quantization ([#246](https://github.com/francisdb/vpin/pull/246))

## [0.21.0](https://github.com/francisdb/vpin/compare/v0.20.15...v0.21.0) - 2026-02-14

### Added

- [**breaking**] force major version bump after adding mesh generation
- convert vpx to glb (gltf) ([#231](https://github.com/francisdb/vpin/pull/231))
- add GLTF format support for mesh extraction and reading ([#229](https://github.com/francisdb/vpin/pull/229))

### Other

- add missing ignores on integration test ([#243](https://github.com/francisdb/vpin/pull/243))
- cfb 0.14.0 ([#242](https://github.com/francisdb/vpin/pull/242))

## [0.20.15](https://github.com/francisdb/vpin/compare/v0.20.14...v0.20.15) - 2026-02-06

### Other

- log warn instead of tracing warn

## [0.20.14](https://github.com/francisdb/vpin/compare/v0.20.13...v0.20.14) - 2026-02-06

### Added

- add validation for material conversion and log discrepancies ([#224](https://github.com/francisdb/vpin/pull/224))

### Other

- update description to reflect removal of directb2s
- remove unneeded dependencies ([#227](https://github.com/francisdb/vpin/pull/227))
- directb2s code moved to separate repo ([#225](https://github.com/francisdb/vpin/pull/225))

## [0.20.13](https://github.com/francisdb/vpin/compare/v0.20.12...v0.20.13) - 2026-02-06

### Fixed

- correct playfield reflection strength quantization ([#222](https://github.com/francisdb/vpin/pull/222))

## [0.20.12](https://github.com/francisdb/vpin/compare/v0.20.11...v0.20.12) - 2026-02-06

### Fixed

- warn for invalid bool ([#220](https://github.com/francisdb/vpin/pull/220))
- *(json)* correct type fields from type_ to type ([#218](https://github.com/francisdb/vpin/pull/218))

## [0.20.11](https://github.com/francisdb/vpin/compare/v0.20.10...v0.20.11) - 2026-01-29

### Added

- improve directory listing ([#213](https://github.com/francisdb/vpin/pull/213))

### Other

- split up expanded module ([#211](https://github.com/francisdb/vpin/pull/211))

## [0.20.10](https://github.com/francisdb/vpin/compare/v0.20.9...v0.20.10) - 2026-01-28

### Other

- switch flate2 dependency to use zlib-rs feature ([#209](https://github.com/francisdb/vpin/pull/209))

## [0.20.9](https://github.com/francisdb/vpin/compare/v0.20.8...v0.20.9) - 2026-01-28

### Added

- add GLB format support for VPX extraction ([#205](https://github.com/francisdb/vpin/pull/205))
- directb2s cargo feature and update documentation ([#207](https://github.com/francisdb/vpin/pull/207))
- switch to f32 precision in OBJ file handling ([#206](https://github.com/francisdb/vpin/pull/206))

### Other

- update cfb dependency to version 0.13.0
- Revert "chore: release v0.20.9 ([#203](https://github.com/francisdb/vpin/pull/203))"
- release v0.20.9 ([#203](https://github.com/francisdb/vpin/pull/203))
- vertex compression and add tracing instrumentation ([#204](https://github.com/francisdb/vpin/pull/204))
- *(deps)* update quick-xml requirement from 0.38.4 to 0.39.0 ([#187](https://github.com/francisdb/vpin/pull/187))
- set cfb buffer sizes ([#193](https://github.com/francisdb/vpin/pull/193))

## [0.20.8](https://github.com/francisdb/vpin/compare/v0.20.7...v0.20.8) - 2026-01-20

### Other

- add support for 2 more image file formats
- running integration tests in memory ([#202](https://github.com/francisdb/vpin/pull/202))
- select specific image format features ([#200](https://github.com/francisdb/vpin/pull/200))

## [0.20.7](https://github.com/francisdb/vpin/compare/v0.20.6...v0.20.7) - 2026-01-20

### Other

- update npm package references

## [0.20.6](https://github.com/francisdb/vpin/compare/v0.20.5...v0.20.6) - 2026-01-20

### Other

- update Node.js version to 24 for OICD compatibility

## [0.20.5](https://github.com/francisdb/vpin/compare/v0.20.4...v0.20.5) - 2026-01-20

### Other

- update README with links to npm package
- allow triggering further workflow runs

## [0.20.4](https://github.com/francisdb/vpin/compare/v0.20.3...v0.20.4) - 2026-01-20

### Added

- add wasm support for web editor ([#188](https://github.com/francisdb/vpin/pull/188))

### Other

- wasm publishing to rpm repo
- *(deps)* bump actions/setup-node from 4 to 6 ([#196](https://github.com/francisdb/vpin/pull/196))
- wasm tests ([#195](https://github.com/francisdb/vpin/pull/195))

## [0.20.3](https://github.com/francisdb/vpin/compare/v0.20.2...v0.20.3) - 2026-01-14

### Added

- parallel feature (enabled by default) ([#191](https://github.com/francisdb/vpin/pull/191))

## [0.20.2](https://github.com/francisdb/vpin/compare/v0.20.1...v0.20.2) - 2026-01-14

### Other

- move fake dummy derive to dev-dependencies ([#189](https://github.com/francisdb/vpin/pull/189))

## [0.20.1](https://github.com/francisdb/vpin/compare/v0.20.0...v0.20.1) - 2026-01-02

### Other

- macro for implementing shared attributes ([#186](https://github.com/francisdb/vpin/pull/186))
- improve image dimensions warning ([#184](https://github.com/francisdb/vpin/pull/184))

## [0.20.0](https://github.com/francisdb/vpin/compare/v0.19.1...v0.20.0) - 2025-12-30

### Other

- optional editor_layer, unpadded vertex3d, optional gamedata fields ([#183](https://github.com/francisdb/vpin/pull/183))
- add support for ball element in 10.8.1 ([#181](https://github.com/francisdb/vpin/pull/181))

## [0.19.1](https://github.com/francisdb/vpin/compare/v0.19.0...v0.19.1) - 2025-12-17

### Added

- multithreaded obj writing ([#180](https://github.com/francisdb/vpin/pull/180))

### Fixed

- sanitize not symmetric ([#178](https://github.com/francisdb/vpin/pull/178))

## [0.19.0](https://github.com/francisdb/vpin/compare/v0.18.7...v0.19.0) - 2025-12-14

### Other

- add PMSK, MD5H, and CLBH. Move LAYR/LANR before GRUP. ([#174](https://github.com/francisdb/vpin/pull/174))
- replace actions/cache with Swatinem/rust-cache
- update toolchain action to dtolnay/rust-toolchain
- weekly integration test build ([#175](https://github.com/francisdb/vpin/pull/175))

## [0.18.7](https://github.com/francisdb/vpin/compare/v0.18.6...v0.18.7) - 2025-12-11

### Other

- update read/write of reel_count, motor_steps, digit_range as floats ([#173](https://github.com/francisdb/vpin/pull/173))
- remove duplicate import
- *(deps)* bump actions/checkout from 5 to 6 ([#171](https://github.com/francisdb/vpin/pull/171))

## [0.18.6](https://github.com/francisdb/vpin/compare/v0.18.5...v0.18.6) - 2025-11-07

### Added

- logging during assembly ([#167](https://github.com/francisdb/vpin/pull/167))

### Fixed

- sound file name sanitation was only applied for write ([#169](https://github.com/francisdb/vpin/pull/169))
- image file name sanitation was only applied for write ([#168](https://github.com/francisdb/vpin/pull/168))
- sounds without extension handling ([#165](https://github.com/francisdb/vpin/pull/165))

## [0.18.5](https://github.com/francisdb/vpin/compare/v0.18.4...v0.18.5) - 2025-11-05

### Fixed

- correct flipper exposed fields ([#162](https://github.com/francisdb/vpin/pull/162))

## [0.18.4](https://github.com/francisdb/vpin/compare/v0.18.3...v0.18.4) - 2025-11-05

### Added

- make fields public ([#160](https://github.com/francisdb/vpin/pull/160))

## [0.18.3](https://github.com/francisdb/vpin/compare/v0.18.2...v0.18.3) - 2025-10-23

### Added

- reading a vpx from bytes ([#158](https://github.com/francisdb/vpin/pull/158))

## [0.18.2](https://github.com/francisdb/vpin/compare/v0.18.1...v0.18.2) - 2025-10-21

### Other

- *(deps)* update cfb requirement from 0.11.0 to 0.12.0 ([#157](https://github.com/francisdb/vpin/pull/157))
- *(deps)* update roxmltree requirement from 0.20.0 to 0.21.0 ([#154](https://github.com/francisdb/vpin/pull/154))
- *(deps)* update sanitize-filename requirement from 0.5 to 0.6 ([#155](https://github.com/francisdb/vpin/pull/155))

## [0.18.1](https://github.com/francisdb/vpin/compare/v0.18.0...v0.18.1) - 2025-10-01

### Added

- more logging ([#153](https://github.com/francisdb/vpin/pull/153))

### Other

- add clippy workflow permissions ([#152](https://github.com/francisdb/vpin/pull/152))
- leftover changes ([#150](https://github.com/francisdb/vpin/pull/150))
- set up rust workflow permissions ([#151](https://github.com/francisdb/vpin/pull/151))
- Update Clippy workflow to include pull requests
- reformat
- adds filename sanitation and logging ([#148](https://github.com/francisdb/vpin/pull/148))
- *(deps)* bump actions/checkout from 4 to 5 ([#146](https://github.com/francisdb/vpin/pull/146))
- new clippy rules ([#147](https://github.com/francisdb/vpin/pull/147))
- *(deps)* update cfb requirement from 0.10.0 to 0.11.0 ([#145](https://github.com/francisdb/vpin/pull/145))
- *(deps)* update quick-xml requirement from 0.37.0 to 0.38.0 ([#142](https://github.com/francisdb/vpin/pull/142))
- new clippy rules ([#143](https://github.com/francisdb/vpin/pull/143))

## [0.18.0](https://github.com/francisdb/vpin/compare/v0.17.6...v0.18.0) - 2025-04-09

### Added

- allow image with changed extension ([#141](https://github.com/francisdb/vpin/pull/141))
- primitive mesh handling moved to primitive ([#134](https://github.com/francisdb/vpin/pull/134))
- introduce part_group_name and extra flasher fields ([#136](https://github.com/francisdb/vpin/pull/136))

### Fixed

- *(vpx)* truncate material name for legacy format ([#138](https://github.com/francisdb/vpin/pull/138))

### Other

- reduce image size warning logs ([#140](https://github.com/francisdb/vpin/pull/140))
- revert layer fields order change ([#139](https://github.com/francisdb/vpin/pull/139))

## [0.17.6](https://github.com/francisdb/vpin/compare/v0.17.5...v0.17.6) - 2025-03-10

### Other

- Add table ini filepath from vpx path ([#131](https://github.com/francisdb/vpin/pull/131))

## [0.17.5](https://github.com/francisdb/vpin/compare/v0.17.4...v0.17.5) - 2025-02-21

### Other

- rust edition 2024 (#130)
- Revert "build: rust edition 2024"
- rust edition 2024
- *(deps)* update fake requirement from 3.0.1 to 4.0.0 (#128)

## [0.17.4](https://github.com/francisdb/vpin/compare/v0.17.3...v0.17.4) - 2025-02-12

### Fixed

- guess image file format and fall back to extension (#127)
- *(test)* option random distribution

## [0.17.3](https://github.com/francisdb/vpin/compare/v0.17.2...v0.17.3) - 2025-01-31

### Other

- *(deps)* update nom requirement from 7.1.3 to 8.0.0 (#124)
- *(deps)* update rand requirement from 0.8.5 to 0.9.0 (#125)
- *(deps)* update dirs requirement from 5.0.1 to 6.0.0 (#122)

## [0.17.2](https://github.com/francisdb/vpin/compare/v0.17.1...v0.17.2) - 2024-12-18

### Fixed

- ls should show gameitems (#120)

## [0.17.1](https://github.com/francisdb/vpin/compare/v0.17.0...v0.17.1) - 2024-12-18

### Added

- extractvbs now can write to any vbs path (#118)

## [0.17.0](https://github.com/francisdb/vpin/compare/v0.16.1...v0.17.0) - 2024-12-05

### Other

- *(directb2s)* add missing fields ([#114](https://github.com/francisdb/vpin/pull/114))
- new clippy rules ([#115](https://github.com/francisdb/vpin/pull/115))

## [0.16.1](https://github.com/francisdb/vpin/compare/v0.16.0...v0.16.1) - 2024-11-12

### Other

- *(deps)* dependency updates that dependabot skipped

## [0.16.0](https://github.com/francisdb/vpin/compare/v0.15.6...v0.16.0) - 2024-11-12

### Other

- TonyMcMapface -> AgX ([#111](https://github.com/francisdb/vpin/pull/111))
- *(deps)* update quick-xml requirement from 0.36.0 to 0.37.0 ([#108](https://github.com/francisdb/vpin/pull/108))

## [0.15.6](https://github.com/francisdb/vpin/compare/v0.15.5...v0.15.6) - 2024-09-10

### Fixed

- *(vpx)* io error propagation for extractvbs/verify ([#105](https://github.com/francisdb/vpin/pull/105))

## [0.15.5](https://github.com/francisdb/vpin/compare/v0.15.4...v0.15.5) - 2024-08-28

### Fixed
- *(wav)* handle additional wav headers ([#103](https://github.com/francisdb/vpin/pull/103))

## [0.15.4](https://github.com/francisdb/vpin/compare/v0.15.3...v0.15.4) - 2024-08-16

### Other
- *(deps)* dependency updates that dependabot skipped ([#101](https://github.com/francisdb/vpin/pull/101))
- *(deps)* update quick-xml requirement from 0.35.0 to 0.36.0 ([#100](https://github.com/francisdb/vpin/pull/100))
- *(deps)* update quick-xml requirement from 0.34.0 to 0.35.0 ([#99](https://github.com/francisdb/vpin/pull/99))
- *(deps)* update quick-xml requirement from 0.32.0 to 0.34.0 ([#97](https://github.com/francisdb/vpin/pull/97))

## [0.15.3](https://github.com/francisdb/vpin/compare/v0.15.2...v0.15.3) - 2024-06-19

### Added
- expose gamedata to json ([#95](https://github.com/francisdb/vpin/pull/95))

### Other
- test code cleanup

## [0.15.2](https://github.com/francisdb/vpin/compare/v0.15.1...v0.15.2) - 2024-06-14

### Added
- images to webp ([#92](https://github.com/francisdb/vpin/pull/92))

### Other
- *(deps)* update quick-xml requirement from 0.31.0 to 0.32.0 ([#90](https://github.com/francisdb/vpin/pull/90))

## [0.15.1](https://github.com/francisdb/vpin/compare/v0.15.0...v0.15.1) - 2024-06-09

### Fixed
- timer interval signed ([#88](https://github.com/francisdb/vpin/pull/88))

## [0.15.0](https://github.com/francisdb/vpin/compare/v0.14.5...v0.15.0) - 2024-06-03

### Added
- more/open tonemapper values ([#85](https://github.com/francisdb/vpin/pull/85))

## [0.14.5](https://github.com/francisdb/vpin/compare/v0.14.4...v0.14.5) - 2024-05-28

### Added
- sound output type enum ([#84](https://github.com/francisdb/vpin/pull/84))

### Other
- *(deps)* update roxmltree requirement from 0.19.0 to 0.20.0 ([#82](https://github.com/francisdb/vpin/pull/82))

## [0.14.4](https://github.com/francisdb/vpin/compare/v0.14.3...v0.14.4) - 2024-05-10

### Added
- *(exported)* more redundant img fields removed ([#79](https://github.com/francisdb/vpin/pull/79))

## [0.14.3](https://github.com/francisdb/vpin/compare/v0.14.2...v0.14.3) - 2024-05-09

### Fixed
- *(extracted)* unknown image extension ([#77](https://github.com/francisdb/vpin/pull/77))

## [0.14.2](https://github.com/francisdb/vpin/compare/v0.14.1...v0.14.2) - 2024-05-09

### Added
- *(extracted)* do not write dimensions in json if not needed ([#75](https://github.com/francisdb/vpin/pull/75))

## [0.14.1](https://github.com/francisdb/vpin/compare/v0.14.0...v0.14.1) - 2024-05-09

### Fixed
- *(vpx)* keep alpha channels for rgba bmp ([#73](https://github.com/francisdb/vpin/pull/73))

## [0.14.0](https://github.com/francisdb/vpin/compare/v0.13.0...v0.14.0) - 2024-05-08

### Fixed
- *(vpx)* bmp image export/import ([#69](https://github.com/francisdb/vpin/pull/69))

## [0.13.0](https://github.com/francisdb/vpin/compare/v0.12.0...v0.13.0) - 2024-04-24

### Added
- improve json color fields, add gamedata enums ([#66](https://github.com/francisdb/vpin/pull/66))

### Other
- back to macos-latest ([#67](https://github.com/francisdb/vpin/pull/67))
- pin to macOS-13
- example for programmatic table creation ([#65](https://github.com/francisdb/vpin/pull/65))
- document discord channel

## [0.12.0](https://github.com/francisdb/vpin/compare/v0.11.2...v0.12.0) - 2024-04-19

### Added
- improve enum values json representation ([#61](https://github.com/francisdb/vpin/pull/61))

## [0.11.2](https://github.com/francisdb/vpin/compare/v0.11.1...v0.11.2) - 2024-04-15

### Added
- strict cfb file reading

### Other
- *(deps)* update cfb requirement from 0.9.0 to 0.10.0 ([#60](https://github.com/francisdb/vpin/pull/60))
- also assert eq cfb version/clsid
- add cache for clippy build
- move fmt check to clippy action
- add clippy action ([#58](https://github.com/francisdb/vpin/pull/58))

## [0.11.1](https://github.com/francisdb/vpin/compare/v0.11.0...v0.11.1) - 2024-04-02

### Other
- clippy cleanup

## [0.11.0](https://github.com/francisdb/vpin/compare/v0.10.2...v0.11.0) - 2024-04-02

### Fixed
- handling symbol fonts ([#54](https://github.com/francisdb/vpin/pull/54))

## [0.10.2](https://github.com/francisdb/vpin/compare/v0.10.1...v0.10.2) - 2024-04-02

### Added
- unify drag_points fields

### Fixed
- *(vpx)* tags that require 0 size ([#53](https://github.com/francisdb/vpin/pull/53))
- *(expanded)* correctly update mesh info ([#51](https://github.com/francisdb/vpin/pull/51))
- textbox/decal FONT tag location ([#50](https://github.com/francisdb/vpin/pull/50))

## [0.10.1](https://github.com/francisdb/vpin/compare/v0.10.0...v0.10.1) - 2024-03-26

### Fixed
- JPEG tag should have size 0 ([#47](https://github.com/francisdb/vpin/pull/47))

## [0.10.0](https://github.com/francisdb/vpin/compare/v0.9.0...v0.10.0) - 2024-03-21

### Fixed
- serialization issues ([#45](https://github.com/francisdb/vpin/pull/45))

## [0.9.0](https://github.com/francisdb/vpin/compare/v0.8.0...v0.9.0) - 2024-03-19

### Added
- extracted vpx structure ([#21](https://github.com/francisdb/vpin/pull/21))

### Other
- *(deps)* update testresult requirement from 0.3.0 to 0.4.0 ([#36](https://github.com/francisdb/vpin/pull/36))
- *(deps)* bump actions/cache from 3 to 4 ([#34](https://github.com/francisdb/vpin/pull/34))

## [0.8.0](https://github.com/francisdb/vpin/compare/v0.7.0...v0.8.0) - 2024-01-12

### Added
- support for brst field ([#32](https://github.com/francisdb/vpin/pull/32))

## [0.7.0](https://github.com/francisdb/vpin/compare/v0.6.0...v0.7.0) - 2023-11-29

### Added
- more vpinball 10.8 changes ([#30](https://github.com/francisdb/vpin/pull/30))

### Other
- *(deps)* update testdir requirement from 0.8.1 to 0.9.0 ([#29](https://github.com/francisdb/vpin/pull/29))
- *(deps)* update roxmltree requirement from 0.18.1 to 0.19.0 ([#26](https://github.com/francisdb/vpin/pull/26))

## [0.6.0](https://github.com/francisdb/vpin/compare/v0.5.0...v0.6.0) - 2023-11-09

### Other
- drop pov module as pov support removed in vpinball 10.8 ([#24](https://github.com/francisdb/vpin/pull/24))
- *(deps)* update cfb requirement from 0.8.1 to 0.9.0 ([#23](https://github.com/francisdb/vpin/pull/23))

## [0.5.0](https://github.com/francisdb/vpin/compare/v0.4.0...v0.5.0) - 2023-10-24

### Other
- directb2s use ([#19](https://github.com/francisdb/vpin/pull/19))

## [0.4.0](https://github.com/francisdb/vpin/compare/v0.3.0...v0.4.0) - 2023-10-23

### Added
- feat/directb2s improvements2 ([#15](https://github.com/francisdb/vpin/pull/15))

### Other
- *(deps)* update quick-xml requirement from 0.30.0 to 0.31.0 ([#16](https://github.com/francisdb/vpin/pull/16))

## [0.3.0](https://github.com/francisdb/vpin/compare/v0.2.0...v0.3.0) - 2023-10-20

### Added
- directb2s improvements ([#12](https://github.com/francisdb/vpin/pull/12))

### Other
- update release section in readme
- set up automatic releases
- update release section in README.md
