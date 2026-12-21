use super::vertex2d::Vertex2D;
use crate::vpx::biff::{self, BiffError, BiffRead, BiffReader, BiffWrite};
use crate::vpx::gameitem::select::impl_shared_attributes;
use crate::vpx::gameitem::select::{TimerData, WriteSharedAttributes};
use log::warn;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The shape of a gate, vpinball's `GateType` enum (`src/core/vpinball.idl`),
/// which selects the mesh the gate is rendered with (`gate.cpp`).
///
/// Stored as a `u32` in the `GATY` record; the numeric value of each
/// variant is given below. The collision shape does not depend on it.
#[derive(Debug, PartialEq, Clone)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub enum GateType {
    /// `1`, `GateWireW`: a wire bent in a W shape, the default and the
    /// fallback for an unknown value.
    WireW,
    /// `2`, `GateWireRectangle`: a rectangular wire loop.
    WireRectangle,
    /// `3`, `GatePlate`: a solid plate.
    Plate,
    /// `4`, `GateLongPlate`: a longer solid plate.
    LongPlate,
    /// Any value outside the known range 1-4, seen as 0 in the wild, for example in
    /// "Algar (1980)", "Asteroid Annie (1980)", "Fireball II (1981)", "Tri Zone (1979)".
    ///
    /// Visual Pinball introduced the gate type (GATY tag) in November 2015
    /// (svn r2396 / git db10b60b7) but did not initialize `m_type` when loading
    /// older tables that lacked the tag, while unconditionally writing it on save.
    /// Tables re-saved with a build from that era thus got uninitialized memory,
    /// in practice usually 0, persisted as their gate type. Since December 2018
    /// (svn r3583 / git 8cc5a7a1a) Visual Pinball falls back to `GateWireW` for any
    /// out-of-range value at load time, but never rewrites the file.
    ///
    /// The raw value is kept here so that files round-trip unchanged.
    Other(#[cfg_attr(test, proptest(strategy = "5..=u32::MAX"))] u32),
}

impl GateType {
    /// The gate type to fall back to when the stored value is
    /// [`GateType::Other`] or the `GATY` tag is missing altogether.
    ///
    /// Visual Pinball coerces any out-of-range gate type to `GateWireW` at load
    /// time (since svn r3583 / git 8cc5a7a1a) and also uses it as the default
    /// for tables predating the `GATY` tag.
    pub const UNKNOWN_FALLBACK: GateType = GateType::WireW;

    /// Distance from the pivot to the bottom of the wire or plate, and half
    /// its thickness, both in units of the gate length
    /// (`HitGate::GetLaminaShape` in vpinball's `collideex.cpp`).
    pub(crate) fn lamina_shape(&self) -> (f32, f32) {
        match self {
            GateType::WireW => (0.352, 0.006),
            GateType::WireRectangle => (0.341, 0.005),
            GateType::Plate => (0.350, 0.005),
            GateType::LongPlate => (0.490, 0.005),
            GateType::Other(_) => Self::UNKNOWN_FALLBACK.lamina_shape(),
        }
    }
}

impl From<u32> for GateType {
    fn from(value: u32) -> Self {
        match value {
            1 => GateType::WireW,
            2 => GateType::WireRectangle,
            3 => GateType::Plate,
            4 => GateType::LongPlate,
            other => {
                warn!("Unknown GateType value {other}, keeping it as is");
                GateType::Other(other)
            }
        }
    }
}

impl From<GateType> for u32 {
    fn from(gate_type: GateType) -> Self {
        match gate_type {
            GateType::WireW => 1,
            GateType::WireRectangle => 2,
            GateType::Plate => 3,
            GateType::LongPlate => 4,
            GateType::Other(value) => value,
        }
    }
}

/// Serialize to lowercase string, or the raw number for unknown values
impl Serialize for GateType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            GateType::WireW => serializer.serialize_str("wire_w"),
            GateType::WireRectangle => serializer.serialize_str("wire_rectangle"),
            GateType::Plate => serializer.serialize_str("plate"),
            GateType::LongPlate => serializer.serialize_str("long_plate"),
            GateType::Other(value) => serializer.serialize_u32(*value),
        }
    }
}

/// Deserialize from lowercase string or number
impl<'de> Deserialize<'de> for GateType {
    fn deserialize<D>(deserializer: D) -> Result<GateType, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GateTypeVisitor;

