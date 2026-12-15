//! Commands, messages, events, world loop, paths, saves, scores and startup.
//!
//! T1.20's generated children are `input`, `world`, `message`, `paths`,
//! `buildid`, `cmd`, `save`, `score` and `wiz`; M2's event bus additionally
//! needs `event`. #150 covers the missing root/leaf ownership wiring so every
//! declared module has exactly one lawful writer. No declarations precede files.
