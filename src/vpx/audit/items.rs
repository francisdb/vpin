//! How game items and the table's render settings behave at play time:
//! timers, lights, textboxes, primitives and glass.

use super::assets::picture_is_opaque;
use super::references::item_label;
use super::{Kind, VPX};
use crate::vpx::gameitem::GameItemEnum;
use crate::vpx::gameitem::gate::{Gate, GateType};
use crate::vpx::gameitem::light::Fader;
use crate::vpx::gameitem::partgroup::SpaceReference;
use crate::vpx::gameitem::textbox::TextBox;
use std::collections::HashMap;

/// two inches in vp units (1 VPU = 0.53975 mm)
const TWO_INCHES_VPU: f32 = 2.0 * 25.4 / 0.539_75;

pub(super) fn check_render_settings(vpx: &VPX, findings: &mut Vec<Kind>) {
    let gamedata = &vpx.gamedata;
    if let Some(bottom) = gamedata.glass_bottom_height
        && bottom > gamedata.glass_top_height
    {
        findings.push(Kind::GlassHeightInvalid {
            detail: "the bottom is higher than the top",
        });
    }
    if gamedata.glass_top_height < TWO_INCHES_VPU
        || gamedata
            .glass_bottom_height
            .is_some_and(|bottom| bottom < TWO_INCHES_VPU)
    {
        findings.push(Kind::GlassHeightInvalid {
            detail: "the glass is below two inches",
        });
    }
    // vpinball defaults to the legacy mapping when the field is absent,
    // which is the case for every table saved before 10.8
    if gamedata.ball_spherical_mapping.unwrap_or(true) {
        findings.push(Kind::BallSphericalMapping);
    }
}

/// A textbox flagged as DMD, or whose text contains "DMD" (the VP 10.0
/// legacy way to flag it), only ever draws the controller's DMD frames.
/// Its text is never rendered, so vpinball never touches its font
/// (textbox.cpp)
pub(super) fn renders_dmd(textbox: &TextBox) -> bool {
    textbox.is_dmd == Some(true) || textbox.text.to_uppercase().contains("DMD")
}

pub(super) fn check_item_behavior(item: &GameItemEnum, findings: &mut Vec<Kind>) {
    if let GameItemEnum::TextBox(textbox) = item
        && renders_dmd(textbox)
    {
        findings.push(Kind::TextboxUsedForDmd {
            item: item_label(item),
        });
    }
    if let GameItemEnum::Light(light) = item
        && light.intensity < 0.0
    {
        findings.push(Kind::NegativeLightIntensity {
            item: item_label(item),
        });
    }
    // an absent fader record means vpinball's default, linear; a fade
    // speed that is not above zero (that includes NaN) never moves the
    // intensity, with either fading fader
    if let GameItemEnum::Light(light) = item
        && !matches!(light.fader, Some(Fader::None))
    {
        // rendered as text so the finding stays comparable
        let unusable = |speed: f32| {
            (speed.is_nan() || speed <= 0.0).then(|| {
                if speed == 0.0 {
                    "0".to_string()
                } else {
                    speed.to_string()
                }
            })
        };
        let up = unusable(light.fade_speed_up);
        let down = unusable(light.fade_speed_down);
        if up.is_some() || down.is_some() {
            findings.push(Kind::LightCannotFade {
                item: item_label(item),
                up,
                down,
                lit: light.intensity > 0.0,
            });
        }
    }
    if let Some(timer) = item.timer()
        && timer.is_enabled
        && timer.interval != -1
        && timer.interval != -2
        && timer.interval < 17
    {
        findings.push(Kind::FastTimer {
            item: item_label(item),
            interval: timer.interval,
        });
    }
}

/// One in a thousand primitives in a corpus of 306 thousand has more
/// vertices than this; the ten above it are whole-playfield bakes of
/// VPW tables
const HUGE_MESH_VERTICES: u32 = 1_000_000;

pub(super) fn check_mesh_size(item: &GameItemEnum, findings: &mut Vec<Kind>) {
    if let GameItemEnum::Primitive(primitive) = item
        && let Some(vertices) = primitive.num_vertices
        && vertices > HUGE_MESH_VERTICES
    {
        findings.push(Kind::HugeMesh {
            item: item_label(item),
            vertices,
            indices: primitive.num_indices.unwrap_or(0),
        });
    }
}