        impl serde::de::Visitor<'_> for GateTypeVisitor {
            type Value = GateType;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a string or number representing a GateType")
            }

            fn visit_u64<E>(self, value: u64) -> Result<GateType, E>
            where
                E: serde::de::Error,
            {
                let value = u32::try_from(value).map_err(|_| {
                    serde::de::Error::invalid_value(
                        serde::de::Unexpected::Unsigned(value),
                        &"a number that fits in a u32",
                    )
                })?;
                Ok(GateType::from(value))
            }

            fn visit_str<E>(self, value: &str) -> Result<GateType, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "wire_w" => Ok(GateType::WireW),
                    "wire_rectangle" => Ok(GateType::WireRectangle),
                    "plate" => Ok(GateType::Plate),
                    "long_plate" => Ok(GateType::LongPlate),
                    _ => Err(serde::de::Error::unknown_variant(
                        value,
                        &["wire_w", "wire_rectangle", "plate", "long_plate"],
                    )),
                }
            }
        }

        deserializer.deserialize_any(GateTypeVisitor)
    }
}

/// The gate game item, vpinball's `Gate` (`src/parts/gate.cpp`): a wire or
/// plate of the shape in [`gate_type`](Self::gate_type), hinged on a bracket
/// at [`center`](Self::center), that swings open when the ball pushes it
/// and, unless [`two_way`](Self::two_way), blocks the ball from the other
/// side.
#[derive(Debug, PartialEq)]
#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
pub struct Gate {
    /// BIFF tag: `NAME`
    pub name: String,
    /// BIFF tag: `VCEN`
    pub center: Vertex2D,
    /// Length of the gate in VP units. Scales the bracket, and the span and
    /// thickness of the wire/plate mesh, and sets the half-length of the
    /// collision line segment.
    ///
    /// Default: `100.0`
    ///
    /// BIFF tag: `LGTH`
    pub length: f32,
    /// Height of the wire/plate in VP units, from the pivot to its bottom.
    /// The bracket does not depend on it.
    ///
    /// `None` in tables saved before the field existed: vpinball then uses
    /// `length` times a factor of the gate type: `0.352` for
    /// [`GateType::WireW`], `0.341` for [`GateType::WireRectangle`], `0.350`
    /// for [`GateType::Plate`] and `0.490` for [`GateType::LongPlate`].
    ///
    /// BIFF tag: `HISC` (added in 10.9)
    pub height_scale: Option<f32>,
    /// Height of the gate's pivot above its base surface, in VP units. Not the
    /// size of the gate, see [`height_scale`](Self::height_scale).
    /// Also determines the top of the bracket collision posts (base .. base + height).
    ///
    /// Default: `50.0`
    ///
    /// BIFF tag: `HGTH`
    pub height: f32,
    /// Rotation of the gate around the Z axis, in degrees.
    ///
    /// Default: `-90.0`
    ///
    /// BIFF tag: `ROTA`
    pub rotation: f32,
    /// Name of the material used to render the gate's wire/plate and bracket.
    ///
    /// BIFF tag: `MATR`
    pub material: String,
    /// Whether the bracket (support posts) is rendered. When true, two collision
    /// circles are also added at the ends of the gate.
    ///
    /// Default: `true`
    ///
    /// BIFF tag: `GSUP`
    pub show_bracket: bool,
    /// Whether the gate collides with the ball.
    ///
    /// Default: `true`
    ///
    /// BIFF tag: `GCOL`
    pub is_collidable: bool,
    /// Legacy front image that was used in Visual Pinball 10.01 and is no longer
    /// read or written by current builds. Kept optional so old files round-trip.
    ///
    /// BIFF tag: `IMGF`
    pub imgf: Option<String>,
    /// Legacy back image that was used in Visual Pinball 10.01 and is no longer
    /// read or written by current builds. Kept optional so old files round-trip.
    ///
    /// BIFF tag: `IMGB`
    pub imgb: Option<String>,
    /// Name of the surface (ramp or wall top) this gate sits on.
    /// Used to determine the gate's base height (z position).
    /// If empty, the gate sits on the playfield.
    /// BIFF tag: `SURF`
    pub surface: String,
    /// Bounciness of the gate's blocking line segment (one-way gates).
    ///
    /// Default: `0.3`
    ///
    /// BIFF tag: `ELAS`
    pub elasticity: f32,
    /// Maximum swing angle of the gate, in radians. At physics setup the min/max
    /// pair is normalized (swapped if inverted). The COM API exposes this as the
    /// open angle in degrees.
    ///
    /// Default: `PI / 2` (90 degrees)
    ///
    /// BIFF tag: `GAMA`
    pub angle_max: f32,
    /// Minimum (closed) swing angle of the gate, in radians. Forced to `0` when
    /// the gate is collidable. The COM API exposes this as the close angle in
    /// degrees.
    ///
    /// Default: `0.0`
    ///
    /// BIFF tag: `GAMI`
    pub angle_min: f32,
    /// Friction coefficient of the gate. Clamped to `0.0..=1.0` by the script
    /// setter.
    ///
    /// Default: `0.02`
    ///
    /// BIFF tag: `GFRC`
    pub friction: f32,
    /// Damping (anti-friction) factor of the gate's swing. Clamped to `0.0..=1.0`
    /// and raised to `PHYS_FACTOR` at runtime. Optional so old files that omit
    /// the tag round-trip; Visual Pinball's default is `0.985`.
    ///
    /// BIFF tag: `AFRC`
    pub damping: Option<f32>,
    /// Gravity factor applied to the gate's swing. Clamped to `0.0..=100.0` by the
    /// script setter. Optional so old files that omit the tag round-trip;
    /// Visual Pinball's default is `0.25`.
    ///
    /// BIFF tag: `GGFC`
    pub gravity_factor: Option<f32>,
    /// Whether the gate is rendered.
    ///
    /// Default: `true`
    ///
    /// BIFF tag: `GVSB`
    pub is_visible: bool,

