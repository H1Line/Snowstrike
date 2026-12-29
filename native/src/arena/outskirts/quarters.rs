//! Authored positions in quarter-local coordinates, before scenery clearance.
use super::build::Builder;
use crate::arena::Part::{self, *};
use glam::{Vec2, vec3};
use std::f32::consts::{FRAC_PI_2 as RIGHT, FRAC_PI_4 as DIAGONAL, PI, TAU};

const GARAGE: [Part; 6] = [Garage0, Garage1, Garage2, Garage3, Garage4, Garage5];
const PLAY: [Part; 3] = [Play0, Play1, Play2];
pub(super) const CAMPS: [(f32, f32); 4] = [(81., 33.), (149., 39.), (86., 41.), (174., 42.)];

impl Builder<'_> {
    pub(super) fn quarter(&mut self, i: usize) {
        let high = [7.16, 7.16, 17.21, 7.22][i];
        let roof = if i == 1 { 3.81 } else { 3.41 };
        for side in [-1., 1.] {
            let x = side * [17., 22., 14., 19.][i];
            if i == 1 {
                self.turn(Annex, x, 172., PI);
            } else {
                for j in 0..if i == 2 { 2 } else { 3 } {
                    self.turn(GARAGE[j + i], x + 6. * (j as f32 - 1.), 172., PI);
                }
                self.ground(if i == 3 { Steps340 } else { PloughBank }, x, 179.47);
            }
            self.turn(Van, x * 2., 151., RIGHT);
            self.ground(Lamp, x + 10., 168.);
            self.pad(vec3(x * 0.41, 0., 185.), vec3(x, roof, 172.));
            self.zip(
                vec3(x, roof, 170.),
                vec3(side * [11., 12., 11., 10.][i], high, 125.),
                26.,
            );
        }
        self.ground(Cover3, 0., 179.);
        match i {
            0 => {
                self.ground(School, 0., 124.);
                self.turn(FireEscape, -8.9, 130.18, -RIGHT);
                self.ground(Court, -39., 137.);
                self.ground(Swing, -21., 140.);
            }
            1 => {
                for x in [-12., 0., 12.] {
                    self.ground(HeatExchange, x, 124.);
                }
                self.ground(Steps716, 0., 136.2);
                self.ground(Pipe24, -32., 136.);
                self.ground(Slide515, -31., 143.9);
            }
            2 => {
                self.flats(0., 124.);
                self.ground(Pavilion, -24., 140.);
                self.pad(vec3(0., 0., 147.), vec3(5., high, 126.));
                for j in 0..5 {
                    self.ground(Seat, -9. + 5. * j as f32, 135.);
                }
            }
            _ => {
                for x in [-10., 0., 10.] {
                    self.ground(Tower, x, 124.);
                }
                self.ground(Slide716, 0., 135.4);
                self.ground(Steps716, 10., 135.4);
                for j in 0..4 {
                    self.ground(Floe, -28. + j as f32 * 7., 149.);
                }
            }
        }
        self.turn([Boiler, HeatExchange, School, Tower][i], 43., 115., -RIGHT);
        self.turn(Annex, -38., 113., RIGHT);
        self.ground(Van, 16., 101.);
        self.ground(Lamp, -16., 117.);
        self.ground(Cover2, 25., 131.);
        self.ground(Drums, 37., 98.);
        self.pad(vec3(22., 0., 107.), vec3(42., 7.16, 115.));
        self.pad(vec3(-10., high, 123.), vec3(-38., 3.81, 113.));
        self.zip(vec3(0., high, 122.), vec3(0., 3.41, 29.), 32.);
        self.zip(vec3(44., 7.16, 114.), vec3(112., 3.81, 38.), 29.);

        for (x, part) in [(-6., Garage1), (0., Garage2), (6., Garage3)] {
            self.ground(part, x, 28.);
        }
        self.ground(PloughBank, 6., 35.47);
        self.prop(Cover1, vec3(-6., 3.41, 28.), 0.);
        self.pad(vec3(6., 3.41, 26.), vec3(28., 3.41, 0.));
        self.turn(Cover3, 11., 10., DIAGONAL);
        self.ground(Lamp, -12., 24.);
        self.turn(Van, -17., 53., DIAGONAL);
        self.ground(Cover2, 13., 82.);
        self.pad(vec3(-18., 0., 78.), vec3(-4., 3.41, 30.));
        for (x, z) in [
            (52., 54.),
            (59., 115.),
            (94., 187.),
            if i == 2 { (110., 196.) } else { (134., 157.) },
            (198., 107.),
            (66., 193.),
            (-30., 84.),
            (-31., 32.),
            (18., 144.),
        ] {
            for j in 0..7 {
                let a = j as f64 * 2.4 + i as f64;
                let r = j as f64 * 1.6;
                self.turn(
                    [Spruce, Birch, Fir][j % 3],
                    (x + a.sin() * r) as f32,
                    (z + a.cos() * r) as f32,
                    j as f32,
                );
            }
        }
        match i {
            0 => {
                self.estate();
                self.fort();
            }
            1 => self.factory(),
            2 => self.rink(),
            _ => self.forest(),
        }
        self.landmarks(i);
        self.experiments(i);
        self.neighborhood(i);
        for (x, z) in [(0., 160.), (-9., 64.), (121., 25.), (116., 134.)] {
            self.trampoline(vec3(x, 0., z));
        }
        self.border(i);
    }

    fn estate(&mut self) {
        for z in [135., 174.] {
            self.flats(75., z);
            for x in [65., 85.] {
                self.prop(Cover2, vec3(x, 17.21, z - 3.), 0.);
                self.ground(Lamp, x - 1., z + 9.);
            }
        }
        for (j, &garage) in GARAGE[..4].iter().enumerate() {
            self.turn(garage, 48., 148. + 6. * j as f32, RIGHT);
            self.turn(Seat, 61. + 6. * j as f32, 164., PI);
        }
        self.ground(Play0, 75., 154.);
        self.ground(Swing, 64., 151.);
        self.ground(Snowman, 84., 158.);
        self.ground(Van, 54., 184.);
        self.turn(PloughBank, 55.47, 154., RIGHT);
        self.pad(vec3(48., 3.41, 149.), vec3(65., 17.21, 136.));
        self.pad(vec3(84., 0., 151.), vec3(77., 17.21, 173.));
        self.zip(vec3(79., 17.21, 171.), vec3(79., 17.21, 138.), 21.);
        self.zip(vec3(75., 17.21, 132.), vec3(78., 16.22, 85.), 28.);
        self.ground(Annex, 118., 108.);
        self.zip(vec3(118., 3.81, 109.), vec3(144., 7.22, 144.), 24.);
        self.ground(School, 160., 80.);
        self.ground(Slide716, 153., 92.5);
        self.pad(vec3(132., 0., 71.), vec3(150., 7.16, 80.));
        self.zip(vec3(170., 7.16, 82.), vec3(184., 7.22, 144.), 30.);
        for x in [136., 184.] {
            for z in [59., 78., 97.] {
                self.ground(Pavilion, x, z);
            }
        }
    }

    fn fort(&mut self) {
        for x in [144., 184.] {
            for z in [144., 184.] {
                self.ground(Tower, x, z);
                let wx = x + if x == 144. { 9.45 } else { -9.45 };
                let sign = if z == 144. { 1. } else { -1. };
                let yaw = if z == 144. { 0. } else { PI };
                self.turn(WallLanding, wx, z, yaw).pose.scale.x = 1.13;
                self.turn(Wall10, x, z + sign * 9.45, RIGHT).pose.scale.x = 1.13;
                self.turn(
                    if x == 144. { Steps540 } else { Slide540 },
                    wx,
                    z + sign * 7.94,
                    yaw,
                );
                self.ground(Lamp, x - 6., z + 6.);
                self.turn(Cover3, x + 7., z - 7., RIGHT);
            }
            self.turn(Arch, x, 164., RIGHT);
            self.ground(Arch, 164., x);
        }
        self.ground(Pavilion, 164., 164.);
        self.ground(Stock, 156., 159.);
        self.ground(Snowman, 171., 169.);
        self.pad(vec3(156., 0., 167.), vec3(144., 7.22, 184.));
        self.pad(vec3(172., 0., 161.), vec3(184., 7.22, 144.));
        self.zip(vec3(144., 7.22, 184.), vec3(184., 7.22, 184.), 22.);
        self.zip(vec3(144., 7.22, 181.), vec3(90., 17.21, 174.), 26.);
    }

    fn factory(&mut self) {
        self.ground(Boiler, 148., 65.);
        self.turn(Boiler, 192., 65., PI);
        self.ground(Pipe24, 170., 65.);
        self.ground(Steps515, 166., 72.4);
        self.turn(Slide515, 174., 57.6, PI);
        self.ground(HeatExchange, 153., 88.);
        self.turn(Van, 177., 84., RIGHT);
        for (j, &garage) in GARAGE[..5].iter().enumerate() {
            let f = j as f32;
            self.turn(garage, 183., 89. + 6. * f, RIGHT);
            self.turn([Drums, Stock, Tyres][j % 3], 135. + 7. * f, 50., f);
            self.ground(Lamp, 133. + 14. * f, 79.);
        }
        self.zip(vec3(82., 16.22, 85.), vec3(142., 7.16, 67.), 28.);
        self.pad(vec3(127., 0., 72.), vec3(145., 7.16, 67.));
        self.pad(vec3(196., 0., 84.), vec3(194., 7.16, 66.));
        self.zip(vec3(197., 7.16, 65.), vec3(184., 7.22, 144.), 30.);
        for z in [144., 168.] {
            for x in [144., 168.] {
                self.ground(Boiler, x, z);
                self.ground(Lamp, x - 9., z + 11.);
                self.ground(Drums, x, z + 10.);
            }
        }
        self.ground(Tower, 184., 144.);
        for j in 0..6 {
            self.ground(Pipe24, 56. + 24. * j as f32, 188.);
            self.turn(Van, 54. + 23. * j as f32, 198., RIGHT);
        }
        self.turn(Steps515, 63., 180.1, PI);
        self.ground(Slide515, 176., 195.9);
        self.zip(vec3(82., 5.16, 188.), vec3(80., 16.22, 87.), 33.);
        self.pad(vec3(96., 5.16, 188.), vec3(136., 5.16, 188.));
        self.pad(vec3(158., 0., 182.), vec3(170., 7.16, 169.));
        for j in 0..6 {
            let x = (j % 3 * 13) as f32;
            let z = (j / 3 * 22) as f32;
            self.ground(HeatExchange, 60. + x, 134. + z);
            self.ground(Stock, 59. + x, 143. + z);
        }
        self.zip(vec3(64., 7.16, 136.), vec3(143., 7.16, 145.), 30.);
        self.pad(vec3(88., 0., 172.), vec3(84., 7.16, 156.));
    }

    fn rink(&mut self) {
        for x in 0..8 {
            for z in 0..6 {
                self.ground(Floe, 133. + x as f32 * 7., (133. + z as f64 * 9.12) as f32);
            }
        }
        for j in 0..9 {
            for z in [125., 186.] {
                let x = 130. + j as f32 * 7.;
                self.turn(Seat, x, z, if z > 150. { PI } else { 0. });
                self.ground(Lamp, x, z + if z > 150. { 3. } else { -3. });
            }
        }
        for x in [125., 191.] {
            self.ground(Tower, x, 155.);
            for z in [135., 176.] {
                self.ground(Pavilion, x, z);
            }
            for z in [144., 166.] {
                self.turn(Fence8, x, z, RIGHT);
            }
            self.pad(vec3(x + 5., 0., 145.), vec3(x, 7.22, 155.));
        }
        self.zip(vec3(125., 7.22, 155.), vec3(191., 7.22, 155.), 30.);
        self.zip(vec3(125., 7.22, 152.), vec3(78., 16.22, 85.), 28.);
        for (j, play) in PLAY.into_iter().enumerate() {
            self.turn(
                Cover3,
                145. + j as f32 * 12.,
                150. + 8. * (j % 2) as f32,
                RIGHT,
            );
            self.ground(play, 62. + j as f32 * 13., 159.);
            self.ground(Swing, 62. + j as f32 * 13., 148.);
        }
        self.ground(School, 74., 177.);
        self.turn(FireEscape, 65.1, 183.18, -RIGHT);
        self.ground(Slide716, 83., 189.5);
        self.pad(vec3(53., 0., 155.), vec3(69., 7.16, 178.));
        self.zip(vec3(86., 7.16, 177.), vec3(123., 7.22, 157.), 23.);
        for x in [144., 180.] {
            self.flats(x, 88.);
            for (j, &garage) in GARAGE[..4].iter().enumerate() {
                self.ground(garage, x - 9. + j as f32 * 6., 53.);
            }
            self.pad(vec3(x, 0., 66.), vec3(x, 17.21, 86.));
        }
        self.zip(vec3(180., 17.21, 91.), vec3(191., 7.22, 152.), 28.);
        self.zip(vec3(143., 17.21, 85.), vec3(82., 16.22, 84.), 30.);
    }

    fn forest(&mut self) {
        for j in 0..3 {
            let x = (131 + j * 29) as f32;
            let z = (157 + 18 * (j % 2)) as f32;
            self.prop(Tower, vec3(x, 8., z), 0.);
            self.pad(vec3(x, 0., z - 26.), vec3(x, 15.22, z));
            if j > 0 {
                self.zip(vec3(x - 27., 15.22, 332. - z), vec3(x - 2., 15.22, z), 24.);
            }
            for k in 0..6 {
                let f = k as f32;
                self.turn(Spruce, x - 10. + 4. * f, 198., f);
                self.turn(Birch, x + 9., 133. - 6. * f, f);
            }
        }
        self.zip(vec3(130., 15.22, 156.), vec3(81., 16.22, 85.), 31.);
        for j in 0..5 {
            let x = (60 + j * 12) as f32;
            self.ground(Pavilion, x, 127.);
            self.ground(Snowman, x - 4., 133.);
            self.ground(Lamp, x + 5., 134.);
            for k in 0..4 {
                self.turn(
                    Fir,
                    x + (k as f32 * 5.).sin() * 4.,
                    (141 + k * 11) as f32,
                    j as f32,
                );
            }
        }
        self.ground(Annex, 75., 188.);
        self.pad(vec3(76., 0., 167.), vec3(75., 3.81, 188.));
        self.zip(vec3(77., 3.81, 186.), vec3(130., 15.22, 159.), 27.);
        for j in 0..7 {
            self.turn(Van, (128 + 10 * j) as f32, 63., RIGHT);
            self.ground(Tyres, (127 + 10 * j) as f32, 68.);
            self.turn(GARAGE[j % 6], 142., (77 + j * 6) as f32, -RIGHT);
        }
        self.turn(PloughBank, 134.53, 89., -RIGHT);
        self.zip(vec3(140., 3.41, 90.), vec3(78., 16.22, 84.), 25.);
        self.pad(vec3(142., 3.41, 106.), vec3(131., 15.22, 157.));
    }

    fn landmarks(&mut self, i: usize) {
        self.prop(Tower, vec3(80., 9., 85.), 0.);
        self.pad(vec3(105., 0., 104.), vec3(80., 16.22, 85.));
        for j in 0..12 {
            let a = TAU * j as f32 / 12.;
            self.turn(
                [Lamp, Birch, Cover1, Fir][j % 4],
                80. + a.cos() * 34.,
                85. + a.sin() * 34.,
                a,
            );
        }
        self.ground([Pavilion, HeatExchange, Play2, Tower][i], 39., 39.);
        self.ground(Snowman, 35., 46.);
        self.ground([Swing, Stock, Van, Drums][i], 44., 28.);
        self.ground(PLAY[(i + 1) % 3], 28., 41.);
        self.ground(Lamp, 33., 34.);
        self.ground(Seat, 40., 31.);
        self.ground(Floe, 16., 43.);
        self.ground(Floe, 16., 52.);
        self.prop([Lookout, Garage5, Fir, Play1][i], vec3(25., 5., 61.), 0.);
        if i != 1 {
            self.prop(Cover2, vec3(25., 5., 57.5), 0.);
        }
        self.ground(Stock, 4., 52.);
        self.ground(Tyres, 5., 56.);
        self.ground(Snowbank, 5., 70.);
        self.ground([Pavilion, Boiler, Annex, Spruce][i], 38., 86.);
        self.turn(Van, 106., 119., DIAGONAL);
        self.ground(Lamp, 114., 124.);
        self.ground(Drums, 119., 120.);
        self.ground(Stock, 100., 126.);
        for j in [0, 4, 5, 6, 8, 9] {
            let x = if j % 2 == 1 { -18. } else { 18. };
            let z = (42 + j * 12) as f32;
            self.turn(
                [Lamp, Snowbank, Stock, Seat, Snowman][(j + i) % 5],
                x,
                z,
                RIGHT,
            );
            self.ground(Birch, x + 3., z + 2.);
        }
        for j in 0..10 {
            let x = (12 + j * 20) as f32;
            self.turn(Snowbank, x, 205., j as f32);
            self.ground(Spruce, x + 5., 203.);
            self.ground(Lamp, x - 2., 205.);
        }
        for j in 0..4 {
            let f = j as f32;
            self.turn(Cover2, 12. + f * 4., 16. + f * 4., DIAGONAL);
            self.ground(
                [Tyres, Stock, Seat, Drums][(i + j) % 4],
                61. + f * 12.,
                33. + 3. * f.sin(),
            );
            self.ground(Lamp, 61. + f * 12., 29.);
        }
    }

    fn border(&mut self, i: usize) {
        self.solid(vec3(0., 49., 210.5), vec3(422., 102., 1.));
        for j in -9..9 {
            let x = (j as f32 + 0.5) * 420. / 18.;
            let fence = self.ground(Fence24, x, 210.);
            fence.pose.scale.x = 420. / 432.;
            fence.fence = true;
            // All eight lights paired with the floor are on the western edge.
            self.ground(Lamp, x, 216.).ground_light = i == 3 && j >= 7;
            self.ground(Birch, x - 6., 219.);
            self.ground(Fir, x + 5., 225.);
            if j % 3 == 0 {
                for (k, &garage) in GARAGE[..3].iter().enumerate() {
                    self.turn(garage, x + 6. * k as f32, 233., PI).ground_light =
                        i == 3 && j == 6 && k == 0;
                }
            } else {
                self.turn(Van, x, 228., RIGHT);
            }
        }
        for j in -7..8 {
            let f = j as f32;
            if j % 3 != 0 {
                self.turn(Flats, f * 34., 252. + 7. * (f * 3.).cos(), PI);
            } else {
                self.turn(Boiler, f * 34., 254., PI).ground_light = i == 3;
            }
            for k in 0..5 {
                self.turn(
                    Spruce,
                    f * 34. + k as f32 * 6.,
                    265. + ((j + k) as f32).sin() * 4.,
                    k as f32,
                );
            }
            self.turn(
                Flats,
                f * 37. + 12.,
                287.,
                if j % 2 != 0 { RIGHT } else { 0. },
            );
        }
    }

    fn experiments(&mut self, i: usize) {
        match i {
            0 => {
                for j in 0..5 {
                    let x = 2. * (j as f32 * 1.7).sin();
                    let z = (44 + 10 * j) as f32;
                    self.ground(Marker, x, z);
                    self.ground(Floe, x, z);
                }
                self.ground(Pipe24, -1., 96.);
                self.ground(Steps515, -10., 103.9);
                self.turn(Slide515, 7., 88.1, PI);
                self.prop(Pennant, vec3(-5., 5.16, 96.), 0.);
                self.ground(Lookout, -26., 96.);
                for j in 0..4 {
                    self.turn(Seat, -15., 37. + 4. * j as f32, RIGHT);
                }
            }
            1 => {
                for (j, &garage) in GARAGE[..4].iter().enumerate() {
                    self.turn(garage, -21., 87. + 6. * j as f32, RIGHT);
                    self.ground(Drums, -7., 89. + 6. * j as f32);
                }
                self.turn(PloughBank, -13.53, 99., RIGHT);
                self.ground(Pipe16, 1., 75.);
                self.ground(Steps515, 6., 82.9);
                for j in 0..3 {
                    self.turn(Stock, 12., 34. + j as f32 * 6., RIGHT);
                    self.ground(Tyres, 8., 41. + j as f32 * 5.);
                }
                self.turn(Fence16, -12., 43., RIGHT);
            }
            2 => {
                for side in [-1., 1.] {
                    self.ground(Arch, side * 7., 86.);
                    self.ground(Lookout, side * 10., 99.);
                    self.ground(Steps300, side * 10., 104.55);
                    self.ground(Snowman, side * 5., 64.);
                }
                self.ground(Target, 0., 54.);
                for j in 0..5 {
                    self.ground(Cover1, (-12 + j * 5) as f32, (46 + 5 * (j % 2)) as f32);
                }
            }
            _ => {
                self.ground(HeatExchange, -12., 98.);
                self.ground(Steps716, -12., 110.2);
                self.turn(Slide716, -12., 85.8, PI);
                for j in 0..4 {
                    let x = (-9 + j * 5) as f32;
                    let z = ((j % 2) * 7) as f32;
                    self.turn(Van, x, 47. + z, DIAGONAL);
                    self.ground(Snowbank, x, 51. + z);
                }
                self.ground(Stock, 7., 109.);
                self.ground(Drums, 4., 110.);
            }
        }
        let (x, z) = CAMPS[i];
        self.ground([HeatExchange, Annex, Pavilion, School][i], x, z);
        for side in [-1., 1.] {
            self.turn(Fence12, x + side * 19., z, RIGHT);
            self.ground(Lamp, x + side * 10., z - 8.).fixed = true;
            self.ground(Stock, x + side * 14., z - 10.);
            self.turn(Van, x + side * 10., z + 12., RIGHT);
            self.ground(Pennant, x + side * 17., z + 9.);
        }
        if i == 0 {
            self.ground(Steps716, x, z + 12.2);
        }
        if i == 3 {
            self.turn(FireEscape, x - 8.9, z + 6.18, -RIGHT);
        }
        self.ground(Stock, -27., 155.);
        self.ground(Drums, -24., 153.);
        self.ground(Fence8, -27., 158.);
        for side in [-1., 1.] {
            self.ground(Marker, side * 8., 165.);
            self.ground(Pennant, side * 17., 187.);
            self.ground(Lamp, side * 10., 180.);
            self.ground(Snowbank, side * 22., 185.);
            self.ground(Birch, side * 29., 189.);
            self.turn(Cover2, side * 30., 181., RIGHT);
        }
    }

    fn neighborhood(&mut self, i: usize) {
        match i {
            0 => {
                for (j, &garage) in GARAGE[..4].iter().enumerate() {
                    let x = (180 + j * 6) as f32;
                    self.ground(garage, x, 110.);
                    self.ground(Stock, x, 116.);
                    self.turn(Seat, x, 132., PI);
                }
                self.ground(Steps340, 198., 117.47);
                for x in [180., 191.] {
                    self.ground(Pavilion, x, 124.);
                    self.ground(Snowman, x + 6., 126.);
                }
                for x in [174., 202.] {
                    self.ground(Lamp, x, 119.).fixed = true;
                    self.turn(Fence12, x, 127., RIGHT);
                }
                for j in 0..4 {
                    let x = (99 + j * 6) as f32;
                    self.ground(Van, x, 190.);
                    self.ground(Seat, x, 196.);
                    self.ground(Lamp, x + 2., 197.);
                }
                self.ground(Fence24, 108., 199.);
            }
            1 => {
                for j in 0..3 {
                    let x = (60 + j * 16) as f32;
                    self.ground(Pipe16, x, 38.);
                    self.turn(Van, x, 30., RIGHT);
                    self.ground(Drums, x, 43.);
                }
                self.ground(Steps515, 55., 45.9);
                self.turn(Slide515, 97., 30.1, PI);
                for j in 0..4 {
                    self.ground(Stock, (65 + j * 7) as f32, 46.);
                    self.ground(Tyres, (68 + j * 7) as f32, 49.);
                }
                for (j, &garage) in GARAGE[..5].iter().enumerate() {
                    let z = (82 + j * 6) as f32;
                    self.turn(garage, 132., z, RIGHT);
                    self.ground(Drums, 123., z);
                }
                self.turn(PloughBank, 124.53, 106., -RIGHT);
                self.turn(Fence16, 117., 91., RIGHT);
            }
            2 => {
                self.ground(Court, 66., 129.);
                for side in [-1., 1.] {
                    self.turn(
                        Hoop,
                        66.,
                        129. + side * 11.,
                        if side > 0. { PI } else { 0. },
                    );
                    for j in 0..5 {
                        self.turn(Seat, 66. + side * 10., (119 + j * 5) as f32, -side * RIGHT);
                    }
                    self.turn(Fence24, 66. + side * 12., 129., RIGHT);
                    self.ground(Lamp, 66. + side * 12., 115.);
                }
                for j in 0..3 {
                    self.ground(Floe, 189., 102. + j as f32 * 9.12);
                    self.ground(Marker, 189., 102. + j as f32 * 9.12);
                    self.ground(Cover3, 182., (102 + j * 8) as f32);
                    self.turn(Seat, 196., (102 + j * 8) as f32, -RIGHT);
                }
                self.ground(Lookout, 124., 108.);
                self.ground(Steps300, 124., 113.55);
            }
            _ => {
                for (j, garage) in GARAGE.into_iter().enumerate() {
                    let x = (157 + j * 6) as f32;
                    self.turn(garage, x, 93., PI);
                    self.ground(Tyres, x, 87.);
                    self.ground(Van, x, 78.);
                    self.ground(Drums, x + 3., 73.);
                }
                self.turn(Steps340, 187., 85.53, PI);
                self.ground(Target, 60., 37.);
                for j in 0..3 {
                    self.turn(Cover1, 71., (30 + j * 7) as f32, RIGHT);
                    self.ground(Snowman, 51., (30 + j * 7) as f32);
                    self.turn(Fence8, 48., (29 + j * 8) as f32, RIGHT);
                }
                self.ground(Lookout, 85., 43.);
                self.ground(Slide300, 85., 48.55);
            }
        }
        if i == 0 || i == 3 {
            let (x, z) = if i == 0 { (119., 53.) } else { (195., 111.) };
            let h = 4. + i as f32;
            self.solid(vec3(x, h, z), vec3(2.24, h * 2., 2.24));
            for dx in [-5., 5.] {
                self.turn(Fence8, x + dx, z, RIGHT);
                self.ground(Lamp, x + dx, z + 5.);
                self.ground(Drums, x + dx * 0.6, z - 2.);
            }
        }
        let belts = [
            [
                (151, 57),
                (135, 116),
                (36, 193),
                (69, 195),
                (199, 36),
                (119, 86),
                (27, 119),
            ],
            [
                (193, 162),
                (45, 176),
                (121, 56),
                (131, 124),
                (43, 133),
                (191, 126),
                (31, 196),
            ],
            [
                (102, 194),
                (35, 166),
                (133, 26),
                (141, 109),
                (55, 43),
                (123, 196),
                (193, 68),
            ],
            [
                (50, 181),
                (123, 109),
                (88, 145),
                (30, 90),
                (96, 195),
                (192, 190),
                (57, 151),
            ],
        ];
        for (x, z) in belts[i] {
            for j in 0..16 {
                let offset =
                    Vec2::from_angle((j as f64 * 2.4 + i as f64) as f32) * (j as f32).sqrt() * 2.9;
                self.turn(
                    [Spruce, Fir, Spruce, Birch][j % 4],
                    x as f32 + offset.x,
                    z as f32 + offset.y,
                    j as f32,
                );
            }
            for j in 0..4 {
                self.ground(
                    [Stock, Drums, Snowbank, Tyres][(i + j) % 4],
                    x as f32 - 6. + j as f32 * 4.,
                    z as f32 + 12.,
                );
            }
        }
    }
}
