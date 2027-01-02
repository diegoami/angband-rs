# angband-headless

The first Rust frontend: scripted keys and prompt policies, with the command
language and run files fixed by `docs/ARCHITECTURE.md` §10. P9.11 implements the
driver.

## Stock character snapshot

Use an empty user directory for the stock comparison. The numeric race and
class IDs are the oracle's birth menu indexes. The command writes JSONL to
stdout immediately after birth acceptance, with the shops stocked and before
the initial town is generated.

```sh
mkdir -p build/stock-birth-user
cargo run -p angband-headless -- dump-player-at-birth \
  engine/angband/lib/gamedata build/stock-birth-user 17 0 0 M6Fixture
```

## Stock terminal replay snapshots

The terminal capture starts a fresh stock character, enters town, and runs the
pre-input display update. Level `1` writes the initial town snapshot. Level
`5` applies the replay's level-five and Lantern setup before writing the dump.
Both use the same JSONL format as the birth snapshot.

```sh
mkdir -p build/stock-terminal-user
cargo run -p angband-headless -- dump-player-at-terminal \
  engine/angband/lib/gamedata build/stock-terminal-user 17 0 0 1 M6Fixture
cargo run -p angband-headless -- dump-player-at-terminal \
  engine/angband/lib/gamedata build/stock-terminal-user 17 0 0 5 M6Fixture
```