/// What vpinball 10.9 checks before it keeps a loaded mesh
/// (primitive.cpp `DropInvalidMesh`)
pub(super) fn check_mesh_validity(item: &GameItemEnum, findings: &mut Vec<Kind>) {
    let GameItemEnum::Primitive(primitive) = item else {
        return;
    };
    if !primitive.use_3d_mesh {
        return;
    }
    let reason = match primitive.read_mesh() {
        Ok(Some(mesh)) => {
            let vertices = mesh.vertices.len();
            let beyond = mesh
                .indices
                .iter()
                .flat_map(|face| [face.i0, face.i1, face.i2])
                .filter(|index| *index < 0 || *index as usize >= vertices)
                .count();
            if beyond == 0 {
                return;
            }
            let indices = mesh.indices.len() * 3;
            format!("{beyond} of {indices} mesh indices point beyond its {vertices} vertices")
        }
        Ok(None) => return,
        Err(crate::vpx::expanded::WriteError::Io(error)) => format!("mesh does not read ({error})"),
        Err(error) => format!("mesh does not read ({error})"),
    };
    findings.push(Kind::InvalidMesh {
        item: item_label(item),
        reason,
    });
}

/// What vpinball fixes when it loads a table (pintable.cpp
/// `SanitizePhysicsData`): a friction under zero or not a number, on the
/// table, on the parts whose friction the physics use, and on materials
pub(super) fn check_friction(vpx: &VPX, findings: &mut Vec<Kind>) {
    let mut check = |friction: f32, item: String| {
        if friction.is_nan() || friction < 0.0 {
            findings.push(Kind::InvalidFriction {
                item,
                // the debug form keeps a tiny or huge value short
                friction: format!("{friction:?}"),
            });
        }
    };
    check(vpx.gamedata.friction, "table settings".to_string());
    for item in &vpx.gameitems {
        let friction = match item {
            GameItemEnum::Flipper(flipper) => flipper.friction,
            GameItemEnum::Gate(gate) => gate.friction,
            GameItemEnum::HitTarget(target) => target.friction,
            GameItemEnum::Primitive(primitive) => primitive.friction,
            GameItemEnum::Ramp(ramp) => ramp.friction,
            GameItemEnum::Rubber(rubber) => rubber.friction,
            GameItemEnum::Wall(wall) => wall.friction,
            _ => continue,
        };
        check(friction, item_label(item));
    }
    match &vpx.gamedata.materials {
        Some(materials) => {
            for material in materials {
                check(material.friction, format!("Material {:?}", material.name));
            }
        }
        None => {
            for material in vpx.gamedata.materials_physics_old.iter().flatten() {
                check(material.friction, format!("Material {:?}", material.name));
            }
        }
    }
}

/// Radius of a default ball in vp units (`PHYS_SKIN`)
const BALL_RADIUS: f32 = 25.0;
/// How far the bracket side plates of a gate reach below and above its
/// axle, in units of the gate length (gate.h)
const BRACKET_BELOW_AXLE: f32 = 0.050;
const BRACKET_ABOVE_AXLE: f32 = 0.088;
/// The room vpinball leaves between the raised plates and the ball
/// (PhysicsProfileMigration.h `kGateBracketClearance`)
const GATE_BRACKET_CLEARANCE: f32 = 1.0;