    /// Whether the gate can swing in both directions.
    ///
    /// When `false` (one-way): The gate only swings in one direction and has a
    /// line segment collider that prevents the ball from passing through from
    /// one side.
    ///
    /// When `true` (two-way): The gate can swing both directions freely, like
    /// a saloon door. No blocking line segment is created.
    ///
    /// This also affects the rotation direction during animation:
    /// - One-way gates rotate in the negative X direction
    /// - Two-way gates rotate in both X directions
    ///
    /// Default: true
    ///
    /// BIFF tag: `TWWA`
    pub two_way: bool,
    /// Whether this gate appears in playfield reflections.
    ///
    /// When `true`, the ball is rendered in the reflection pass.
    /// When `false`, the ball won't appear as a reflection on the playfield.
    ///
    /// BIFF tag: `REEN` (was missing in 10.01)
    pub is_reflection_enabled: Option<bool>,
    /// The type of gate, which determines the mesh used for rendering and collision.
    /// BIFF tag: `GATY` (was missing in 10.01)
    pub gate_type: Option<GateType>,

    /// Timer data for scripting (shared across all game items).
    /// See [`TimerData`] for details.
    pub timer: TimerData,

    /// Whether the item is locked in the editor to prevent accidental
    /// moving or editing. Editor-only; has no runtime effect.
    ///
    /// BIFF tag: `LOCK`
    pub is_locked: bool,
    /// Legacy editor layer index. Removed in 10.8.1, superseded by part
    /// groups (see `part_group_name`). `None` when absent.
    ///
    /// BIFF tag: `LAYR`
    pub editor_layer: Option<u32>,
    /// Display name of the legacy editor layer; defaults to
    /// `"Layer_{editor_layer + 1}"`. Editor-only. `None` when absent.
    ///
    /// BIFF tag: `LANR`
    #[cfg_attr(
        test,
        proptest(strategy = "proptest::option::of(crate::vpx::test_support::latin1_string())")
    )]
    pub editor_layer_name: Option<String>,
    /// Whether the legacy editor layer is shown in the editor.
    /// Editor-only; has no runtime effect. `None` when absent.
    ///
    /// BIFF tag: `LVIS`
    pub editor_layer_visibility: Option<bool>,
    /// Added in 10.8.1
    #[cfg_attr(
        test,
        proptest(strategy = "proptest::option::of(crate::vpx::test_support::latin1_string())")
    )]
    pub part_group_name: Option<String>,
}
impl_shared_attributes!(Gate);

impl Gate {
    /// The gate type vpinball loads: the W wire when absent or unknown
    pub(crate) fn effective_gate_type(&self) -> &GateType {
        match &self.gate_type {
            Some(GateType::Other(_)) | None => &GateType::UNKNOWN_FALLBACK,
            Some(gate_type) => gate_type,
        }
    }

