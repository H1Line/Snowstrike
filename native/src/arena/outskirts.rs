//! The four rotated quarters of Maps/outskirts.gd and the square storm front.
mod build;
mod quarters;

use super::{Arena, Block, Map, Shape, Surface, district::Sign, hull::Hull, spatial::Spatial};
use glam::{Vec3, vec3};
use std::{f32::consts::FRAC_PI_2, sync::LazyLock};

pub const HALF: f32 = 210.;
pub const COLORS: [u32; 4] = [0xf55e36, 0x45b4e8, 0x40c792, 0xb78cf3];
pub const CAMPS: [(f32, f32); 4] = [(81., 33.), (149., 39.), (86., 41.), (174., 42.)];
pub const ANTENNAS: [Option<(f32, f32)>; 4] = [Some((119., 53.)), None, None, Some((195., 111.))];

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Storm {
    pub phase: usize,
    pub radius: f64,
    pub moving: bool,
    pub countdown: u32,
}

impl Storm {
    const STOPS: [f64; 5] = [210., 162., 99., 49., 20.];
    const STARTS: [f64; 4] = [100., 210., 300., 375.];
    const TRAVEL: f64 = 30.;

    pub fn at(seconds: f64) -> Self {
        let mut storm = Self {
            phase: 0,
            radius: Self::STOPS[0],
            moving: false,
            countdown: 0,
        };
        for (i, start) in Self::STARTS.into_iter().enumerate() {
            let elapsed = seconds - start;
            if elapsed < 0. {
                storm.countdown = (-elapsed).ceil() as u32;
                break;
            }
            storm.phase = i + 1;
            let (a, b) = (Self::STOPS[i], Self::STOPS[i + 1]);
            storm.radius = a + (b - a) * (elapsed / Self::TRAVEL).min(1.);
            if elapsed < Self::TRAVEL {
                storm.moving = true;
                storm.countdown = (Self::TRAVEL - elapsed).ceil() as u32;
                break;
            }
        }
        storm
    }

    pub fn outside(self, at: Vec3) -> bool {
        self.phase > 0 && f64::from(at.x.abs().max(at.z.abs())) > self.radius
    }

    pub fn damage(self) -> u16 {
        [0, 4, 8, 13, 20][self.phase]
    }
}

pub struct Outskirts {
    pub side: u8,
    pub storm: Storm,
    pub timber: super::timber::Timber,
}

impl Default for Outskirts {
    fn default() -> Self {
        Self {
            side: 0,
            storm: Storm::at(0.),
            timber: super::timber::Timber::default(),
        }
    }
}

impl Outskirts {
    pub fn trampolines(quarter: usize) -> [Vec3; 4] {
        let yaw = quarter as f32 * FRAC_PI_2;
        [(0., 160.), (-9., 64.), (121., 25.), (116., 134.)]
            .map(|(x, z)| vec3(x, 0.04, z).rotate_y(yaw))
    }

    pub fn surface(map: &Arena, at: Vec3) -> Vec3 {
        map.ray(at.with_y(60.), at.with_y(-1.), false)
            .map_or(at, |hit| hit.point)
            + Vec3::Y * 0.12
    }

    pub fn spawn(&self, map: &Arena, team: u8, rank: usize, deaths: u16) -> (Vec3, f32) {
        // The script computes scalar angles and the front in double precision
        // before storing them in the single-precision spawn transform.
        let yaw = (f64::from(self.side) * std::f64::consts::FRAC_PI_2
            + f64::from(team) * std::f64::consts::PI) as f32;
        let lane = (rank + 3 * usize::from(deaths)) % 10;
        let mut x = (lane as f32 - 4.5) * 5.;
        let stagger = (lane % 2) as f32;
        let at = if self.storm.phase == 0 {
            vec3(x, 0.12, 191. + stagger * 4.).rotate_y(yaw)
        } else {
            let r = self.storm.radius;
            x = (f64::from(x) * (r / 32.).min(1.)) as f32;
            let z = r - (r * 0.4).min(22.) - f64::from(stagger) * 3.;
            Self::surface(map, vec3(x, 0.12, z as f32).rotate_y(yaw))
        };
        (at, yaw)
    }

