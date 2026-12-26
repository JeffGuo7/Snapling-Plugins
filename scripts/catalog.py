"""Validate or regenerate catalog.json. Python 3.10+, no network or dependencies."""

import argparse
import hashlib
import json
import subprocess
import sys
from pathlib import Path
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[1]
SKILL = ROOT / "skills/snapling-plugin"
STORE = ROOT / "plugins"
INDEX = ROOT / "catalog.json"
OFFICIAL = {
    "author": "JeffGuo7",
    "source": "https://github.com/JeffGuo7/Snapling-Plugins",
    "license": "MIT",
}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_bytes().decode("utf-8-sig"))


def provenance(folder, group):
    if group == "official":
        return OFFICIAL
    path = folder / "provenance.json"
    meta = read(path)
    require(isinstance(meta, dict) and set(meta) == {"author", "source", "license", "permission"},
            f"{path}: expected author, source, license, permission")
    for key, value in meta.items():
        require(isinstance(value, str) and value.strip() and value.isprintable(),
                f"{path}: missing or invalid {key}")
    src = urlsplit(meta["source"])
    require(src.scheme == "https" and src.hostname and src.username is None,
            f"{path}: provide an HTTPS source without credentials")
    require((folder / "LICENSE").read_text(encoding="utf-8").strip(), f"{folder}: empty LICENSE")
    return meta


def collect():
    entries, words, seen = {}, {}, set()
    for folder in (STORE, SKILL):
        for p in folder.rglob("*"):
            require(not p.is_symlink(), f"Symlinks are not supported: {p}")
    for group in ("official", "community"):
        for folder in sorted((STORE / group).iterdir()):
            if folder.name == "README.md" and folder.is_file():
                continue
            require(folder.is_dir(), f"Expected a plugin directory: {folder}")
            slug = folder.name
            file = folder / (slug + ".snapling")
            expected = {file.name, "README.md"}
            if group == "community":
                expected.update({"provenance.json", "LICENSE"})
            require({p.name for p in folder.iterdir()} == expected,
                    f"{folder}: expected only {sorted(expected)}")
            require((folder / "README.md").read_text(encoding="utf-8").strip(),
                    f"{folder}: empty README")
            subprocess.run([sys.executable, "-I", str(SKILL / "scripts/build.py"),
                            "--check", str(file)], check=True)
            plugin = read(file)
            require(slug == plugin["id"], f"{file}: plugin ID must match directory name")
            require(slug not in entries, f"Duplicate ID: {slug}")
            for label in [plugin["name"], *plugin["aliases"]]:
                key = label.casefold()
                require(key not in words, f"{label!r} used in {words.get(key)} and {slug}")
                words[key] = slug
            mode = next(k for k in ("steps", "prompt", "capability") if k in plugin)
            data = {k: plugin[k] for k in ("id", "version", "name", "description", "aliases", "icon")}
            extended = mode == "capability" or data["icon"] == "transfer"
            entries[slug] = {
                **data, "group": group, "mode": plugin.get("capability", mode),
                "host": "windows-lan-transfer" if extended else "windows-0.8.0+",
                **provenance(folder, group),
                "file": file.relative_to(ROOT).as_posix(),
                "sha256": hashlib.sha256(file.read_bytes()).hexdigest(),
            }
            seen.add(file)
    require(set(STORE.rglob("*.snapling")) == seen, "Uncatalogued .snapling file")
    for asset in (SKILL / "assets").glob("*.snapling"):
        item = entries.get(read(asset)["id"])
        require(item and item["group"] == "official" and
                (ROOT / item["file"]).read_bytes() == asset.read_bytes(),
                f"Skill example differs from official plugin: {asset.name}")
    return {"schema": 1, "plugins": list(entries.values())}


def check_versions(current, base):
    previous = {row["id"]: row for row in base["plugins"]}
    for row in current["plugins"]:
        key = row["id"]
        old = previous.get(key)
        if old and row["sha256"] != old["sha256"]:
            version = tuple(map(int, row["version"].split(".")))
            require(version > tuple(map(int, old["version"].split("."))),
                    f"{key}: update version above {old['version']} after modifying the plugin")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--write", action="store_true", help="update catalog.json")
    cli.add_argument("--base", type=Path, help="compare versions against a previous catalog")
    args = cli.parse_args()
    data = collect()
    if args.base:
        check_versions(data, read(args.base))
    elif INDEX.exists():
        check_versions(data, read(INDEX))
    text = json.dumps(data, indent=2, ensure_ascii=False) + "\n"
    if args.write:
        INDEX.write_text(text, encoding="utf-8", newline="\n")
    else:
        require(INDEX.read_text(encoding="utf-8") == text,
                "Catalog mismatch. Run python scripts/catalog.py --write")
    print(f"Verified {len(data['plugins'])} plugins.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, KeyError, TypeError, ValueError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