    /// The [`height_scale`](Self::height_scale), or the value vpinball
    /// derives at load when it is absent
    pub(crate) fn effective_height_scale(&self) -> f32 {
        self.height_scale
            .unwrap_or_else(|| self.length * self.effective_gate_type().lamina_shape().0)
    }
}

impl Default for Gate {
    fn default() -> Self {
        Self {
            center: Default::default(),
            length: 100.0,
            height_scale: None,
            height: 50.0,
            rotation: -90.0,
            material: Default::default(),
            timer: TimerData::default(),
            show_bracket: true,
            is_collidable: true,
            imgf: None,
            imgb: None,
            surface: Default::default(),
            elasticity: 0.3,
            angle_max: std::f32::consts::PI / 2.0,
            angle_min: Default::default(),
            friction: 0.02,
            damping: None,        //0.985,
            gravity_factor: None, //0.25,
            is_visible: true,
            name: Default::default(),
            two_way: false,
            is_reflection_enabled: None, //true,
            gate_type: None,             //Some(GateType::Plate),
            is_locked: false,
            editor_layer: Default::default(),
            editor_layer_name: None,
            editor_layer_visibility: None,
            part_group_name: None,
        }
    }
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct GateJson {
    center: Vertex2D,
    length: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    height_scale: Option<f32>,
    height: f32,
    rotation: f32,
    material: String,
    #[serde(flatten)]
    /// Timer state (enabled flag and interval in ms) that drives this
    /// item's script `_Timer` events. See [`TimerData`].
    pub timer: TimerData,
    show_bracket: bool,
    is_collidable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    imgf: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    imgb: Option<String>,
    surface: String,
    elasticity: f32,
    angle_max: f32,
    angle_min: f32,
    friction: f32,
    damping: Option<f32>,
    gravity_factor: Option<f32>,
    is_visible: bool,
    name: String,
    two_way: bool,
    is_reflection_enabled: Option<bool>,
    gate_type: Option<GateType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    part_group_name: Option<String>,
}

impl GateJson {
    pub fn from_gate(gate: &Gate) -> Self {
        Self {
            center: gate.center,
            length: gate.length,
            height_scale: gate.height_scale,
            height: gate.height,
            rotation: gate.rotation,
            material: gate.material.clone(),
            timer: gate.timer.clone(),
            show_bracket: gate.show_bracket,
            is_collidable: gate.is_collidable,
            imgf: gate.imgf.clone(),
            imgb: gate.imgb.clone(),
            surface: gate.surface.clone(),
            elasticity: gate.elasticity,
            angle_max: gate.angle_max,
            angle_min: gate.angle_min,
            friction: gate.friction,
            damping: gate.damping,
            gravity_factor: gate.gravity_factor,
            is_visible: gate.is_visible,
            name: gate.name.clone(),
            two_way: gate.two_way,
            is_reflection_enabled: gate.is_reflection_enabled,
            gate_type: gate.gate_type.clone(),
            part_group_name: gate.part_group_name.clone(),
        }
    }
    pub fn to_gate(&self) -> Gate {
        Gate {
            center: self.center,
            length: self.length,
            height_scale: self.height_scale,
            height: self.height,
            rotation: self.rotation,
            material: self.material.clone(),
            timer: self.timer.clone(),
            show_bracket: self.show_bracket,
            is_collidable: self.is_collidable,
            imgf: self.imgf.clone(),
            imgb: self.imgb.clone(),
            surface: self.surface.clone(),
            elasticity: self.elasticity,
            angle_max: self.angle_max,
            angle_min: self.angle_min,
            friction: self.friction,
            damping: self.damping,
            gravity_factor: self.gravity_factor,
            is_visible: self.is_visible,
            name: self.name.clone(),
            two_way: self.two_way,
            is_reflection_enabled: self.is_reflection_enabled,
            gate_type: self.gate_type.clone(),
            // this is populated from a different file
            is_locked: false,
            // this is populated from a different file
            editor_layer: None,
            // this is populated from a different file
            editor_layer_name: None,
            // this is populated from a different file
            editor_layer_visibility: None,
            part_group_name: self.part_group_name.clone(),
        }
    }
}

impl Serialize for Gate {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        GateJson::from_gate(self).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Gate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let gate_json = GateJson::deserialize(deserializer)?;
        Ok(gate_json.to_gate())
    }
}

