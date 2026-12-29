//! Residential, school, park and bastion sectors from Maps/Neighbourhood.tscn.
use super::{Arena, Block, Map, Part, Shape, Surface, spatial::Spatial, town::Node};
use crate::{
    movement::{
        Motion,
        transit::{Cable, Pad},
    },
    player::Player,
};
use glam::{Vec3, vec3};
use std::collections::BTreeMap;

#[derive(Default, Debug, Clone, Copy)]
pub struct Area {
    pub center: Vec3,
    pub size: Vec3,
    pub title: &'static str,
}

impl Area {
    fn from(node: Node, at: Vec3, offset: f32) -> Self {
        Self {
            center: at + Vec3::Y * offset,
            size: node.vector("box_override"),
            title: node.get("title").trim_matches('"'),
        }
    }
    pub fn contains(&self, feet: Vec3) -> bool {
        (feet + Vec3::Y * 0.65 - self.center)
            .abs()
            .cmple(self.size * 0.5)
            .all()
    }
}

#[derive(Default)]
pub struct Sector {
    pub title: &'static str,
    pub bounds: Area,
    pub zones: Vec<Area>,
    pub starts: [Vec<(Vec3, f32)>; 2],
}

impl Sector {
    pub fn spawn(&self, team: u8, rank: usize) -> (Vec3, f32) {
        let options = &self.starts[team as usize];
        options[rank % options.len()]
    }
}

pub struct Sign {
    pub at: Vec3,
    pub yaw: f32,
    pub text: &'static str,
    pub pixels: f32,
    pub size: f32,
    pub tint: [u8; 3],
    pub outline: f32,
    pub edge: [u8; 3],
}

pub struct Gate {
    pub from: u8,
    pub to: u8,
    pub block: usize,
    pub open: bool,
}

#[derive(Default)]
pub struct District {
    pub sections: [Sector; 4],
    pub gates: Vec<Gate>,
    pub signs: &'static [Sign],
    pub active: u8,
    pub previous: Option<u8>,
    pub evacuating: Option<u8>,
}

const MAP: &str = include_str!("../../../Maps/Neighbourhood.tscn");
impl District {
    pub fn signs() -> &'static [Sign] {
        // The labels are direct children of the untranslated geometry groups.
        static SIGNS: std::sync::OnceLock<Vec<Sign>> = std::sync::OnceLock::new();
        SIGNS.get_or_init(|| {
            Node::all(MAP)
                .filter(|n| n.attribute("type=\"") == "Label3D")
                .map(|node| Sign {
                    at: node.vector("position"),
                    yaw: node.vector("rotation").y,
                    text: node.get("text").trim_matches('"'),
                    pixels: node.number("pixel_size"),
                    size: node.number("font_size"),
                    tint: node.color("modulate"),
                    outline: node.number("outline_size"),
                    edge: node.color("outline_modulate"),
                })
                .collect()
        })
    }
    pub fn current(&self) -> &Sector {
        &self.sections[self.active as usize]
    }

    pub fn traversable(&self, i: u8) -> bool {
        i == self.active || Some(i) == self.previous || Some(i) == self.evacuating
    }

    pub fn within(&self, feet: Vec3) -> bool {
        self.current().bounds.contains(feet)
            || self
                .previous
                .is_some_and(|i| self.sections[i as usize].bounds.contains(feet))
    }

    pub fn outside(&self, feet: Vec3) -> bool {
        self.evacuating.is_some() && !self.within(feet)
    }

    pub fn needs_exit(&self, feet: Vec3, blocks: &[Block]) -> bool {
        if self.outside(feet) {
            return true;
        }
        let Some(old) = self.evacuating else {
            return false;
        };
        self.gates.iter().any(|gate| {
            if !gate.open || (gate.from != old && gate.to != old) {
                return false;
            }
            let b = blocks[gate.block];
            let local = b.basis().transpose() * (feet + Vec3::Y * 0.9 - b.center);
            let half = b.size * 0.5 + Vec3::splat(0.5);
            local.cmpge(-half).all() && local.cmplt(half).all()
        })
    }

    pub fn restrict(&self, p: &mut Player, motion: &mut Motion, prior: Vec3) {
        if self.within(p.position)
            || (self.outside(prior)
                && self
                    .evacuating
                    .is_some_and(|i| self.sections[i as usize].bounds.contains(p.position)))
        {
            return;
        }
        // An evacuation permits walking out but never walking back in.
        // On ordinary movement preserve the component parallel to the boundary.
        if p.position.distance_squared(prior) < 1.
            && motion.transit.ride.is_none()
            && self.within(prior)
        {
            for axis in [0, 2] {
                let mut candidate = p.position;
                candidate[axis] = prior[axis];
                if self.within(candidate) {
                    p.position = candidate;
                    p.velocity[axis] = 0.;
                    return;
                }
            }
        }
        p.position = prior;
        p.velocity = Vec3::ZERO;
        motion.transit.ride = None;
    }
}

