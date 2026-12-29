"""Prepare a community plugin contribution. Offline preview by default, never uploads."""

import argparse
import html
import os
from pathlib import Path
import runpy
import sys
import tempfile

catalog = runpy.run_path(str(Path(__file__).resolve().with_name("catalog.py")))
require = catalog["require"]
build = catalog["RULES"]


def escape(value):
    return html.escape(value).replace("@", "&#64;").replace("[", "&#91;").replace("]", "&#93;")


def guide(plugin, meta, tested):
    if "steps" in plugin:
        use = "Local text transformation. No key or network needed."
        preview = plugin["example"]
        example = ("<pre>" + html.escape(preview["input"] + "\n→ " + preview["output"]) + "</pre>")
    elif "prompt" in plugin:
        use = "Windows. The selected provider receives the input and prompt after confirmation. Fees may apply."
        example = "<pre>" + html.escape(plugin["prompt"]) + "</pre>"
    elif plugin.get("capability") in build["LOCAL_WINDOWS"] + ["inventory-check"]:
        use = "Local desktop panel. No online provider."
        example = ("Renames selected files in place after confirmation. Undo before closing."
                   if plugin["capability"] == "batch-rename" else "Only processes user-provided input.")
    else:
        use = "Windows. LAN sharing only starts on request. Anyone with the link can transfer files over HTTP."
        example = "Use a trusted network. Save received files before stopping the session."
    keyword = escape((plugin["aliases"] or [plugin["name"]])[0])
    minimum = "0.9.0" if plugin.keys() & {"capability", "locales"} or plugin["icon"] not in build["LEGACY_ICONS"] else "0.8.0"
    if plugin.get("capability") == "inventory-check" or plugin["icon"] == "inventory":
        minimum = "0.10.0"
    if plugin.get("capability") in build["LOCAL_WINDOWS"] or plugin["icon"] in build["LOCAL_WINDOWS"]:
        minimum = "0.11.0"
    if plugin.get("capability") in build["SESSION_TOOLS"] or plugin["icon"] in build["SESSION_TOOLS"]:
        minimum = "0.14.0"
    return (f"# {escape(plugin['name'])}\n\n{escape(plugin['description'])}\n\n"
            f"Snapling {minimum}+ · {plugin['id']} · v{plugin['version']}\n\n"
            f"Import the .snapling file, search for <code>{keyword}</code> and press Enter.\n\n"
            f"## Usage and data\n\n{use}\n\n{example}\n\n"
            f"## Tested\n\n{escape(tested)}\n\n"
            f"## Credits\n\n{escape(meta['author'])} · {escape(meta['license'])}\n\n"
            f"{escape(meta['source'])}\n\n{escape(meta['permission'])}\n")


def submit(args):
    data, status = build["load"](catalog["regular"](args.file, build["LIMIT"]))
    require(args.file.suffix.lower() == ".snapling", "Provide a .snapling file")
    require("steps" not in data or "example" in data, "Add an input/output example for local tools")
    meta = catalog["validate_source"]({
        "author": args.author, "source": args.source,
        "license": args.license, "permission": args.permission,
    })
    tested = build["text"](args.tested, "tested", 1, 1024, label=True)
    slug = data["id"]
    current = catalog["collect"]()
    index = catalog["INDEX"]
    require(index.read_bytes() == catalog["encode"](current), "Resolve existing catalog changes first")
    target = catalog["STORE"] / "community" / slug
    require(not target.exists() and not target.is_symlink(), f"{slug} already exists. Edit it in place.")
    require(all(item["id"] != slug for item in current["plugins"]), f"Duplicate ID: {slug}")
    license_file = catalog["regular"](args.license_file)
    readme = (catalog["regular"](args.readme).read_bytes() if args.readme
              else guide(data, meta, tested).encode("utf-8"))
    # A sibling scratch directory makes rename atomic. The destination never
    # receives a partial contribution or files from the author's working tree.
    with tempfile.TemporaryDirectory(prefix=".submission-", dir=catalog["ROOT"]) as work:
        stage = Path(work) / slug
        stage.mkdir()
        (stage / f"{slug}.snapling").write_bytes(args.file.read_bytes())
        (stage / "README.md").write_bytes(readme)
        (stage / "LICENSE").write_bytes(license_file.read_bytes())
        (stage / "provenance.json").write_bytes(catalog["encode"](meta))
        item = catalog["entry"](stage, "community")
        updated = catalog["make_index"]([*current["plugins"], item])
        print(f"{slug} v{item['version']} · {item['mode']} · Snapling {item['minVersion']}+")
        print(f"{status}\nSHA-256 {item['sha256']}")
        if not args.write:
            print("Preview only. Add --write to prepare the directory and index.")
            return
        require(index.read_bytes() == catalog["encode"](current), "Catalog changed. Retry.")
        require(not target.exists() and not target.is_symlink(), "Destination already exists")
        stage.rename(target)
        try:
            catalog["write_index"](updated, index)
        except OSError:
            # Do not delete or overwrite any existing path.
            if not stage.exists():
                os.rename(target, stage)
            raise
    print(f"Prepared plugins/community/{slug}/ and catalog.json. Review them before opening a PR.")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("file", type=Path, help="a complete .snapling file")
    cli.add_argument("--author", required=True)
    cli.add_argument("--source", required=True, help="original public HTTPS permalink")
    cli.add_argument("--license", required=True, help="license identifier or name")
    cli.add_argument("--license-file", required=True, type=Path, help="original license and notices")
    cli.add_argument("--permission", required=True, help="link or explanation for redistribution")
    cli.add_argument("--tested", required=True, help="what was tested and where")
    cli.add_argument("--readme", type=Path, help="use your own README instead of the generated guide")
    cli.add_argument("--write", action="store_true", help="prepare files for a new plugin, no git commands")
    submit(cli.parse_args())


if __name__ == "__main__":
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", errors="backslashreplace")
    try:
        main()
    except (OSError, KeyError, ValueError, TypeError, RecursionError) as error:
        sys.exit(str(error))