impl BiffRead for Gate {
    fn biff_read(reader: &mut BiffReader<'_>) -> Result<Self, BiffError> {
        let mut gate = Gate::default();

        while let Some(tag) = reader.next(biff::WARN)? {
            let tag_str = tag.as_str();
            match tag_str {
                "VCEN" => {
                    gate.center = Vertex2D::biff_read(reader)?;
                }
                "LGTH" => {
                    gate.length = reader.get_f32()?;
                }
                "HISC" => {
                    gate.height_scale = Some(reader.get_f32()?);
                }
                "HGTH" => {
                    gate.height = reader.get_f32()?;
                }
                "ROTA" => {
                    gate.rotation = reader.get_f32()?;
                }
                "MATR" => {
                    gate.material = reader.get_string()?;
                }
                "GSUP" => {
                    gate.show_bracket = reader.get_bool()?;
                }
                "GCOL" => {
                    gate.is_collidable = reader.get_bool()?;
                }
                "IMGF" => {
                    gate.imgf = Some(reader.get_string()?);
                }
                "IMGB" => {
                    gate.imgb = Some(reader.get_string()?);
                }
                "SURF" => {
                    gate.surface = reader.get_string()?;
                }
                "ELAS" => {
                    gate.elasticity = reader.get_f32()?;
                }
                "GAMA" => {
                    gate.angle_max = reader.get_f32()?;
                }
                "GAMI" => {
                    gate.angle_min = reader.get_f32()?;
                }
                "GFRC" => {
                    gate.friction = reader.get_f32()?;
                }
                "AFRC" => {
                    gate.damping = Some(reader.get_f32()?);
                }
                "GGFC" => {
                    gate.gravity_factor = Some(reader.get_f32()?);
                }
                "GVSB" => {
                    gate.is_visible = reader.get_bool()?;
                }
                "NAME" => {
                    gate.name = reader.get_wide_string()?;
                }
                "TWWA" => {
                    gate.two_way = reader.get_bool()?;
                }
                "REEN" => {
                    gate.is_reflection_enabled = Some(reader.get_bool()?);
                }
                "GATY" => {
                    gate.gate_type = Some(reader.get_u32()?.into());
                }
                _ => {
                    if !gate.timer.biff_read_tag(tag_str, reader)?
                        && !gate.read_shared_attribute(tag_str, reader)?
                    {
                        warn!(
                            "Unknown tag {} for {}",
                            tag_str,
                            std::any::type_name::<Self>()
                        );
                        reader.skip_tag()?;
                    }
                }
            }
        }
        Ok(gate)
    }
}

impl BiffWrite for Gate {
    fn biff_write(&self, writer: &mut biff::BiffWriter) {
        writer.write_tagged("VCEN", &self.center);
        writer.write_tagged_f32("LGTH", self.length);
        if let Some(height_scale) = self.height_scale {
            writer.write_tagged_f32("HISC", height_scale);
        }
        writer.write_tagged_f32("HGTH", self.height);
        writer.write_tagged_f32("ROTA", self.rotation);
        writer.write_tagged_string("MATR", &self.material);
        self.timer.biff_write_tmon(writer);
        writer.write_tagged_bool("GSUP", self.show_bracket);
        writer.write_tagged_bool("GCOL", self.is_collidable);
        self.timer.biff_write_tmin(writer);
        if let Some(imgf) = &self.imgf {
            writer.write_tagged_string("IMGF", imgf);
        }
        if let Some(imgb) = &self.imgb {
            writer.write_tagged_string("IMGB", imgb);
        }
        writer.write_tagged_string("SURF", &self.surface);
        writer.write_tagged_f32("ELAS", self.elasticity);
        writer.write_tagged_f32("GAMA", self.angle_max);
        writer.write_tagged_f32("GAMI", self.angle_min);
        writer.write_tagged_f32("GFRC", self.friction);
        if let Some(damping) = self.damping {
            writer.write_tagged_f32("AFRC", damping);
        }
        if let Some(gravity_factor) = self.gravity_factor {
            writer.write_tagged_f32("GGFC", gravity_factor);
        }
        writer.write_tagged_bool("GVSB", self.is_visible);
        writer.write_tagged_wide_string("NAME", &self.name);
        writer.write_tagged_bool("TWWA", self.two_way);
        if let Some(is_reflection_enabled) = self.is_reflection_enabled {
            writer.write_tagged_bool("REEN", is_reflection_enabled);
        };
        if let Some(gate_type) = &self.gate_type {
            writer.write_tagged_u32("GATY", gate_type.clone().into());
        };

        self.write_shared_attributes(writer);

        writer.close(true);
    }
}

