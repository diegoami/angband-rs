use std::collections::BTreeSet;
use std::path::Path;
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

const C_MANIFEST: &str =
    include_str!("../../../parity/tests/fixtures/extended-monster-spoiler.tsv");

fn spoil(gamedata: &Path, user: &Path, filename: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_angband-headless"))
        .arg("spoil-monsters")
        .arg(gamedata)
        .arg(user)
        .arg(filename)
        .output()
        .expect("run the ordinary headless spoiler command")
}

#[test]
fn the_ordinary_extended_spoiler_matches_the_committed_c_manifest() {
    let user = std::env::temp_dir().join(format!(
        "angband-extended-monster-spoiler-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
    ));
    std::fs::create_dir(&user).unwrap();
    let gamedata = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/angband/lib/gamedata");
    let output = spoil(&gamedata, &user, "monsters.txt");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let actual = std::fs::read(user.join("monsters.txt")).unwrap();
    let text = std::str::from_utf8(&actual).expect("a UTF-8 extended monster spoiler");
    assert!(text.starts_with("Monster Spoilers for "));
    assert!(text.ends_with('\n'));
    let mut offset = 0;
    let mut previous = 0;
    let mut headers = Vec::new();
    for line in text.split_inclusive('\n') {
        if let Some(fields) = line.strip_prefix("=== Num:") {
            let (race, _) = fields.split_once("  Lev:").expect("the race stat line");
            let race = race.parse::<u32>().expect("a numeric race identifier");
            headers.push((race, previous));
        }
        previous = offset;
        offset += line.len();
    }
    assert_eq!(headers.len(), 623);
    let race_ids: BTreeSet<_> = headers.iter().map(|&(race, _)| race).collect();
    assert_eq!(race_ids.len(), headers.len());
    assert!(!race_ids.contains(&0));

    let mut records = vec![
        ("file", String::new(), &actual[..]),
        ("preamble", String::new(), &actual[..headers[0].1]),
    ];
    for (index, &(race, start)) in headers.iter().enumerate() {
        let end = headers
            .get(index + 1)
            .map_or(actual.len(), |&(_, offset)| offset);
        records.push(("race", race.to_string(), &actual[start..end]));
    }

    let mut files = vec![String::from("monsters.txt")];
    for (index, (_, _, bytes)) in records.iter().enumerate().skip(1) {
        let filename = format!("record-{index}");
        std::fs::write(user.join(&filename), bytes).unwrap();
        files.push(filename);
    }
    let digests = Command::new("sha256sum")
        .current_dir(&user)
        .args(&files)
        .output()
        .expect("compare the spoiler record digests");
    assert!(digests.status.success());
    let mut digests = std::str::from_utf8(&digests.stdout).unwrap().lines();
    let mut expected = C_MANIFEST.lines();
    assert_eq!(expected.next(), Some("record\trace_id\tbytes\tsha256"));
    for (kind, race, bytes) in records {
        let digest = digests.next().unwrap().split_whitespace().next().unwrap();
        let row = format!("{kind}\t{race}\t{}\t{digest}", bytes.len());
        assert_eq!(
            expected.next(),
            Some(row.as_str()),
            "spoiler record {kind} {race}"
        );
    }
    assert_eq!(expected.next(), None);
    assert_eq!(digests.next(), None);

    let failure = spoil(&gamedata, &user, "missing-directory/monsters.txt");
    assert_eq!(failure.status.code(), Some(1));
    assert_eq!(
        failure.stderr,
        b"angband-headless: Cannot create spoiler file.\n"
    );
    std::fs::remove_dir_all(user).unwrap();
}
