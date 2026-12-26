// A cleared site guarantees every attacker and its equipment were recovered.
use crate::hostile::{Alien, Species};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Project {
    Siren,
    Fin,
    Husk,
    Warden,
    Reaver,
    Rifle,
    Lance,
}
use Project::*;
pub const PROJECTS: [Project; 7] = [Siren, Fin, Husk, Warden, Reaver, Rifle, Lance];
impl Project {
    pub fn parent(self) -> Option<Project> {
        match self {
            Siren => None,
            Fin | Husk => Some(Siren),
            Warden => Some(Fin),
            Reaver => Some(Husk),
            Rifle => Some(Warden),
            Lance => Some(Reaver),
        }
    }
    pub fn info(self) -> (&'static str, &'static str) {
        match self {
            Siren => ("SIREN GILLS", "FILTERS EXTEND AIR BY ONE TURN"),
            Fin => ("KNIFEFIN SENSES", "REDUCE AMBUSH RADIUS TO 2 M"),
            Husk => ("HUSK PLATES", "TAKE 1 LESS DAMAGE FROM HUSKS"),
            Warden => ("WARDEN TENDONS", "GAIN 2 AP PER DIVER EACH TURN"),
            Reaver => ("REAVER CARAPACE", "COVER BLOCKS 1 MORE DAMAGE"),
            Rifle => ("ARC RIFLE", "DEAL 1 EXTRA HIT TO FULL HP TARGETS"),
            Lance => ("VOID LANCE", "SHOTS COST 1 LESS AP"),
        }
    }
    pub fn bit(self) -> u8 {
        1 << self as u8
    }
    pub fn price(self) -> u32 {
        if matches!(self, Rifle | Lance) {
            25
        } else {
            15
        }
    }
}
pub fn recover(group: &[Alien]) -> u8 {
    group.iter().fold(0, |bits, a| {
        bits | match a.kind {
            Species::Siren => Siren.bit(),
            Species::Knifefin => Fin.bit(),
            Species::Husk => Husk.bit(),
            Species::Warden => Warden.bit() | Rifle.bit(),
            Species::Reaver => Reaver.bit() | Lance.bit(),
        }
    })
}
