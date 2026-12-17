//! The steeds: the Glutross every hero earns, and the beasts the coachmen's stables sell for gold. Each has its own
//! shape and colours, its own pace, and its own time to come when called.

use super::{CharModel, School};
use crate::save::Character;

/// One gold, in copper.
const G: u64 = 10_000;

pub struct MountDef {
    /// how it is kept in a save ("" is the Glutross, from before there were others)
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub model: CharModel,
    /// its size under the rider (its model is drawn at this)
    pub scale: f32,
    /// the saddle's seat on its model (the model's own units): how high its back is, how far forward
    pub seat: Vec3,
    /// how much faster than on foot
    pub speed: f32,
    /// seconds to call it
    pub call: f32,
    /// copper (0: not for sale: a quest's reward)
    pub price: u64,
    /// the level a rider needs for it
    pub level: u32,
    /// laid over its own colours
    pub tint: Option<[f32; 3]>,
    /// a glow of its own (linear)
    pub glow: Option<[f32; 3]>,
    /// a painted skin (see `crate::paint::SkinOf`): 0 its own
    pub skin: u8,
    /// what it comes out of when called
    pub school: School,
    /// the pace at which its run is played as it was made
    pub stride: f32,
}

use bevy::math::Vec3;

pub const MOUNTS: &[MountDef] = &[
    MountDef {
        id: "", name: "Glutross", desc: "Das Ross aus der Glut, das Kutscherin Mira Euch anvertraut hat. Treu und ausdauernd.",
        model: CharModel::Horse, scale: 1.15, seat: Vec3::new(0.0, 1.36, -0.02), speed: 1.75, call: 1.2, price: 0, level: 10,
        tint: None, glow: None, skin: 0, school: School::Fire, stride: 11.0,
    },
    MountDef {
        id: "wollbock", name: "Wollbock", desc: "Ein Bergwidder aus den Reifhöhen: stur, trittsicher und flinker, als er aussieht.",
        model: CharModel::Sheep, scale: 1.7, seat: Vec3::new(0.0, 0.8, -0.02), speed: 1.8, call: 1.0, price: 4 * G, level: 10,
        tint: None, glow: None, skin: 0, school: School::Nature, stride: 9.0,
    },
    MountDef {
        id: "dornkeiler", name: "Dornkeiler", desc: "Ein gezähmter Keiler aus dem Dornwald. Wer ihm im Weg steht, hat es eilig.",
        model: CharModel::Boar, scale: 1.3, seat: Vec3::new(0.0, 1.02, -0.05), speed: 1.85, call: 1.2, price: 9 * G, level: 14,
        tint: None, glow: None, skin: 0, school: School::Nature, stride: 10.0,
    },
    MountDef {
        id: "bernsteinbaer", name: "Bernsteinbär", desc: "Ein Bär der Steppe mit honigfarbenem Fell. Gemächlich im Schritt, gewaltig im Lauf.",
        model: CharModel::Bear, scale: 1.3, seat: Vec3::new(0.0, 1.16, 0.0), speed: 1.9, call: 1.5, price: 18 * G, level: 18,
        tint: Some([0.86, 0.6, 0.26]), glow: None, skin: 0, school: School::Nature, stride: 10.0,
    },
    MountDef {
        id: "reifwolf", name: "Reifwolf", desc: "Ein Schattenwolf des Nordens, eisgrau wie Raureif auf Schiefer. Kommt beinahe, bevor Ihr ruft.",
        model: CharModel::Wolf, scale: 1.75, seat: Vec3::new(0.0, 0.78, -0.04), speed: 2.0, call: 0.7, price: 30 * G, level: 22,
        tint: Some([0.5, 0.57, 0.64]), glow: None, skin: 0, school: School::Frost, stride: 11.0,
    },
    MountDef {
        id: "smaragdlaeufer", name: "Smaragdläufer", desc: "Eine Laufechse aus der Smaragdwildnis. Zwei Beine, kein Erbarmen mit der Strecke.",
        model: CharModel::Raptor, scale: 2.0, seat: Vec3::new(0.0, 0.7, -0.08), speed: 2.1, call: 1.0, price: 50 * G, level: 26,
        tint: Some([0.3, 0.78, 0.5]), glow: None, skin: 0, school: School::Nature, stride: 12.0,
    },
    MountDef {
        id: "nachtweberin", name: "Nachtweberin", desc: "Eine Riesenspinne aus dem Nebelmoor, an Zügel gewöhnt. Acht Beine tragen weit.",
        model: CharModel::Spider, scale: 8.5, seat: Vec3::new(0.0, 0.1, -0.01), speed: 2.15, call: 1.2, price: 75 * G, level: 30,
        tint: Some([0.5, 0.36, 0.78]), glow: None, skin: 0, school: School::Shadow, stride: 12.0,
    },
    MountDef {
        id: "aschenmaehre", name: "Aschenmähre", desc: "Ein Ross aus schwarzem Fels, in dessen Adern die Glut pocht. Es läuft, wie Feuer läuft.",
        model: CharModel::Horse, scale: 1.2, seat: Vec3::new(0.0, 1.36, -0.02), speed: 2.25, call: 1.2, price: 120 * G, level: 34,
        tint: None, glow: None, skin: 1, school: School::Fire, stride: 12.0,
    },
    MountDef {
        id: "glutdrache", name: "Jungdrache", desc: "Ein Drache aus Glutschwinges Brut, noch zu jung zum Fliegen und schon schneller als alles, was läuft.",
        model: CharModel::Dragon, scale: 0.95, seat: Vec3::new(0.0, 1.3, 0.1), speed: 2.4, call: 1.8, price: 250 * G, level: 40,
        tint: Some([0.62, 0.2, 0.14]), glow: None, skin: 0, school: School::Fire, stride: 13.0,
    },
];

pub fn def(id: &str) -> &'static MountDef {
    MOUNTS.iter().find(|m| m.id == id).unwrap_or(&MOUNTS[0])
}

/// The steed a hero rides now.
pub fn active(c: &Character) -> &'static MountDef {
    def(&c.mount)
}

/// Whether the hero has this steed in their stable.
pub fn owns(c: &Character, m: &MountDef) -> bool {
    c.has_mount && (m.price == 0 || c.mounts.iter().any(|o| o == m.id))
}

/// How many steeds stand in the hero's stable.
pub fn count(c: &Character) -> usize {
    MOUNTS.iter().filter(|m| owns(c, m)).count()
}

/// "+75 %": how much faster than on foot.
pub fn pace(m: &MountDef) -> String {
    format!("+{:.0} % Tempo", (m.speed - 1.0) * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_is_sound() {
        // (the dearer, the faster; ids are one of a kind; each model has clips to walk and run)
        let mut last = (0u64, 0.0f32);
        for (i, m) in MOUNTS.iter().enumerate() {
            assert!(MOUNTS.iter().filter(|o| o.id == m.id).count() == 1, "{}", m.name);
            assert!(m.model.is_creature(), "{}", m.name);
            assert!(m.speed >= last.1 && m.price >= last.0, "{}", m.name);
            assert!(i == 0 || m.price >= 3 * G, "{}: too cheap", m.name);
            last = (m.price, m.speed);
        }
        assert_eq!(def("no such steed").name, "Glutross");
    }

    #[test]
    fn owning() {
        let mut c = Character::default();
        assert_eq!(count(&c), 0);
        c.has_mount = true;
        assert_eq!(count(&c), 1);
        c.mounts.push("reifwolf".into());
        c.mount = "reifwolf".into();
        assert_eq!(count(&c), 2);
        assert_eq!(active(&c).name, "Reifwolf");
    }
}