    pub fn restrict(at: Vec3) -> Vec3 {
        at.clamp(vec3(-209.6, -10., -209.6), vec3(209.6, 100., 209.6))
    }

    pub fn signs() -> &'static [Sign] {
        static SIGNS: LazyLock<[Sign; 4]> = LazyLock::new(|| {
            std::array::from_fn(|i| {
                let yaw = i as f32 * FRAC_PI_2;
                let color = COLORS[i];
                Sign {
                    at: vec3(0., 4.52, 165.).rotate_y(yaw),
                    yaw,
                    text: [
                        "ЛЕДОВАЯ ТРАССА",
                        "ЦЕХ СБОРКИ",
                        "ПОЛИГОН ХУА",
                        "МЕТЕОСТАНЦИЯ",
                    ][i],
                    pixels: 0.012,
                    size: 54.,
                    outline: 14.,
                    tint: [16, 8, 0].map(|shift| {
                        (0.58 * ((color >> shift) & 255) as f32 + 0.42 * 255.).round() as u8
                    }),
                    edge: [0x14, 0x24, 0x43],
                }
            })
        });
        &*SIGNS
    }

    pub fn hills() -> &'static [Hill] {
        &HILLS
    }
}

pub struct Hill {
    pub center: Vec3,
    pub size: Vec3,
    pub yaw: f32,
    pub distant: bool,
    hull: Option<Hull>,
}

// The collision hulls are shared by every match, just like district stairs.
// The far ridges only contribute to the skyline.
static HILLS: LazyLock<Vec<Hill>> = LazyLock::new(|| {
    let mut peaks = Vec::new();
    for i in 0..4 {
        let q = i as f32;
        let yaw = q * FRAC_PI_2;
        let mut hill = |x, z, r: f32, h: f32| {
            peaks.push(Hill {
                center: vec3(x, h * 0.5 - 0.05, z).rotate_y(yaw),
                size: vec3(r * 2., h + 0.1, r * 2.),
                yaw,
                distant: false,
                hull: Some(Hull::hill(r, h + 0.1)),
            });
        };
        hill(25., 61., 17., 5.);
        hill(80., 85., 29., 9.);
        hill(107., 158. + q * 5., if i == 3 { 10. } else { 14. }, 6. + q);
        hill(159. + q * 3., 112., if i == 2 { 8. } else { 13. }, 4. + q);
        if i != 0 {
            hill(-43., 180., 11., 4. + q);
        }
        if i == 3 {
            for (x, z) in [(131., 157.), (160., 175.), (189., 157.)] {
                hill(x, z, 18., 8.);
            }
        }
        for j in 0..8 {
            let j = j as f32;
            let h = 63. + 26. * (j * 2.7 + q).sin();
            peaks.push(Hill {
                center: vec3(j * 66. - 225., h * 0.5 - 0.3, 347. + 16. * (j * 3.).sin())
                    .rotate_y(yaw),
                size: vec3(174., h, 174.),
                yaw,
                distant: true,
                hull: None,
            });
        }
    }
    peaks
});

impl Arena {
    pub(super) fn outskirts() -> Self {
        let mut map = Self {
            map: Map::Outskirts,
            outskirts: Some(Box::default()),
            ..Self::default()
        };
        map.blocks.push(Block::solid(
            vec3(0., -0.5, 0.),
            vec3(1400., 1., 1400.),
            Surface::Snow,
        ));
        for hill in HILLS.iter() {
            if let Some(hull) = &hill.hull {
                map.blocks.push(Block {
                    shape: Shape::Bank {
                        yaw: hill.yaw,
                        hull,
                    },
                    ..Block::solid(hill.center, hill.size, Surface::Snow)
                });
            }
        }
        build::Builder::new(&mut map).build();
        map.index = Spatial::new(&map.blocks);
        map
    }
}
