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
