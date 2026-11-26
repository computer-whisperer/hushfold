//! The achievements, by the API names they are to have in Steamworks, and whether a
//! game has earned each. Earned is read from the game as it stands, as its
//! celebrations are, so a save played before Steam, or while Steam was away, unlocks
//! what it earned the next time it is played with it (`steam.rs` asks every few
//! seconds). The names are ours to choose; they are registered in Steamworks, each
//! with the display name and description given beside it here, once the app exists.

use crate::game::{Game, UPGRADES, Upg};
use crate::library::{Finish, Layout};

/// What earns an achievement.
#[derive(Clone, Copy, Debug)]
pub enum Goal {
    /// A book home, in either library.
    FirstBook,
    /// Every volume of a series home.
    FirstSeries,
    /// Every book of a category home.
    FirstCategory,
    /// The Hall's East Wing unveiled.
    EastWing,
    /// Every book in the Hall home.
    Hall,
    /// Every book of a Great Library room home: the room by its department's name.
    Room(&'static str),
    /// Every room of a Great Library storey in order (0: the ground floor).
    Storey(usize),
    /// Every book in the Great Library home.
    Great,
    /// A familiar learned, in either library.
    FirstFamiliar,
    /// Deeper Arms learned to its last level.
    Arms,
    /// Every skill a library offers learned to its last level.
    Grimoire,
}

/// API name (display name: description).
pub const ACHIEVEMENTS: [(&str, Goal); 24] = [
    // Back Where It Belongs: shelve your first book.
    ("FIRST_BOOK", Goal::FirstBook),
    // A Complete Set: shelve every volume of a series.
    ("FIRST_SERIES", Goal::FirstSeries),
    // A Lantern Lit: shelve every book of a category.
    ("FIRST_CATEGORY", Goal::FirstCategory),
    // The Veil Lifts: open the Hall's East Wing.
    ("HALL_EAST_WING", Goal::EastWing),
    // The Hall Restored: shelve every book in the Hall.
    ("HALL_DONE", Goal::Hall),
    // <Room> in Order: shelve every book in the Great Library's <room>.
    ("GREAT_OBSERVATORY", Goal::Room("Observatory")),
    ("GREAT_ALCHEMICAL_WING", Goal::Room("Alchemical Wing")),
    ("GREAT_HERBARIUM", Goal::Room("Herbarium")),
    ("GREAT_BESTIARY", Goal::Room("Bestiary")),
    ("GREAT_MAP_ROOM", Goal::Room("Map Room")),
    ("GREAT_CHRONICLE_HALL", Goal::Room("Chronicle Hall")),
    ("GREAT_VERSE_GALLERY", Goal::Room("Verse Gallery")),
    ("GREAT_ARCANUM", Goal::Room("Arcanum")),
    ("GREAT_CLOCKWORKS", Goal::Room("Clockworks")),
    ("GREAT_MUSIC_ROOM", Goal::Room("Music Room")),
    ("GREAT_WEATHERHOUSE", Goal::Room("Weatherhouse")),
    ("GREAT_HEARTH_LIBRARY", Goal::Room("Hearth Library")),
    // The Ground Floor / The First Floor / The Top Floor: every room on it in order.
    ("GREAT_GROUND_FLOOR", Goal::Storey(0)),
    ("GREAT_FIRST_FLOOR", Goal::Storey(1)),
    ("GREAT_TOP_FLOOR", Goal::Storey(2)),
    // The Great Library Restored: shelve every book in the Great Library.
    ("GREAT_DONE", Goal::Great),
    // Paper Wings: learn your first familiar.
    ("FIRST_FAMILIAR", Goal::FirstFamiliar),
    // Deeper Still: learn Deeper Arms to its last level.
    ("ARMS_MAXED", Goal::Arms),
    // The Whole Grimoire: learn every skill a library offers to its last level.
    ("EVERY_SKILL", Goal::Grimoire),
];

impl Goal {
    pub fn earned(self, g: &Game) -> bool {
        let done = |f| g.finished_since(f).is_some();
        let dept = |name: &str| (g.lib.catalog.departments.iter()).position(|d| d.name == name);
        let (hall, great) = (g.layout == Layout::Hall, g.layout == Layout::Great);
        match self {
            Goal::FirstBook => g.total_shelved() > 0,
            Goal::FirstSeries => (g.series_shelved.iter().zip(&g.lib.series)).any(|(&n, s)| n == s.volumes),
            Goal::FirstCategory => (0..g.lib.catalog.categories.len()).any(|c| done(Finish::Category(c))),
            Goal::EastWing => hall && dept("East Wing").is_some_and(|d| g.dept_open(d)),
            Goal::Hall => hall && done(Finish::Library),
            Goal::Room(name) => great && dept(name).is_some_and(|d| done(Finish::Room(d))),
            Goal::Storey(l) => great && done(Finish::Storey(l)),
            Goal::Great => great && done(Finish::Library),
            Goal::FirstFamiliar => g.learned(Upg::Shelver) + g.learned(Upg::Courier) > 0,
            // A library that doesn't offer it has no last level to reach.
            Goal::Arms => g.learned(Upg::Arms) > 0 && g.next_cost(Upg::Arms).is_none(),
            Goal::Grimoire => UPGRADES.iter().all(|&u| g.next_cost(u).is_none()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::Audio;
    use crate::game::Cheat;

    fn earned(g: &Game) -> Vec<&'static str> {
        (ACHIEVEMENTS.iter())
            .filter(|(_, goal)| goal.earned(g))
            .map(|&(name, _)| name)
            .collect()
    }

    #[test]
    fn names_are_unique_and_rooms_and_storeys_exist() {
        let mut names: Vec<_> = ACHIEVEMENTS.iter().map(|(n, _)| n).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), ACHIEVEMENTS.len());
        let g = Game::new(Layout::Great);
        let rooms: Vec<_> = (ACHIEVEMENTS.iter())
            .filter_map(|(_, goal)| if let Goal::Room(r) = goal { Some(*r) } else { None })
            .collect();
        let depts: Vec<_> = g.lib.catalog.departments.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(rooms.len(), depts.len(), "a room's achievement for every department");
        assert!(rooms.iter().all(|r| depts.contains(r)), "{rooms:?} vs {depts:?}");
        let storeys = g.lib.rooms.iter().map(|r| r.level).max().unwrap() + 1;
        for (name, goal) in ACHIEVEMENTS {
            if let Goal::Storey(l) = goal {
                assert!(l < storeys, "{name}: storey {l} of {storeys}");
            }
        }
    }

