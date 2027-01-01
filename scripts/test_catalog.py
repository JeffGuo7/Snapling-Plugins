"""Offline checks for the authoring skill, catalog and contribution flow."""
import argparse
import contextlib
import copy
import hashlib
import io
import json
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
CAT = runpy.run_path(str(ROOT / "scripts/catalog.py"))
SKILL = CAT["RULES"]
BASE = CAT["read"](CAT["SKILL"] / "assets/slug.snapling")


class PluginTests(unittest.TestCase):
    def test_docs(self):
        ids = {p["id"] for p in CAT["collect"]()["plugins"] if p["group"] == "official"}
        for readme in ["README.md", "README.en.md", "README.ja.md", "README.ko.md"]:
            page = (ROOT / readme).read_text(encoding="utf-8")
            self.assertEqual(ids, set(re.findall(r"#id=([-a-z0-9.]+)", page)))
            for url in re.findall(r"\]\(([^)\s]+)\)", page):
                if not url.startswith(("https://", "#")):
                    path = ROOT / url.split("#")[0]
                    self.assertTrue(path.exists() and path.resolve().is_relative_to(ROOT), url)

    def test_skill_guide(self):
        source = (CAT["SKILL"] / "SKILL.md").read_text(encoding="utf-8")
        snippets = source.split("```json\n")[1:]
        self.assertTrue(snippets)
        for block in snippets:
            data = json.loads(block.split("\n```")[0], object_pairs_hook=SKILL["unique"])
            self.assertTrue(SKILL["validate"](data))
            self.assertTrue(SKILL["validate"](SKILL["for_legacy"](data)))

    def test_catalog(self):
        data = CAT["collect"]()
        self.assertEqual(CAT["encode"](data), (ROOT / "catalog.json").read_bytes())
        for item in data["plugins"]:
            raw = (ROOT / item["file"]).read_bytes()
            self.assertEqual(len(raw), item["bytes"])
            self.assertEqual(hashlib.sha256(raw).hexdigest(), item["sha256"])
            self.assertIn(item["mode"], {"steps", "prompt", "actions", "lan-transfer", "inventory-check", *CAT["RULES"]["LOCAL_WINDOWS"]})

    def test_compatibility_files(self):
        data = CAT["collect"]()
        CAT["check_legacy"](data, False)
        for row in data["plugins"]:
            if row["group"] != "official" or row["mode"] not in {"steps", "prompt"}:
                self.assertNotIn("legacy", row)
                continue
            old = row["legacy"]
            raw = (ROOT / old["file"]).read_bytes()
            self.assertEqual(len(raw), old["bytes"])
            self.assertEqual(hashlib.sha256(raw).hexdigest(), old["sha256"])
            legacy = json.loads(raw)
            current = CAT["read"](ROOT / row["file"])
            self.assertIn(legacy["icon"], SKILL["LEGACY_ICONS"])
            self.assertNotIn("locales", legacy)
            self.assertEqual({**legacy, "icon": current["icon"], "locales": current["locales"]}, current)

    def test_localized_labels_and_host_boundaries(self):
        self.assertTrue(SKILL["validate"](BASE))
        for bad in [{}, {"de-DE": {}}, {"ja-JP": {"name": "テスト"}},
                    {"ko-KR": {"name": "번역", "description": "no"}},
                    {"en-US": {"name": "X", "description": "x", "prompt": "not allowed"}},
                    {"zh-CN": {"name": "ABC", "description": "hello\u202e"}}]:
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                SKILL["validate"]({**BASE, "locales": bad})
        for patch in [{"prompt": "no"}, {"path": "../x"}, {"id": "../unsafe"},
                      {"example": {"input": "bad", "output": "different"}},
                      {"aliases": ["dup", "DUP"]}, {"version": "1.1.00"}]:
            with self.subTest(patch=patch), self.assertRaises(ValueError):
                SKILL["validate"]({**BASE, **patch})
        with self.assertRaises(ValueError):
            json.loads('{"schema":1,"schema":2}', object_pairs_hook=SKILL["unique"])

    def test_conflicts_and_versions(self):
        old = CAT["collect"]()
        newer = copy.deepcopy(old)
        a, b = newer["plugins"][:2]
        a["locales"]["ja-JP"]["name"] = b["locales"]["ko-KR"]["name"]
        with self.assertRaises(ValueError):
            CAT["make_index"](newer["plugins"])
        a["sha256"] = "changed"
        with self.assertRaises(ValueError):
            CAT["check_versions"](newer, old)
        a["version"] = "10.0.0"
        CAT["check_versions"](newer, old)
        a["group"] = "community"
        with self.assertRaises(ValueError):
            CAT["check_versions"](newer, old)

    def test_submission(self):
        # Make a separate repository fixture. Neither the source tree nor a
        # user's Snapling configuration is a target for this test.
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp).resolve()
            repo = base / "repo"
            repo.mkdir()
            for folder in ("plugins", "legacy", "scripts", "site", "skills"):
                shutil.copytree(ROOT / folder, repo / folder)
            shutil.copyfile(ROOT / "catalog.json", repo / "catalog.json")
            file = base / "文字.snapling"
            data = {**BASE, "id": "test.prefix", "name": "测试工具", "aliases": ["test-prefix"],
                    "locales": {"ja-JP": {"name": "テストツール", "description": "テスト用です"}}}
            file.write_bytes(CAT["encode"](data))
            license_file = ROOT / "LICENSE"
            args = argparse.Namespace(file=file, author="Test", source="https://example.org/p",
                                      license="MIT", permission="Example only", license_file=license_file,
                                      tested="Offline unit test", readme=None, write=False)
            submit = runpy.run_path(str(repo / "scripts/submit.py"))["submit"]
            folder = repo / "plugins/community" / data["id"]
            with contextlib.redirect_stdout(io.StringIO()):
                submit(args)
                self.assertFalse(folder.exists())
                args.write = True
                submit(args)
                self.assertEqual((folder / "LICENSE").read_bytes(), license_file.read_bytes())
                self.assertEqual((folder / (data["id"] + ".snapling")).read_bytes(), file.read_bytes())
                with self.assertRaises(ValueError):
                    submit(args)
            updated = CAT["read"](repo / "catalog.json")
            self.assertEqual(updated["plugins"][-1]["group"], "community")
            self.assertFalse(list(repo.glob(".submission-*")))
            subprocess.run([sys.executable, "-I", "scripts/catalog.py"], cwd=repo, check=True)

    def test_source_and_legacy(self):
        source = {**CAT["OFFICIAL"], "permission": "On file"}
        for bad in ["http://example.org", "https://a:b@example.org", "https://example.org/?key=x",
                    "javascript:alert(1)", "https://example.org:8123", "https://a b/"]:
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                CAT["validate_source"]({**source, "source": bad})
        with tempfile.TemporaryDirectory() as tmp:
            output = Path(tmp) / "old.snapling"
            cmd = [sys.executable, "-I", str(CAT["SKILL"] / "scripts/build.py"), "--legacy",
                   "-o", str(output)]
            subprocess.run([*cmd, str(CAT["SKILL"] / "assets/slug.snapling")], check=True)
            data = CAT["read"](output)
            self.assertNotIn("locales", data)
            self.assertEqual(data["steps"], BASE["steps"])
            self.assertNotEqual(subprocess.run([*cmd, str(CAT["SKILL"] / "assets/lan-transfer.snapling")],
                                               stderr=subprocess.DEVNULL).returncode, 0)
            self.assertEqual(data, CAT["read"](output))


if __name__ == "__main__":
    unittest.main()
