//! Offline equipment editor. The fixed slots and wheel use Inventory/catalog.gd IDs.
use super::{Button, contains};
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};
use snowstrike::{
    throws::Kind,
    training::{SPECIAL, WHEEL_SIZE, Wheel, ammo_order},
    weapons::{Arsenal, Gadget, Gun, Slot},
};
use std::f32::consts::{PI, TAU};
use winit::keyboard::KeyCode::*;

pub type Rect = [f32; 4];
pub const AREA: Rect = [307., 151., 477., 459.];
pub const WHEEL_CENTER: Vec2 = vec2(544., 363.);
pub const WHEEL_RADIUS: f32 = 156.;
pub const REMOVE: Rect = [983., 315., 120., 40.];
pub const USE: Rect = [810., 506., 294., 46.];
pub const EDIT: Rect = [461., 593., 170., 37.];
pub const EARLIER: Rect = [422., 558., 106., 43.];
pub const LATER: Rect = [560., 558., 106., 43.];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kit {
    pub guns: Vec<Gun>,
    pub ammo: Vec<Kind>,
    pub gadget: Option<Gadget>,
}

impl Default for Kit {
    fn default() -> Self {
        Self {
            guns: Vec::new(),
            ammo: vec![Kind::Snow],
            gadget: None,
        }
    }
}

impl Kit {
    pub fn new(weapons: &[Gun], ammo: &[Kind], gadget: Option<Gadget>) -> Self {
        let arsenal = Arsenal::from_guns(weapons.iter().copied());
        Self {
            guns: arsenal.equipped().collect(),
            ammo: ammo_order(ammo),
            gadget,
        }
    }

    pub fn gun(&self, slot: Slot) -> Option<Gun> {
        self.guns.iter().copied().find(|gun| gun.slot() == slot)
    }

    fn set_gun(&mut self, slot: Slot, value: Option<Gun>) {
        self.guns.retain(|gun| gun.slot() != slot);
        self.guns.extend(value);
        self.guns.sort_by_key(|gun| gun.slot() as u8);
    }

    pub fn can_toggle(&self, kind: Kind) -> bool {
        SPECIAL.contains(&kind) && (self.ammo.len() < WHEEL_SIZE || self.ammo.contains(&kind))
    }

    fn toggle(&mut self, kind: Kind) {
        if !self.can_toggle(kind) {
            return;
        }
        if self.ammo.contains(&kind) {
            self.ammo.retain(|&k| k != kind);
        } else {
            self.ammo.push(kind);
        }
    }

    pub fn can_move(&self, kind: Kind) -> bool {
        kind != Kind::Snow && self.ammo.len() > 2 && self.ammo.contains(&kind)
    }

