#!/usr/bin/env python3
"""Rebuild src/lexicon.delta from the two pinned Kokoro 1.1 dictionaries.

    python scripts/make_lexicon_delta.py kokoro-multi-lang-v1_1.tar.bz2 [--check]

Pass --base old/lexicon-zh.txt to run offline. The generated delta is a modified
representation of sherpa-onnx lexicon-zh.txt, distributed under Apache-2.0.
Generator attribution: Copyright 2025 Xiaomi Corp. (Fangjun Kuang).
https://github.com/k2-fsa/sherpa-onnx/blob/master/scripts/kokoro/v1.1-zh/generate_lexicon_zh.py
https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/kokoro-multi-lang-v1_1.tar.bz2
"""

import argparse
import difflib
import hashlib
import itertools
from pathlib import Path
import struct
import tarfile
import urllib.request

BASE_URL = (
    "https://modelscope.cn/models/Lorqa/kokoro-multi-lang-v1_1/resolve/"
    "1c08dcb49d9e5446de6b848626e1354efb47b8c1/lexicon-zh.txt"
)
BASE = (2120131, "fea060803db3e59193987f1a3436f56917bda09f3b3595b6588e46ae60cebf93")
TARGET = (2122145, "b8a5355d282c26b2e6b739c79dcf9a899f92abd7af3361f4039684b384da9486")
ARCHIVE_SHA = "6875844c082121da6e448dcb1e7f22f579042589e48611907a7d4913e88bed62"
OUTPUT = Path(__file__).resolve().parents[1] / "src" / "lexicon.delta"


def verified(stream, pin):
    data = stream.read(pin[0] + 1)
    if (len(data), hashlib.sha256(data).hexdigest()) != pin:
        raise ValueError("Unexpected lexicon size or SHA-256")
    return data


def target(path):
    with path.open("rb") as archive:
        digest = hashlib.sha256()
        for block in iter(lambda: archive.read(1024 * 1024), b""):
            digest.update(block)
        if digest.hexdigest() != ARCHIVE_SHA:
            raise ValueError("Unexpected Kokoro archive SHA-256")
        archive.seek(0)
        with tarfile.open(fileobj=archive, mode="r|bz2") as tar:
            for entry in tar:
                if entry.name == "kokoro-multi-lang-v1_1/lexicon-zh.txt" and entry.isfile():
                    return verified(tar.extractfile(entry), TARGET)
    raise ValueError("Missing target lexicon")


def make_delta(old, new):
    before, after = old.splitlines(keepends=True), new.splitlines(keepends=True)
    positions = list(itertools.accumulate(map(len, before), initial=0))
    delta = bytearray(b"SLX1\0")  # binary, including on Git checkouts with autocrlf
    matcher = difflib.SequenceMatcher(None, before, after, autojunk=False)
    for op, i, j, k, end in matcher.get_opcodes():
        if op == "equal":
            continue
        replacement = b"".join(after[k:end])
        delta += struct.pack("<IHH", positions[i], positions[j] - positions[i], len(replacement))
        delta += replacement
    return delta


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--base", type=Path)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    new = target(args.archive)
    with (args.base.open("rb") if args.base else urllib.request.urlopen(BASE_URL, timeout=30)) as src:
        delta = make_delta(verified(src, BASE), new)
    if args.check:
        if OUTPUT.read_bytes() != delta:
            raise SystemExit("lexicon.delta differs from the pinned dictionaries")
    else:
        OUTPUT.write_bytes(delta)
    print(f"{OUTPUT.name}  {len(delta)} bytes  {hashlib.sha256(delta).hexdigest()}")


if __name__ == "__main__":
    main()
