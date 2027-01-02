"""Log hashes for all reference outputs and log the bytes of changed cases."""
import base64
import gzip
from hashlib import sha256
import lzma
from pathlib import Path
import sys

capture_dir = Path(sys.argv[1])
for capture in sorted(capture_dir.glob("*.tsv")):
    if capture.name.startswith("stock-"):
        reference = Path("frontends/headless/tests/fixtures") / capture.name
    elif capture.name == "player-birth.tsv":
        reference = Path("parity/tests/fixtures/player-birth-controlled-store.tsv.xz")
    else:
        reference = Path("parity/tests/fixtures") / capture.name
    original = lzma.decompress(reference.read_bytes()) if reference.suffix == ".xz" else reference.read_bytes()
    current = capture.read_bytes()
    print(f"REFERENCE {sha256(current).hexdigest()} {reference} "
          f"{'identical' if current == original else 'changed'}")
    if current != original:
        print(f"BEGIN REFERENCE {capture.name}")
        print(base64.encodebytes(gzip.compress(current, mtime=0)).decode(), end="")
        print(f"END REFERENCE {capture.name}")