    fn move_ammo(&mut self, kind: Kind, step: i32) {
        if !self.can_move(kind) {
            return;
        }
        // The infinite white snowball always occupies the first sector.
        let specials = &mut self.ammo[1..];
        if let Some(i) = specials.iter().position(|&k| k == kind) {
            let other = (i as i32 + step).rem_euclid(specials.len() as i32);
            specials.swap(i, other as usize);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Panel {
    Loadout(Slot),
    Weapons,
    Gadgets,
    Snow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Back,
    Settings,
    Equipment,
    Slots,
    Weapons,
    Gadgets,
    Snow,
    Slot(Slot),
    Remove,
    Pick(Gun),
    PickGadget(Gadget),
    Gun(Gun),
    Gadget(Gadget),
    UseGun,
    UseGadget,
    Kind(Kind),
    Sector(Kind),
    UseSnow,
    Edit,
    Earlier,
    Later,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    Gun(Gun),
    Gadget(Gadget),
    Orb(Kind),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preview {
    pub model: Model,
    pub angle: Vec2,
}

pub fn slot_center(slot: Slot) -> f32 {
    146. + (slot as u8 - 1) as f32 * 215.
}

pub fn card(i: usize) -> Rect {
    [
        42. + 358. * (i % 3) as f32,
        375. + 127. * (i / 3) as f32,
        347.,
        116.,
    ]
}

pub fn row(i: usize, snow: bool) -> Rect {
    let h = if snow { 47. } else { 52. };
    [26., 154. + h * i as f32, 274., h]
}

pub fn bullets() -> impl Iterator<Item = Kind> {
    std::iter::once(Kind::Snow).chain(SPECIAL)
}

pub fn sector(i: usize, n: usize) -> Vec2 {
    WHEEL_CENTER + Vec2::from_angle(Wheel::angle(i, n)) * WHEEL_RADIUS * 0.735
}

pub struct Equipment {
    pub panel: Panel,
    pub gun: Gun,
    pub gadget: Gadget,
    pub kind: Kind,
    pub dragging: bool,
    selected_slot: Slot,
    angle: Vec2,
    index: usize,
}

impl Default for Equipment {
    fn default() -> Self {
        Self {
            panel: Panel::Loadout(Slot::Primary),
            gun: Gun::Frost,
            gadget: Gadget::Rocket,
            kind: Kind::Ice,
            dragging: false,
            selected_slot: Slot::Primary,
            angle: Vec2::ZERO,
            index: 0,
        }
    }
}

impl Equipment {
    pub fn preview(&self) -> Option<Preview> {
        let model = match self.panel {
            Panel::Loadout(_) => return None,
            Panel::Weapons => Model::Gun(self.gun),
            Panel::Gadgets => Model::Gadget(self.gadget),
            Panel::Snow => Model::Orb(self.kind),
        };
        Some(Preview {
            model,
            angle: self.angle,
        })
    }

    fn buttons(&self, kit: &Kit) -> Vec<(Choice, Rect)> {
        let mut result = Vec::with_capacity(24);
        match self.panel {
            Panel::Loadout(Slot::Hands) | Panel::Snow => {
                let editing = self.panel == Panel::Loadout(Slot::Hands);
                if editing {
                    for (i, &kind) in kit.ammo.iter().enumerate() {
                        let p = sector(i, kit.ammo.len());
                        result.push((Choice::Sector(kind), [p.x - 22., p.y - 22., 44., 44.]));
                    }
                    if kit.can_move(self.kind) {
                        result.extend([(Choice::Earlier, EARLIER), (Choice::Later, LATER)]);
                    }
                }
                for (i, kind) in bullets().enumerate() {
                    result.push((Choice::Kind(kind), row(i, true)));
                }
                if kit.can_toggle(self.kind) {
                    result.push((Choice::UseSnow, USE));
                }
                if !editing && self.kind != Kind::Snow {
                    result.push((
                        Choice::Edit,
                        if kit.can_toggle(self.kind) { EDIT } else { USE },
                    ));
                }
            }
            Panel::Loadout(selected) => {
                for slot in Slot::ORDER {
                    result.push((
                        Choice::Slot(slot),
                        [slot_center(slot) - 106., 145., 212., 152.],
                    ));
                }
                if kit.gun(selected).is_some() || (selected == Slot::Gadget && kit.gadget.is_some())
                {
                    result.push((Choice::Remove, REMOVE));
                }
                if selected == Slot::Gadget {
                    for (i, gadget) in Gadget::ALL.into_iter().enumerate() {
                        result.push((Choice::PickGadget(gadget), card(i)));
                    }
                }
                for (i, gun) in Gun::ALL
                    .into_iter()
                    .filter(|g| g.slot() == selected)
                    .enumerate()
                {
                    result.push((Choice::Pick(gun), card(i)));
                }
            }
            Panel::Weapons => {
                for (i, gun) in Gun::ALL.into_iter().enumerate() {
                    result.push((Choice::Gun(gun), row(i, false)));
                }
                result.push((Choice::UseGun, USE));
            }
            Panel::Gadgets => {
                for (i, gadget) in Gadget::ALL.into_iter().enumerate() {
                    result.push((Choice::Gadget(gadget), row(i, false)));
                }
                result.push((Choice::UseGadget, USE));
            }
        }
        result.extend([
            (Choice::Back, [185., 0., 119., 76.]),
            (Choice::Equipment, [304., 0., 166., 76.]),
            (Choice::Slots, [29., 85., 145., 45.]),
            (Choice::Weapons, [180., 85., 145., 45.]),
            (Choice::Gadgets, [331., 85., 145., 45.]),
            (Choice::Snow, [482., 85., 145., 45.]),
            (Choice::Settings, [1062., 11., 69., 55.]),
        ]);
        result
    }

    pub fn focused(&self, kit: &Kit) -> Choice {
        let buttons = self.buttons(kit);
        buttons[self.index.min(buttons.len() - 1)].0
    }

    pub fn hover(&mut self, kit: &Kit, cursor: Vec2, delta: Vec2) {
        if self.dragging {
            self.angle.x = (self.angle.x + delta.x * 0.012 + PI).rem_euclid(TAU) - PI;
            self.angle.y = (self.angle.y + delta.y * 0.012).clamp(-1.48, 1.48);
        } else if let Some(i) = self
            .buttons(kit)
            .iter()
            .position(|&(_, r)| contains(r, cursor))
        {
            self.index = i;
        }
    }

    pub fn input(&mut self, kit: &Kit, key: Button, cursor: Vec2) -> Option<Choice> {
        let buttons = self.buttons(kit);
        let n = buttons.len();
        self.index = self.index.min(n - 1);
        match key {
            Button::LeftMouse => {
                // The wheel editor button overlaps the bottom of the model viewport.
                if let Some(i) = buttons.iter().position(|&(_, r)| contains(r, cursor)) {
                    self.index = i;
                    Some(buttons[i].0)
                } else {
                    self.dragging = self.preview().is_some() && contains(AREA, cursor);
                    None
                }
            }
            Button::Key(ArrowUp | ArrowDown) => {
                let delta = if key == Button::Key(ArrowDown) {
                    1
                } else {
                    n - 1
                };
                self.index = (self.index + delta) % n;
                None
            }
            Button::Key(Enter | NumpadEnter) => Some(buttons[self.index].0),
            _ => None,
        }
    }

    pub fn choose(&mut self, kit: &mut Kit, choice: Choice) {
        let old = self.panel;
        let model = self.preview();
        match choice {
            Choice::Back | Choice::Settings => return,
            Choice::Equipment | Choice::Slots => {
                if self.selected_slot == Slot::Hands {
                    self.selected_slot = Slot::Primary;
                }
                self.panel = Panel::Loadout(self.selected_slot);
            }
            Choice::Weapons => self.panel = Panel::Weapons,
            Choice::Gadgets => {
                self.panel = Panel::Gadgets;
                if let Some(gadget) = kit.gadget {
                    self.gadget = gadget;
                }
            }
            Choice::Snow => self.panel = Panel::Snow,
            Choice::Slot(slot) => self.panel = Panel::Loadout(slot),
            Choice::Pick(gun) => kit.set_gun(gun.slot(), Some(gun)),
            Choice::PickGadget(gadget) => {
                self.gadget = gadget;
                kit.gadget = Some(gadget);
            }
            Choice::Remove => {
                if self.panel == Panel::Loadout(Slot::Gadget) {
                    kit.gadget = None;
                } else if let Panel::Loadout(slot) = self.panel {
                    kit.set_gun(slot, None);
                }
            }
            Choice::Gun(gun) => self.gun = gun,
            Choice::Gadget(gadget) => self.gadget = gadget,
            Choice::UseGadget => {
                kit.gadget = (kit.gadget != Some(self.gadget)).then_some(self.gadget)
            }
            Choice::UseGun => {
                let equipped = kit.gun(self.gun.slot()) == Some(self.gun);
                kit.set_gun(self.gun.slot(), (!equipped).then_some(self.gun));
            }
            Choice::Sector(kind) | Choice::Kind(kind) => self.kind = kind,
            Choice::UseSnow => kit.toggle(self.kind),
            Choice::Edit => self.panel = Panel::Loadout(Slot::Hands),
            Choice::Earlier => kit.move_ammo(self.kind, -1),
            Choice::Later => kit.move_ammo(self.kind, 1),
        }
        if let Panel::Loadout(slot) = self.panel {
            self.selected_slot = slot;
        }
        if self.panel != old {
            self.index = 0;
        } else {
            // Equipping and removing items changes the number of buttons above
            // the selected row. Keep Enter on the same action while it exists.
            self.index = self
                .buttons(kit)
                .iter()
                .position(|&(c, _)| c == choice)
                .unwrap_or(0);
        }
        if self.preview() != model {
            self.dragging = false;
            self.angle = vec2(
                match self.panel {
                    Panel::Snow => 0.46,
                    Panel::Gadgets if self.gadget == Gadget::Fort => 0.8,
                    _ => -2.04,
                },
                -0.105,
            );
        }
    }
}