    #[test]
    fn the_hall_earns_its_own() {
        let mut audio = Audio::silent();
        let mut g = Game::new(Layout::Hall);
        assert!(earned(&g).is_empty(), "a fresh Hall: {:?}", earned(&g));
        g.cheat(Cheat::Finish(Finish::Library), &mut audio);
        assert_eq!(
            earned(&g),
            [
                "FIRST_BOOK",
                "FIRST_SERIES",
                "FIRST_CATEGORY",
                "HALL_EAST_WING",
                "HALL_DONE"
            ]
        );
        g.cheat(Cheat::AllSkills, &mut audio);
        assert!(
            ["FIRST_FAMILIAR", "ARMS_MAXED", "EVERY_SKILL"]
                .iter()
                .all(|n| earned(&g).contains(n))
        );
    }

    #[test]
    fn a_great_room_earns_its_own_and_no_other() {
        let mut audio = Audio::silent();
        let mut g = Game::new(Layout::Great);
        assert!(earned(&g).is_empty(), "a fresh Great Library: {:?}", earned(&g));
        let d = (g.lib.catalog.departments.iter())
            .position(|d| d.name == "Observatory")
            .unwrap();
        g.cheat(Cheat::Finish(Finish::Room(d)), &mut audio);
        assert_eq!(
            earned(&g),
            ["FIRST_BOOK", "FIRST_SERIES", "FIRST_CATEGORY", "GREAT_OBSERVATORY"]
        );
        g.cheat(Cheat::Finish(Finish::Library), &mut audio);
        let all = earned(&g);
        assert!(all.iter().all(|n| !n.starts_with("HALL")), "{all:?}");
        assert!(
            (ACHIEVEMENTS.iter())
                .all(|(n, goal)| all.contains(n) || !matches!(goal, Goal::Room(_) | Goal::Storey(_) | Goal::Great))
        );
    }
}