#[cfg(test)]
mod tests {
    use crate::vpx::biff::BiffWriter;

    use super::*;
    use pretty_assertions::assert_eq;
    use serde_json::Value;

    #[test]
    fn test_write_read() {
        // values not equal to the defaults
        let gate = Gate {
            center: Vertex2D::new(1.0, 2.0),
            length: 3.0,
            height_scale: Some(3.5),
            height: 4.0,
            rotation: 5.0,
            material: "material".to_string(),
            timer: TimerData {
                is_enabled: true,
                interval: 6,
            },
            show_bracket: false,
            is_collidable: false,
            imgf: Some("imgf".to_string()),
            imgb: Some("imgb".to_string()),
            surface: "surface".to_string(),
            elasticity: 7.0,
            angle_max: 8.0,
            angle_min: 9.0,
            friction: 10.0,
            damping: Some(11.0),
            gravity_factor: Some(12.0),
            is_visible: false,
            name: "name".to_string(),
            two_way: true,
            is_reflection_enabled: Some(false),
            gate_type: Some(GateType::Plate),
            is_locked: true,
            editor_layer: Some(14),
            editor_layer_name: Some("editor_layer_name".to_string()),
            editor_layer_visibility: Some(false),
            part_group_name: Some("part_group_name".to_string()),
        };
        let mut writer = BiffWriter::new();
        Gate::biff_write(&gate, &mut writer);
        let gate_read = Gate::biff_read(&mut BiffReader::new(writer.get_data())).unwrap();
        assert_eq!(gate, gate_read);
    }

    #[test]
    fn test_absent_height_scale() {
        let gate = Gate {
            length: 200.0,
            gate_type: Some(GateType::LongPlate),
            ..Default::default()
        };
        let mut writer = BiffWriter::new();
        Gate::biff_write(&gate, &mut writer);
        let data = writer.get_data();
        assert!(!data.windows(4).any(|tag| tag == b"HISC"));
        let gate_read = Gate::biff_read(&mut BiffReader::new(data)).unwrap();
        assert_eq!(gate_read.height_scale, None);
        assert_eq!(gate_read.effective_height_scale(), 98.0);

        let json = serde_json::to_value(&gate).unwrap();
        assert_eq!(json.get("height_scale"), None);
        assert_eq!(serde_json::from_value::<Gate>(json).unwrap(), gate);
    }

    #[test]
    fn test_gate_type_json() {
        let gate_type = GateType::WireRectangle;
        let json = serde_json::to_string(&gate_type).unwrap();
        assert_eq!(json, "\"wire_rectangle\"");
        let gate_type_read: GateType = serde_json::from_str(&json).unwrap();
        assert_eq!(gate_type, gate_type_read);
    }

    #[test]
    fn test_gate_type_unknown() {
        // gate type 0 exists in old tables re-saved with 2015-2018 VPX builds,
        // see https://github.com/francisdb/vpin/issues/334
        assert_eq!(GateType::from(0u32), GateType::Other(0));
        assert_eq!(u32::from(GateType::Other(0)), 0u32);
        assert_eq!(GateType::from(7u32), GateType::Other(7));
        assert_eq!(u32::from(GateType::Other(7)), 7u32);
    }

    #[test]
    fn test_gate_type_unknown_json() {
        let gate_type = GateType::Other(0);
        let json = serde_json::to_string(&gate_type).unwrap();
        assert_eq!(json, "0");
        let gate_type_read: GateType = serde_json::from_str(&json).unwrap();
        assert_eq!(gate_type, gate_type_read);
    }

    #[test]
    fn test_write_read_unknown_gate_type() {
        let gate = Gate {
            gate_type: Some(GateType::Other(0)),
            ..Default::default()
        };
        let mut writer = BiffWriter::new();
        Gate::biff_write(&gate, &mut writer);
        let gate_read = Gate::biff_read(&mut BiffReader::new(writer.get_data())).unwrap();
        assert_eq!(gate, gate_read);
    }

    #[test]
    #[should_panic = "Error(\"unknown variant `Unknown`, expected one of `wire_w`, `wire_rectangle`, `plate`, `long_plate`\", line: 0, column: 0)"]
    fn test_gate_type_json_panic() {
        let json = Value::from("Unknown");
        let _: GateType = serde_json::from_value(json).unwrap();
    }
}
