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
    Drills,
    Fins,
    Trauma,
    Rescue,
    Triage,
    Adrenal,
    Regen,
    Loader,
    Bore,
    Weave,
    Barbs,
    Gel,
    Siphon,
    Decoy,
    Cells,
    Refine,
    Scrub,
    Drones,
    Baffle,
    Array,
    Jammer,
}
use Project::*;
pub const PROJECTS: [Project; 7] = [Siren, Fin, Husk, Warden, Reaver, Rifle, Lance];
pub const TABS: [&str; 4] = ["XENOLOGY", "DIVERS", "ARSENAL", "SYSTEMS"];
pub const TREES: [[Project; 7]; 4] = [
    PROJECTS,
    [Drills, Fins, Trauma, Rescue, Triage, Adrenal, Regen],
    [Loader, Bore, Weave, Barbs, Gel, Siphon, Decoy],
    [Cells, Refine, Scrub, Drones, Baffle, Array, Jammer],
];
pub const SAMPLES: u32 = (1 << 7) - 1;
impl Project {
    pub fn tree(self) -> usize {
        self as usize / 7
    }
    pub fn slot(self) -> usize {
        self as usize % 7
    }
    pub fn sample(self) -> Option<Project> {
        match self {
            Adrenal => Some(Fin),
            Regen => Some(Husk),
            Siphon => Some(Rifle),
            Decoy => Some(Lance),
            Array => Some(Siren),
            Jammer => Some(Warden),
            p if p.tree() == 0 => Some(p),
            _ => None,
        }
    }

    pub fn parent(self) -> Option<Project> {
        let parent = [None, Some(0), Some(0), Some(1), Some(2), Some(3), Some(4)][self.slot()]?;
        Some(TREES[self.tree()][parent])
    }
    pub fn info(self) -> (&'static str, &'static str) {
        match self {
            Drills => ("DIVE DRILLS", "GAIN 1 AP EACH TURN"),
            Fins => ("KICK TRAINING", "START WITH 2 EXTRA AP"),
            Trauma => ("TRAUMA CARE", "GAIN 1 MAX HP PER DIVER"),
            Rescue => ("RESCUE DRILLS", "GAIN 3 AP ON POD RESCUE"),
            Triage => ("FIELD TRIAGE", "RESCUE HEALS TEAM BY 1 HP"),
            Adrenal => ("ADRENAL SURGE", "WOUNDED DIVERS GAIN 2 AP PER TURN"),
            Regen => ("TISSUE REPAIR", "HEAL 1 HP EACH TURN"),
            Loader => ("FAST LOADER", "FIRST SHOT PER DIVER COSTS 1 LESS AP"),
            Bore => ("HOLLOW POINT", "DEAL 1 MORE DAMAGE TO HUSKS"),
            Weave => ("ARC WEAVE", "WARDENS DEAL 1 LESS DAMAGE"),
            Barbs => ("BARBED SHAFT", "DEAL 1 MORE DAMAGE TO SIRENS"),
            Gel => ("IMPACT GEL", "KNIFEFINS DEAL 1 LESS DAMAGE"),
            Siphon => ("COIL RECOVERY", "KILLS RESTORE 2 AP"),
            Decoy => ("DECOY BUOYS", "COUNTERS DEAL 1 LESS DAMAGE"),
            Cells => ("FUEL CELLS", "GAIN 1 BASE POWER"),
            Refine => ("ORE REFINING", "GAIN 10 MORE ALLOY PER WIN"),
            Scrub => ("CO2 SCRUBBER", "GAIN ONE TURN OF AIR"),
            Drones => ("SALVAGE DRONES", "SALVAGE BAY YIELDS 15 MORE ALLOY"),
            Baffle => ("BUBBLE TRAP", "SWIMMERS MOVE 25 PCT LESS"),
            Array => ("PASSIVE SONAR", "FIND FINAL SITE WITHOUT SONAR BAY"),
            Jammer => ("PULSE JAMMER", "ENEMY GUN RANGE REDUCED BY 2 M"),
            Siren => ("SIREN GILLS", "FILTERS EXTEND AIR BY ONE TURN"),
            Fin => ("KNIFEFIN SENSES", "REDUCE AMBUSH RADIUS TO 2 M"),
            Husk => ("HUSK PLATES", "TAKE 1 LESS DAMAGE FROM HUSKS"),
            Warden => ("WARDEN TENDONS", "GAIN 2 AP PER DIVER EACH TURN"),
            Reaver => ("REAVER CARAPACE", "COVER BLOCKS 1 MORE DAMAGE"),
            Rifle => ("ARC RIFLE", "DEAL 1 EXTRA HIT TO FULL HP TARGETS"),
            Lance => ("VOID LANCE", "SHOTS COST 1 LESS AP"),
        }
    }
    pub fn bit(self) -> u32 {
        1 << self as u8
    }
    pub fn price(self) -> u32 {
        if self.tree() != 0 {
            return [1, 2, 2, 3, 3, 4, 4][self.slot()];
        }
        if matches!(self, Rifle | Lance) {
            25
        } else {
            15
        }
    }
}
pub fn recover(group: &[Alien]) -> u32 {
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