/// The height that lifts the bracket side plates of `gate` clear of a
/// default ball, or `None` when they do not reach it or raising the gate
/// would lift its wire above the ball as well
/// (PhysicsProfileMigration.cpp `GateClearanceHeight`)
fn gate_clearance_height(gate: &Gate) -> Option<f32> {
    let length = gate.length;
    let bracket_bottom = gate.height - BRACKET_BELOW_AXLE * length;
    let bracket_top = gate.height + BRACKET_ABOVE_AXLE * length;
    if bracket_bottom >= 2.0 * BALL_RADIUS || bracket_top <= 0.0 {
        return None;
    }
    let raised =
        ((2.0 * BALL_RADIUS + BRACKET_BELOW_AXLE * length + GATE_BRACKET_CLEARANCE) * 10.0).ceil()
            / 10.0;
    // depth and half thickness of the resting wire or plate, in units of
    // the gate length (collideex.cpp `HitGate::GetLaminaShape`)
    let (depth, half_thick) = match gate.gate_type {
        Some(GateType::WireW) => (0.352, 0.006),
        Some(GateType::WireRectangle) => (0.341, 0.005),
        Some(GateType::LongPlate) => (0.490, 0.005),
        Some(GateType::Plate) => (0.350, 0.005),
        // vpinball loads an absent or unknown type as the W wire
        Some(GateType::Other(_)) | None => (0.352, 0.006),
    };
    let angle_min = gate.angle_min.min(gate.angle_max);
    let raised_rest_bottom = raised - depth * length * angle_min.cos() - half_thick * length;
    (raised_rest_bottom < 2.0 * BALL_RADIUS).then_some(raised)
}

/// vpinball's own audit of the same (TableAudit.cpp). Only gates in the
/// playfield space collide, so a gate in a group placed in the room is
/// left alone
pub(super) fn check_gate_brackets(vpx: &VPX, findings: &mut Vec<Kind>) {
    // 1 is the 10.9 physics profile
    if vpx.gamedata.physic_profile != Some(1) {
        return;
    }
    for item in &vpx.gameitems {
        let GameItemEnum::Gate(gate) = item else {
            continue;
        };
        if !gate.is_visible || !gate.show_bracket {
            continue;
        }
        let in_room = gate.part_group_name.as_deref().is_some_and(|group| {
            vpx.gameitems.iter().any(|other| {
                matches!(other, GameItemEnum::PartGroup(part_group)
                    if part_group.name.eq_ignore_ascii_case(group)
                        && part_group.space_reference == SpaceReference::Room)
            })
        });
        if in_room {
            continue;
        }
        if let Some(raised) = gate_clearance_height(gate) {
            findings.push(Kind::GateBracketReachesBall {
                item: item_label(item),
                raise_to: format!("{raised:.1}"),
            });
        }
    }
}

