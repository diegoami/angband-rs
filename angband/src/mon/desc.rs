#![allow(dead_code, unused_variables)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::doc_lazy_continuation
)]

// BEGIN GENERATED SIGNATURE STUBS

/// Perform simple English pluralization on a monster name.
/// Port of `src/mon-desc.c:plural_aux:27-36`.
pub fn plural_aux(name: &mut [u8], max: usize) {
    todo!()
}
/// Helper function for display monlist.  Prints the number of creatures,
/// followed by either a singular or plural version of the race name as
/// appropriate.
/// Port of `src/mon-desc.c:get_mon_name:44-64`.
pub fn get_mon_name(
    buf: &mut [u8],
    buflen: usize,
    race: Option<&crate::mon::types::MonsterRace>,
    num: i32,
) {
    todo!()
}
/// Builds a string describing a monster in some way.
///
/// We can correctly describe monsters based on their visibility.
/// We can force all monsters to be treated as visible or invisible.
/// We can build nominatives, objectives, possessives, or reflexives.
/// We can selectively pronominalize hidden, visible, or all monsters.
/// We can use definite or indefinite descriptions for hidden monsters.
/// We can use definite or indefinite descriptions for visible monsters.
///
/// Pronominalization involves the gender whenever possible and allowed,
/// so that by cleverly requesting pronominalization / visibility, you
/// can get messages like "You hit someone.  She screams in agony!".
///
/// Reflexives are acquired by requesting Objective plus Possessive.
///
/// Note that "offscreen" monsters will get a special "(offscreen)"
/// notation in their name if they are visible but offscreen.  This
/// may look silly with possessives, as in "the rat's (offscreen)".
/// Perhaps the "offscreen" descriptor should be abbreviated.
///
/// Mode Flags:
/// 0x01 --> Objective (or Reflexive)
/// 0x02 --> Possessive (or Reflexive)
/// 0x04 --> Use indefinites for hidden monsters ("something")
/// 0x08 --> Use indefinites for visible monsters ("a kobold")
/// 0x10 --> Pronominalize hidden monsters
/// 0x20 --> Pronominalize visible monsters
/// 0x40 --> Assume the monster is hidden
/// 0x80 --> Assume the monster is visible
/// 0x100 --> Capitalise monster name
/// 0x200 --> Add a comma if the name includes an unterminated phrase,
/// "Wormtongue, Agent of Saruman" is an example
///
/// Useful Modes:
/// 0x00 --> Full nominative name ("the kobold") or "it"
/// 0x04 --> Full nominative name ("the kobold") or "something"
/// 0x80 --> Banishment resistance name ("the kobold")
/// 0x88 --> Killing name ("a kobold")
/// 0x22 --> Possessive, genderized if visable ("his") or "its"
/// 0x23 --> Reflexive, genderized if visable ("himself") or "itself"
///
/// `races` is the catalogue indexed by monster race ID. `in_panel` says
/// whether the caller's current panel contains the monster's grid.
/// Port of `src/mon-desc.c:monster_desc:108-244`.
pub fn monster_desc(
    races: &[crate::mon::types::MonsterRace],
    in_panel: bool,
    desc: &mut [u8],
    max: usize,
    mon: Option<&crate::mon::types::Monster>,
    mode: i32,
) {
    todo!()
}
// END GENERATED SIGNATURE STUBS
