"""Check plugins and build the public catalog. Python 3.10+, offline."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import runpy
import re
import sys
import tempfile
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[1]
SKILL = ROOT / "skills/snapling-plugin"
STORE = ROOT / "plugins"
INDEX = ROOT / "catalog.json"
RULES = runpy.run_path(str(SKILL / "scripts/build.py"))
OFFICIAL = {
    "author": "JeffGuo7",
    "source": "https://github.com/JeffGuo7/Snapling-Plugins",
    "license": "MIT",
}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_bytes().decode("utf-8-sig"), object_pairs_hook=RULES["unique"],
                      parse_constant=RULES["invalid_number"])


def regular(path, limit=128 * 1024):
    require(path.is_file() and not path.is_symlink() and 0 < path.stat().st_size <= limit,
            f"{path}: expected a regular file of 1–{limit} bytes")
    require(path.read_text(encoding="utf-8-sig").strip(), f"{path}: empty file")
    return path


def validate_source(meta):
    lengths = {"author": 80, "source": 1024, "license": 120, "permission": 1024}
    require(isinstance(meta, dict) and set(meta) == lengths.keys(),
            "Provide author, source, license and permission")
    for key, value in meta.items():
        RULES["text"](value, key, 1, lengths[key], label=True)
        require(value.isprintable(), f"Invalid {key}")
    url = meta["source"]
    src = urlsplit(url)
    require(src.scheme == "https" and src.hostname and src.username is None and src.password is None
            and not any(x.isspace() for x in url) and "\\" not in url and src.query == ""
            and src.port in (None, 443),
            "Provide a public HTTPS source without credentials, query parameters or custom ports")
    return meta


def validate_actions(plugin, group):
    # The official catalog ships reviewed action bundles. Community submissions
    # still use the existing schema 1 review and provenance process.
    require(group == "official" and type(plugin.get("schema")) is int and plugin["schema"] == 2,
            "Schema 2 requires an official action bundle")
    fields, text = RULES["fields"], RULES["text"]
    fields(plugin, "schema id name version description icon aliases locales actions", "plugin")
    RULES["validate_header"](plugin)
    require(not plugin["id"].startswith(("skill.", "mcp.")) and plugin["icon"] != "voiceover", "Reserved")
    actions = plugin.get("actions")
    require(isinstance(actions, list) and 1 <= len(actions) <= 4, "Expected 1-4 actions")
    ids, labels = set(), set()
    for op in actions:
        base = "id name locales "
        fields(op, base + "steps media workflow input columns wasmHex rule", "action")
        key = text(op.get("id"), "id", 1, 32, label=True)
        require(re.fullmatch("[a-z0-9]+(?:-+[a-z0-9]+)*", key) and key not in ids, "Invalid action ID")
        ids.add(key)
        loc = op.get("locales")
        fields(loc, " ".join(RULES["LANGUAGES"]), "locales")
        require({"en-US", "ja-JP", "ko-KR"} <= loc.keys(), "Missing action translations")
        names = {text(s, "name", 1, 32, label=True).casefold() for s in [op.get("name"), *loc.values()]}
        require(not names & (labels | RULES["RESERVED"] | RULES["LOCALIZED"]), "Ambiguous action")
        labels.update(names)
        if "steps" in op:
            fields(op, base + "steps", key)
            require(isinstance(op["steps"], list) and 1 <= len(op["steps"]) <= 16, "Invalid steps")
            for i, step in enumerate(op["steps"]):
                RULES["step"](step, i)
        elif "media" in op:
            fields(op, base + "media", key)
            require(op["media"] in ("png-gray", "png-info", "wav-mono", "wav-info"), "Invalid media")
        elif "workflow" in op:
            fields(op, base + "workflow input", key)
            flow = op["workflow"]
            require(op.get("input") in ("none", "text") and isinstance(flow, list)
                    and 1 <= len(flow) <= 4 and all(isinstance(v, str) for v in flow), "Invalid workflow")
        else:
            fields(op, base + "columns rule wasmHex", key)
            cols = op.get("columns")
            require(isinstance(cols, list) and 1 <= len(cols) <= 8, "Expected 1-8 columns")
            require(len({text(c, "column", 1, 64, label=True) for c in cols}) == len(cols), "Repeated column")
            if op.get("rule") == "predicate":
                code = op.get("wasmHex")
                require(len(cols) == 2 and isinstance(code, str) and len(code) <= 16384
                        and re.fullmatch("0061736d01000000(?:[0-9a-fA-F]{2})+", code), "Invalid predicate")
            else:
                require(op.get("rule") in ("duplicates", "missing") and "wasmHex" not in op, "Invalid rule")


def entry(folder, group):
    slug = folder.name
    require(group in {"official", "community"} and folder.is_dir() and not folder.is_symlink(),
            f"Expected a plugin directory: {folder}")
    file = folder / (slug + ".snapling")
    expected = {file.name, "README.md"}
    if group == "community":
        expected.update({"provenance.json", "LICENSE"})
    require({p.name for p in folder.iterdir()} == expected,
            f"{folder}: expected only {sorted(expected)}")
    regular(folder / "README.md")
    meta = OFFICIAL
    if group == "community":
        regular(folder / "LICENSE")
        meta = validate_source(read(regular(folder / "provenance.json", 8192)))
    try:
        plugin = read(regular(file, RULES["LIMIT"]))
        if isinstance(plugin, dict) and plugin.get("schema") == 2:
            validate_actions(plugin, group)
        else:
            RULES["validate"](plugin)
    except (ValueError, RecursionError) as error:
        raise ValueError(f"{file}: {error}") from error
    require(slug == plugin["id"], f"{file}: plugin ID must match directory name")
    require(slug.split(".")[0] not in {"con", "prn", "aux", "nul",
            *(f"{p}{n}" for p in ("com", "lpt") for n in range(1, 10))},
            f"{slug}: Windows device name cannot be used as a filename")
    mode = next(k for k in ("steps", "prompt", "capability", "actions") if k in plugin)
    if mode == "steps":
        require("example" in plugin, f"{slug}: provide a repeatable input/output example")
    labels = plugin.get("locales", {})
    if group == "official":
        require({"en-US", "ja-JP", "ko-KR"} <= labels.keys(),
                f"{slug}: official plugins need English, Japanese and Korean labels")
    data = {k: plugin[k] for k in ("id", "version", "name", "description", "aliases", "icon")}
    minimum = "0.9.0" if labels or mode == "capability" or data["icon"] not in RULES["LEGACY_ICONS"] else "0.8.0"
    if plugin.get("capability") == "inventory-check" or data["icon"] == "inventory":
        minimum = "0.10.0"
    if plugin.get("capability") in RULES["LOCAL_WINDOWS"] or data["icon"] in RULES["LOCAL_WINDOWS"]:
        minimum = "0.11.0"
    if plugin.get("capability") in RULES["SESSION_TOOLS"] or plugin["icon"] in RULES["SESSION_TOOLS"]:
        minimum = "0.14.0"
    if plugin.get("capability") == "voiceover":
        require(group=="official" and slug=="studio.voiceover","Only signed official components are supported")
        minimum = "0.15.0"
    raw = file.read_bytes()
    compatibility = {}
    if mode == "actions":
        minimum = "0.19.0"
    if group == "official" and mode in ("steps", "prompt"):
        compatible = RULES["compact"](RULES["for_legacy"](plugin))
        compatibility["legacy"] = {"file": f"legacy/{slug}-0.8.snapling", "bytes": len(compatible),
                                   "sha256": hashlib.sha256(compatible).hexdigest()}
    return {
        **data, **compatibility, "locales": labels, "group": group, "mode": plugin.get("capability", mode),
        "host": f"windows-{minimum}+", "minVersion": minimum, **meta,
        "file": f"plugins/{group}/{slug}/{slug}.snapling",
        "bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest(),
    }


def make_index(items):
    seen, words = set(), {}
    for item in items:
        slug = item["id"]
        require(slug not in seen, f"Duplicate ID: {slug}")
        seen.add(slug)
        names = [item["name"], *item["aliases"], *(d["name"] for d in item["locales"].values())]
        for label in names:
            key = label.casefold()
            require(words.setdefault(key, slug) == slug,
                    f"{label!r} used in {words[key]} and {slug}")
    return {"schema": 1, "plugins": sorted(items, key=lambda row: (row["group"] != "official", row["id"]))}


def collect():
    items, seen = [], set()
    for folder in (STORE, SKILL):
        require(not folder.is_symlink(), f"Symlinks are not supported: {folder}")
        for path in folder.rglob("*"):
            require(not path.is_symlink(), f"Symlinks are not supported: {path}")
    for group in ("official", "community"):
        for folder in sorted((STORE / group).iterdir()):
            if folder.name == "README.md" and folder.is_file():
                continue
            item = entry(folder, group)
            items.append(item)
            seen.add(ROOT / item["file"])
            regular(ROOT / "site/icons" / (item["icon"] + ".svg"))
    require(set(STORE.rglob("*.snapling")) == seen, "Uncatalogued .snapling file")
    data = make_index(items)
    by_id = {item["id"]: item for item in items}
    bundles = {item["id"]: read(ROOT / item["file"])["actions"]
               for item in items if item["mode"] == "actions"}
    targets = {"system.read", "system.clean", "system.save"}
    targets.update(key + "/" + op["id"] for key, ops in bundles.items() for op in ops if "workflow" not in op)
    for key, ops in bundles.items():
        for op in ops:
            require(set(op.get("workflow", [])) <= targets, f"{key}: unknown or nested workflow dependency")
    for asset in (SKILL / "assets").glob("*.snapling"):
        item = by_id.get(read(asset)["id"])
        require(item and item["group"] == "official" and
                (ROOT / item["file"]).read_bytes() == asset.read_bytes(),
                f"Skill example differs from official plugin: {asset.name}")
    return data


def check_versions(current, base):
    previous = {row["id"]: row for row in base["plugins"]}
    for row in current["plugins"]:
        key = row["id"]
        old = previous.get(key)
        if not old:
            continue
        require(old["group"] == row["group"], f"{key}: plugin origin changed")
        if row["sha256"] != old["sha256"]:
            version = tuple(map(int, row["version"].split(".")))
            require(version > tuple(map(int, old["version"].split("."))),
                    f"{key}: update version above {old['version']} after modifying the plugin")


def encode(data):
    return (json.dumps(data, indent=2, ensure_ascii=False) + "\n").encode("utf-8")


def write_index(data, path=INDEX):
    write_bytes(encode(data), path)


def write_bytes(payload, path):
    tmp = tempfile.NamedTemporaryFile(dir=path.parent, delete=False)
    try:
        with tmp:
            tmp.write(payload)
        os.replace(tmp.name, path)
    finally:
        Path(tmp.name).unlink(missing_ok=True)


def check_legacy(data, write):
    folder = ROOT / "legacy"
    require(not folder.is_symlink(), "Expected a regular legacy directory")
    if write:
        folder.mkdir(exist_ok=True)
    expected = set()
    for row in data["plugins"]:
        if "legacy" not in row:
            continue
        path = ROOT / row["legacy"]["file"]
        require(not path.is_symlink(), f"Unexpected symlink: {path}")
        source = read(ROOT / row["file"])
        raw = RULES["compact"](RULES["for_legacy"](source))
        if write:
            write_bytes(raw, path)
        require(regular(path, RULES["LIMIT"]).read_bytes() == raw,
                f"{path}: mismatch. Run python scripts/catalog.py --write")
        expected.add(path)
    require(set(folder.iterdir()) == expected, "Remove unlisted legacy files")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--write", action="store_true", help="update catalog.json and compatible downloads for 0.8.0")
    cli.add_argument("--base", type=Path, help="compare versions against a previous catalog")
    args = cli.parse_args()
    data = collect()
    if args.base or INDEX.exists():
        check_versions(data, read(args.base or INDEX))
    check_legacy(data, args.write)
    if args.write:
        write_index(data)
    else:
        require(INDEX.read_bytes() == encode(data),
                "Catalog mismatch. Run python scripts/catalog.py --write")
    print(f"Verified {len(data['plugins'])} plugins.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, KeyError, TypeError, ValueError, RecursionError) as error:
        sys.exit(str(error))