/// vpinball's own audit of the same (pintable.cpp `AuditTable`). The
/// translucency is the effective one: vpinball already switches it off at
/// load for an opaque material in a table saved before 10.8
pub(super) fn check_primitive_translucency(vpx: &VPX, findings: &mut Vec<Kind>) {
    // images repeat across primitives and telling whether one is opaque
    // can mean decoding it
    let mut opaque_images: HashMap<String, bool> = HashMap::new();
    for item in &vpx.gameitems {
        let GameItemEnum::Primitive(primitive) = item else {
            continue;
        };
        if !primitive.is_visible || primitive.static_rendering {
            continue;
        }
        // vpinball resolves a missing material to its default, which is
        // opaque
        let (opacity_active, opacity) =
            crate::vpx::compat::material_opacity(vpx, &primitive.material).unwrap_or((false, 1.0));
        let below = crate::vpx::compat::primitive_disable_lighting_below(
            primitive,
            Some((opacity_active, opacity)),
            &vpx.version,
        );
        if below.unwrap_or(1.0) == 1.0 || (opacity_active && opacity != 1.0) {
            continue;
        }
        let image_is_opaque = *opaque_images
            .entry(primitive.image.to_lowercase())
            .or_insert_with(|| {
                vpx.images
                    .iter()
                    .find(|image| image.name.eq_ignore_ascii_case(&primitive.image))
                    // a picture that does not decode is left alone
                    .is_none_or(|image| picture_is_opaque(image).unwrap_or(false))
            });
        if image_is_opaque {
            findings.push(Kind::OpaquePrimitiveTranslucency {
                item: item_label(item),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vpx::audit::test_support::*;
    use crate::vpx::audit::{Severity, audit_kinds};
    use crate::vpx::gameitem::GameItemEnum;
    use pretty_assertions::assert_eq;

    #[test]
    fn a_wrong_size_color_grade_lut_is_reported() {
        let mut vpx = clean_vpx();
        vpx.images.push(crate::vpx::image::ImageData {
            name: "lut".to_string(),
            width: 512,
            height: 512,
            ..Default::default()
        });
        vpx.gamedata.image_color_grade = "LUT".to_string();
        let findings = audit_kinds(&vpx);
        assert_eq!(
            findings,
            vec![Kind::ColorGradeLutUnusualSize {
                image: "lut".to_string(),
                width: 512,
                height: 512,
            }]
        );
    }

    #[test]
    fn a_fast_timer_is_reported() {
        let mut vpx = clean_vpx();
        let mut flasher = crate::vpx::gameitem::flasher::Flasher {
            name: "F1".to_string(),
            ..Default::default()
        };
        flasher.timer.is_enabled = true;
        flasher.timer.interval = 5;
        vpx.add_game_item(crate::vpx::gameitem::GameItemEnum::Flasher(flasher));
        vpx.gamedata
            .set_code("Option Explicit\r\nSub F1_Timer\r\nEnd Sub\r\n".to_string());
        let findings = audit_kinds(&vpx);
        assert_eq!(findings.len(), 1, "{findings:#?}");
        assert!(matches!(&findings[0], Kind::FastTimer { interval: 5, .. }));
    }

    #[test]
    fn a_negative_light_intensity_is_an_error() {
        let mut vpx = clean_vpx();
        let light = crate::vpx::gameitem::light::Light {
            name: "L1".to_string(),
            intensity: -1.0,
            ..Default::default()
        };
        vpx.add_game_item(crate::vpx::gameitem::GameItemEnum::Light(light));
        let findings = audit_kinds(&vpx);
        assert_eq!(findings.len(), 1, "{findings:#?}");
        assert_eq!(findings[0].severity(), Severity::Error);
    }

    #[test]
    fn an_upside_down_glass_is_reported() {
        let mut vpx = clean_vpx();
        vpx.gamedata.glass_top_height = 200.0;
        vpx.gamedata.glass_bottom_height = Some(300.0);
        let findings = audit_kinds(&vpx);
        assert_eq!(
            findings,
            vec![Kind::GlassHeightInvalid {
                detail: "the bottom is higher than the top",
            }]
        );
    }

    #[test]
    fn an_invalid_friction_is_reported_where_the_physics_use_it() {
        use crate::vpx::gameitem::kicker::Kicker;
        use crate::vpx::gameitem::rubber::Rubber;
        use crate::vpx::gameitem::wall::Wall;
        let mut vpx = clean_vpx();
        assert_eq!(audit_kinds(&vpx), vec![]);
        vpx.gamedata.friction = -0.1;
        vpx.gameitems.push(GameItemEnum::Wall(Wall {
            name: "Fine".to_string(),
            friction: 1.5,
            ..Default::default()
        }));
        vpx.gameitems.push(GameItemEnum::Rubber(Rubber {
            name: "Slippery".to_string(),
            friction: f32::NAN,
            ..Default::default()
        }));
        // a kicker has no friction the physics use
        vpx.gameitems.push(GameItemEnum::Kicker(Kicker {
            name: "Hole".to_string(),
            ..Default::default()
        }));
        vpx.gamedata.gameitems_size += 3;
        // the template stores its materials the way 10.7 does
        assert_eq!(vpx.gamedata.materials, None);
        let materials = vpx.gamedata.materials_physics_old.as_mut();
        let material = materials
            .and_then(|materials| materials.first_mut())
            .expect("a material");
        material.friction = -2.0;
        let material_name = material.name.clone();
        let findings: Vec<Kind> = audit_kinds(&vpx)
            .into_iter()
            .filter(|finding| matches!(finding, Kind::InvalidFriction { .. }))
            .collect();
        assert_eq!(
            findings,
            vec![
                Kind::InvalidFriction {
                    item: "table settings".to_string(),
                    friction: "-0.1".to_string(),
                },
                Kind::InvalidFriction {
                    item: "Rubber \"Slippery\"".to_string(),
                    friction: "NaN".to_string(),
                },
                Kind::InvalidFriction {
                    item: format!("Material {material_name:?}"),
                    friction: "-2.0".to_string(),
                },
            ]
        );
        assert_eq!(findings[0].severity(), Severity::Warning);
        assert_eq!(
            findings[1].to_string(),
            "Rubber \"Slippery\": invalid friction NaN; vpinball 10.9 sets it to 0 when it loads the table, earlier versions compute with it"
        );
    }

    #[test]
    fn a_low_gate_bracket_is_reported_under_the_10_9_profile() {
        use crate::vpx::gameitem::gate::Gate;
        use crate::vpx::gameitem::partgroup::PartGroup;
        let gate = |name: &str, height: f32| Gate {
            name: name.to_string(),
            length: 100.0,
            height,
            is_visible: true,
            show_bracket: true,
            ..Default::default()
        };
        let mut vpx = clean_vpx();
        vpx.gameitems = vec![
            GameItemEnum::PartGroup(PartGroup {
                name: "Room".to_string(),
                space_reference: SpaceReference::Room,
                ..Default::default()
            }),
            GameItemEnum::Gate(gate("Low", 50.0)),
            // the plates start 5 below the axle, above a ball of 50
            GameItemEnum::Gate(gate("High", 56.0)),
            GameItemEnum::Gate(Gate {
                show_bracket: false,
                ..gate("Bare", 50.0)
            }),
            GameItemEnum::Gate(Gate {
                part_group_name: Some("room".to_string()),
                ..gate("Decoration", 50.0)
            }),
        ];
        vpx.collections.clear();
        vpx.gamedata.collections_size = 0;
        vpx.gamedata.gameitems_size = 5;
        let brackets = |vpx: &VPX| -> Vec<Kind> {
            audit_kinds(vpx)
                .into_iter()
                .filter(|finding| matches!(finding, Kind::GateBracketReachesBall { .. }))
                .collect()
        };
        // the 10.8 profile has no bracket colliders
        assert_eq!(brackets(&vpx), vec![]);
        vpx.gamedata.physic_profile = Some(1);
        let findings = brackets(&vpx);
        assert_eq!(
            findings,
            vec![Kind::GateBracketReachesBall {
                item: "Gate \"Low\"".to_string(),
                raise_to: "56.0".to_string(),
            }]
        );
        assert_eq!(findings[0].severity(), Severity::Warning);
    }

    #[test]
    fn a_huge_mesh_is_informational() {
        use crate::vpx::gameitem::primitive::Primitive;
        let mut vpx = clean_vpx();
        vpx.collections.clear();
        vpx.gamedata.collections_size = 0;
        vpx.gameitems = vec![
            GameItemEnum::Primitive(Box::new(Primitive {
                name: "Bake".to_string(),
                num_vertices: Some(2_000_000),
                num_indices: Some(2_100_000),
                ..Primitive::default()
            })),
            GameItemEnum::Primitive(Box::new(Primitive {
                name: "Peg".to_string(),
                num_vertices: Some(131),
                num_indices: Some(396),
                ..Primitive::default()
            })),
        ];
        vpx.gamedata.gameitems_size = 2;
        // replacing every item leaves the template's materials unused
        let findings: Vec<Kind> = audit_kinds(&vpx)
            .into_iter()
            .filter(|finding| !matches!(finding, Kind::UnusedMaterials { .. }))
            .collect();
        assert_eq!(
            findings,
            vec![Kind::HugeMesh {
                item: "Primitive \"Bake\"".to_string(),
                vertices: 2_000_000,
                indices: 2_100_000,
            }]
        );
        assert_eq!(findings[0].severity(), Severity::Info);
    }

    #[test]
    fn a_mesh_vpinball_drops_is_an_error() {
        use crate::vpx::gameitem::primitive::{Primitive, compress_mesh_data};
        use crate::vpx::mesh::test_utils::create_minimal_mesh_data;
        let mesh_primitive = |name: &str| {
            let (vertices, indices, num_vertices, num_indices) = create_minimal_mesh_data();
            Primitive {
                name: name.to_string(),
                use_3d_mesh: true,
                num_vertices: Some(num_vertices),
                num_indices: Some(num_indices),
                compressed_vertices_len: Some(vertices.len() as u32),
                compressed_vertices_data: Some(vertices),
                compressed_indices_len: Some(indices.len() as u32),
                compressed_indices_data: Some(indices),
                ..Primitive::default()
            }
        };
        // the last corner of the triangle points at an eighth vertex
        let beyond: Vec<u8> = [0u16, 1, 7].iter().flat_map(|i| i.to_le_bytes()).collect();
        let mut vpx = clean_vpx();
        vpx.collections.clear();
        vpx.gamedata.collections_size = 0;
        vpx.gameitems = vec![
            GameItemEnum::Primitive(Box::new(mesh_primitive("Fine"))),
            GameItemEnum::Primitive(Box::new(Primitive {
                compressed_indices_data: Some(compress_mesh_data(&beyond).unwrap()),
                ..mesh_primitive("Beyond")
            })),
            GameItemEnum::Primitive(Box::new(Primitive {
                num_vertices: Some(4),
                ..mesh_primitive("Short")
            })),
        ];
        vpx.gamedata.gameitems_size = 3;
        let findings: Vec<Kind> = audit_kinds(&vpx)
            .into_iter()
            .filter(|finding| matches!(finding, Kind::InvalidMesh { .. }))
            .collect();
        assert_eq!(
            findings,
            vec![
                Kind::InvalidMesh {
                    item: "Primitive \"Beyond\"".to_string(),
                    reason: "1 of 3 mesh indices point beyond its 3 vertices".to_string(),
                },
                Kind::InvalidMesh {
                    item: "Primitive \"Short\"".to_string(),
                    reason: "mesh does not read (Primitive Short declares 4 vertices but its mesh data holds 3)".to_string(),
                },
            ]
        );
        assert_eq!(findings[0].severity(), Severity::Error);
        assert_eq!(
            findings[0].to_string(),
            "Primitive \"Beyond\": 1 of 3 mesh indices point beyond its 3 vertices; vpinball 10.9 drops the mesh, so the part is not drawn and has no collision, earlier versions can crash on it"
        );
    }

    fn translucent_primitives(vpx: &VPX) -> Vec<Kind> {
        audit_kinds(vpx)
            .into_iter()
            .filter(|finding| matches!(finding, Kind::OpaquePrimitiveTranslucency { .. }))
            .collect()
    }

    #[test]
    fn translucency_on_an_opaque_primitive_is_reported() {
        use crate::vpx::gameitem::primitive::Primitive;
        use crate::vpx::image::ImageData;
        use crate::vpx::pinbinary::PinBinary;
        let image = |name: &str, alpha: u8, is_opaque: Option<bool>| {
            let mut png = Vec::new();
            ::image::RgbaImage::from_pixel(2, 2, ::image::Rgba([1, 2, 3, alpha]))
                .write_to(
                    &mut std::io::Cursor::new(&mut png),
                    ::image::ImageFormat::Png,
                )
                .expect("encodes");
            ImageData {
                name: name.to_string(),
                path: format!("{name}.png"),
                width: 2,
                height: 2,
                is_opaque,
                jpeg: Some(PinBinary {
                    path: format!("{name}.png"),
                    name: name.to_string(),
                    internal_name: None,
                    data: png,
                }),
                ..Default::default()
            }
        };
        let translucent = |name: &str| Primitive {
            name: name.to_string(),
            disable_lighting_below: Some(0.5),
            ..Primitive::default()
        };
        let mut vpx = clean_vpx();
        vpx.version = crate::vpx::version::Version::new(1080);
        vpx.images = vec![
            image("solid", 255, None),
            image("cutout", 128, None),
            // the stored flag wins over the pixels
            image("flagged", 255, Some(false)),
        ];
        let mut clear = crate::vpx::material::Material::default();
        clear.name = "Clear".to_string();
        clear.opacity_active = true;
        clear.opacity = 0.5;
        vpx.gamedata
            .materials
            .get_or_insert_with(Vec::new)
            .push(clear);
        vpx.gameitems = vec![
            translucent("Bare"),
            Primitive {
                image: "Solid".to_string(),
                ..translucent("Textured")
            },
            Primitive {
                disable_lighting_below: None,
                ..translucent("Default")
            },
            Primitive {
                static_rendering: true,
                ..translucent("Static")
            },
            Primitive {
                is_visible: false,
                ..translucent("Hidden")
            },
            Primitive {
                material: "clear".to_string(),
                ..translucent("Glass")
            },
            Primitive {
                image: "cutout".to_string(),
                ..translucent("Cutout")
            },
            Primitive {
                image: "flagged".to_string(),
                ..translucent("Flagged")
            },
        ]
        .into_iter()
        .map(|primitive| GameItemEnum::Primitive(Box::new(primitive)))
        .collect();
        let findings = translucent_primitives(&vpx);
        assert_eq!(
            findings,
            vec![
                Kind::OpaquePrimitiveTranslucency {
                    item: "Primitive \"Bare\"".to_string(),
                },
                Kind::OpaquePrimitiveTranslucency {
                    item: "Primitive \"Textured\"".to_string(),
                },
            ]
        );
        assert_eq!(findings[0].severity(), Severity::Warning);
    }

    #[test]
    fn a_table_from_before_10_8_has_its_translucency_switched_off_at_load() {
        use crate::vpx::gameitem::primitive::Primitive;
        let mut vpx = clean_vpx();
        let mut plastic = crate::vpx::material::Material::default();
        plastic.name = "Plastic".to_string();
        vpx.gamedata
            .materials
            .get_or_insert_with(Vec::new)
            .push(plastic);
        vpx.gameitems = vec![GameItemEnum::Primitive(Box::new(Primitive {
            name: "Ramp".to_string(),
            material: "Plastic".to_string(),
            disable_lighting_below: Some(0.5),
            ..Primitive::default()
        }))];
        vpx.gameitems
            .push(GameItemEnum::Primitive(Box::new(Primitive {
                name: "Bare".to_string(),
                disable_lighting_below: Some(0.5),
                ..Primitive::default()
            })));
        vpx.version = crate::vpx::version::Version::new(1080);
        assert_eq!(translucent_primitives(&vpx).len(), 2);
        vpx.version = crate::vpx::version::Version::new(1072);
        assert_eq!(translucent_primitives(&vpx), vec![]);
    }

    #[test]
    fn a_light_with_a_zero_fade_speed_cannot_fade() {
        use crate::vpx::gameitem::light::Light;
        let lit = |name: &str, fader: Option<Fader>, up: f32, down: f32, intensity: f32| {
            GameItemEnum::Light(Light {
                name: name.to_string(),
                fader,
                fade_speed_up: up,
                fade_speed_down: down,
                intensity,
                ..Light::default()
            })
        };
        let light =
            |name: &str, fader: Option<Fader>, up: f32, down: f32| lit(name, fader, up, down, 1.0);
        let mut vpx = clean_vpx();
        vpx.collections.clear();
        vpx.gamedata.collections_size = 0;
        vpx.gameitems = vec![
            light("fine", Some(Fader::Linear), 0.2, 0.2),
            light("instant", Some(Fader::None), 0.0, 0.0),
            light("stuck", None, 0.0, 0.0),
            light("halfway", Some(Fader::Incandescent), 0.2, -1.0),
            light("nan", Some(Fader::Linear), f32::NAN, 0.2),
            light("inf", Some(Fader::Linear), f32::INFINITY, 0.2),
        ];
        // saved dark, with the zero the editor writes in that case
        vpx.gameitems
            .push(lit("dark", Some(Fader::Linear), 0.0, 0.0, 0.0));
        vpx.gamedata.gameitems_size = vpx.gameitems.len() as u32;
        // replacing every item leaves the template's materials unused
        let findings: Vec<Kind> = audit_kinds(&vpx)
            .into_iter()
            .filter(|finding| !matches!(finding, Kind::UnusedMaterials { .. }))
            .collect();
        let messages: Vec<(String, Severity)> = findings
            .iter()
            .map(|finding| (finding.to_string(), finding.severity()))
            .collect();
        assert_eq!(
            messages,
            vec![
                (
                    "Light \"stuck\": fade speeds are 0, state changes never show".to_string(),
                    Severity::Warning
                ),
                (
                    "Light \"halfway\": fade down speed is -1, state changes never show"
                        .to_string(),
                    Severity::Warning
                ),
                (
                    "Light \"nan\": fade up speed is NaN, state changes never show".to_string(),
                    Severity::Warning
                ),
                (
                    "Light \"dark\": fade speeds are 0, state changes never show".to_string(),
                    Severity::Suggestion
                ),
            ]
        );
        assert_eq!(
            findings[0],
            Kind::LightCannotFade {
                item: "Light \"stuck\"".to_string(),
                up: Some("0".to_string()),
                down: Some("0".to_string()),
                lit: true,
            }
        );
    }
}