impl Arena {
    pub fn activate(&mut self, active: u8, previous: Option<u8>, evacuating: Option<u8>) {
        let district = self.district.as_mut().expect("district geometry");
        district.active = active;
        district.previous = previous;
        district.evacuating = evacuating;
        self.transit.section = active;
        self.transit.previous = previous;
        let traversable = |i| i == active || Some(i) == previous || Some(i) == evacuating;
        for gate in &mut district.gates {
            gate.open = traversable(gate.from) && traversable(gate.to);
            self.blocks[gate.block].surface = (!gate.open).then_some(Surface::Snow);
        }
    }

    pub(super) fn district() -> Self {
        let mut map = Self {
            map: Map::District,
            ..Default::default()
        };
        let mut layout = District {
            signs: District::signs(),
            ..Default::default()
        };
        map.blocks.push(Block::solid(
            vec3(0., -0.5, 0.),
            vec3(480., 1., 320.),
            Surface::Snow,
        ));
        let mut parents = BTreeMap::new();
        for node in Node::all(MAP) {
            let name = node.attribute("name=\"");
            let kind = node.attribute("type=\"");
            let parent = node.attribute("parent=\"");
            let model = node.attribute("instance=ExtResource(\"");
            let section = parent
                .strip_prefix("Sectors/")
                .map_or(0, |s| s.as_bytes()[0] - b'A');
            let (origin, yaw) = parents.get(parent).copied().unwrap_or((Vec3::ZERO, 0.));
            let mut pose = node.pose(origin);
            pose.angles.y += yaw;
            let at = pose.at;
            if model == "Sector" || matches!(kind, "Node3D" | "StaticBody3D") {
                parents.insert(format!("{parent}/{name}"), (at, pose.angles.y));
            }
            if let Some(part) = Part::named(model) {
                let gate = (part == Part::Gate).then(|| layout.gates.len() - 1);
                if part == Part::Cable {
                    map.transit.lines.last_mut().unwrap().wire =
                        [at, pose.matrix().transform_point3(Vec3::Z)];
                }
                let first_light = map.lights.len();
                map.place(part, pose, gate);
                // In the original scene one mesh spans the entire snowfield.
                // Its eight light slots stay assigned even as the camera moves.
                if matches!(
                    name,
                    "Lamp022"
                        | "Lamp028"
                        | "Lamp030"
                        | "Lamp031"
                        | "Lamp036"
                        | "Lamp038"
                        | "Lamp072"
                        | "Lamp088"
                ) {
                    for light in &mut map.lights[first_light..] {
                        light.ground = true;
                    }
                }
                continue;
            }
            let sector = &mut layout.sections[section as usize];
            match model {
                "Sector" => {
                    layout.sections[node.number("order") as usize].title =
                        node.get("title").trim_matches('"')
                }
                "SectorBoundary" => sector.bounds = Area::from(node, at, 5.),
                "CaptureZone" | "FinalCaptureZone" => sector.zones.push(Area::from(node, at, 1.)),
                "TeamSpawn" => {
                    sector.starts[node.number("team") as usize].push((at, pose.angles.y))
                }
                "HopeHorn" => {}
                "" => match kind {
                    "Node3D" if node.get("kind") == "\"zip\"" => map.transit.lines.push(Cable {
                        section,
                        ends: [at; 2],
                        wire: [Vec3::ZERO; 2],
                        speed: node.number("speed"),
                    }),
                    "Marker3D" if name == "Start" => {
                        map.transit.lines.last_mut().unwrap().ends[0] = at
                    }
                    "Marker3D" if name == "End" => {
                        map.transit.lines.last_mut().unwrap().ends[1] = at
                    }
                    "Marker3D" if name == "Landing" => map.transit.pads.push(Pad {
                        section,
                        origin,
                        landing: Some(at),
                    }),
                    "CollisionShape3D" if node.get("shape") == "SubResource(\"Door\")" => {
                        layout.gates.push(Gate {
                            from: section,
                            to: section + 1,
                            block: map.blocks.len(),
                            open: false,
                        });
                        map.blocks.push(Block {
                            shape: Shape::Wall(yaw),
                            ..Block::solid(at, vec3(6., 4., 0.42), Surface::Snow)
                        });
                    }

                    _ => {}
                },
                _ => panic!("unrecognized district instance {model}"),
            }
        }
        map.index = Spatial::new(&map.blocks);
        map.district = Some(Box::new(layout));
        map
    }
}
