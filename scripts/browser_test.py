"""Optional Chromium UI tests. pip install playwright, then playwright install chromium."""

import argparse
from contextlib import contextmanager
import hashlib
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
import re
from pathlib import Path
import threading
from urllib.parse import urlsplit

from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]
RELEASE = re.search(r"export const release = '(\d+\.\d+\.\d+)'", (ROOT / 'site/strings.mjs').read_text(encoding='utf-8')).group(1)
LANGS = ["zh-CN", "en-US", "ja-JP", "ko-KR"]


class Local(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(ROOT), **kwargs)

    def log_message(self, *args):
        pass


@contextmanager
def serve():
    with ThreadingHTTPServer(("127.0.0.1", 0), Local) as server:
        worker = threading.Thread(target=server.serve_forever, daemon=True)
        worker.start()
        try:
            yield f"http://127.0.0.1:{server.server_port}/"
        finally:
            server.shutdown()
            worker.join(5)


def check(page, lang, width, theme, save, issues):
    page.set_viewport_size({"width": width, "height": 900 if width > 800 else 800})
    page.emulate_media(color_scheme=theme, reduced_motion="reduce")
    page.select_option("#lang", lang)
    assert page.locator("html").get_attribute("lang") == lang
    assert page.locator(".brand").get_attribute("href") == f"https://snapling.net/{lang[:2]}/"
    assert page.locator("#contact").get_attribute("href") == f"https://snapling.net/{lang[:2]}/#contact"
    assert page.locator(".get-app").first.get_attribute("href") == f"https://snapling.net/{lang[:2]}/#start"
    assert RELEASE in page.locator('#versions [data-version="current"]').inner_text()
    assert not page.locator("img").evaluate_all("els=>els.some(i=>i.complete && !i.naturalWidth)")
    failures = page.evaluate("""() => Array.from(document.querySelectorAll(
      'body, .wrap, .top, .filterbar, #versions, #versions button, .intro, .detail, .description,.foot,.language, .credit, .sorting, .card'
    )).filter(e=>e.clientWidth && (e.scrollWidth > e.clientWidth+1 || e.scrollHeight>e.clientHeight+2))
      .map(e=>[e.className,e.scrollWidth-e.clientWidth,e.scrollHeight-e.clientHeight])""")
    if failures:
        issues.append((lang, width, theme, failures))
    if save and (width in (320, 390, 520, 1280) and (theme == "light" or width == 1280)):
        page.screenshot(path=str(save / f"{lang}-{width}-{theme}.png"), full_page=True)


def test(browser, base, save):
    context = browser.new_context(viewport={"width": 1280, "height": 900},
                                  locale="en-US", accept_downloads=True)
    context.add_init_script('''Object.defineProperty(navigator, "clipboard", {
        value: {writeText: async text => { window.testCopy = text; }}
    });''')
    page = context.new_page()
    page.set_default_timeout(6000)
    errors, urls, issues = [], [], []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("request", lambda r: urls.append(r.url))
    page.goto(base + "?lang=zh-CN")
    page.wait_for_selector("article.card")
    page.wait_for_load_state("networkidle")
    catalog = json.loads((ROOT / "catalog.json").read_text(encoding="utf-8"))["plugins"]
    assert page.locator(".card").count() == min(6, len(catalog))
    for lang in LANGS:
        for width in [320, 360, 390, 411, 480, 520, 620, 640, 768, 960, 1024, 1280, 1440]:
            check(page, lang, width, "light", save, issues)
        check(page, lang, 1280, "dark", save, issues)
        page.locator("#pages button").last.click()
        for width in [320, 390, 640, 1024, 1280]:
            check(page, lang, width, "light", None, issues)
        page.locator("#pages button").first.click()
    page.emulate_media(color_scheme="light")
    page.select_option("#lang", "ja-JP")
    page.locator("#filters button").nth(2).click()
    assert page.locator(".card").count() == min(6, sum(p["mode"] == "prompt" for p in catalog))
    page.locator("#filters button").first.click()
    page.keyboard.press("/")
    assert page.evaluate("document.activeElement.id") == "search"
    page.fill("#search", "글자 수")
    assert page.locator(".card").count() == 1
    assert "文字数" in page.locator(".detail").inner_text()
    page.locator(".detail").click()
    page.wait_for_selector("dialog #trial")
    if save:
        page.screenshot(path=str(save / "details.png"))
    assert "studio.character-count" in page.url
    page.keyboard.press("Escape")
    page.wait_for_url(lambda address: 'id=' not in address)
    assert page.locator(".card").count() == 1
    page.fill("#search", "zzzz-no-hit")
    page.click("#empty button")
    assert page.locator("#search").input_value() == ""
    page.select_option("#source", "community")
    assert page.locator(".card").count() == min(6, sum(p["group"] == "community" for p in catalog))
    page.select_option("#source", "all")
    page.select_option("#lang", "en-US")
    page.locator("#pages button").last.click()
    assert "page=2" in page.url
    page.go_back()
    assert page.locator("#pages [aria-current=page]").inner_text() == "1"
    page.evaluate("document.activeElement.blur()")
    page.keyboard.press("PageDown")
    assert "page=2" in page.url
    page.keyboard.press("PageUp")
    assert page.locator("#pages [aria-current=page]").inner_text() == "1"
    page.click('[data-version="0.11"]')
    page.fill("#search", "studio.recent-shots")
    expect(page.locator("article.card")).to_have_count(0)
    page.click('[data-version="current"]')
    expect(page.locator("article.card")).to_have_count(1)
    for row in catalog:
        page.fill("#search", "")
        page.fill("#search", row["id"])
        target = page.locator("article.card").filter(has_text=row["locales"].get(
            "en-US", row)["name"]).first
        if tuple(map(int,row["minVersion"].split("."))) > tuple(map(int,RELEASE.split("."))):
            expect(target).to_have_count(0)
            continue
        if row["mode"] == "voiceover":
            target.locator(".download").click()
            expect(page.locator("dialog details")).to_be_visible()
            with page.expect_download() as pending:
                page.locator("dialog .actions .primary").click()
            page.click("#close")
            page.wait_for_url(lambda address: 'id=' not in address)
        else:
            with page.expect_download() as pending:
                target.locator(".download").click()
        download = pending.value
        assert download.suggested_filename == row["id"] + ".snapling"
        content = Path(download.path()).read_bytes()
        assert hashlib.sha256(content).hexdigest() == row["sha256"]
        target.locator(".detail").click()
        page.wait_for_selector("dialog details")
        compatible = page.locator("dialog .compatible")
        assert compatible.count() == int("legacy" in row)
        if "legacy" in row:
            with page.expect_download() as pending:
                compatible.click()
            old = pending.value
            assert old.suggested_filename == row["id"] + "-0.8.snapling"
            assert hashlib.sha256(Path(old.path()).read_bytes()).hexdigest() == row["legacy"]["sha256"]
        page.click("#close")
        page.wait_for_url(lambda address: 'id=' not in address)
    voice = next(row for row in catalog if row["mode"] == "voiceover")
    for lang in LANGS:
        page.goto(base + f"?lang={lang}#v=0.14&id=studio.voiceover")
        expect(page.locator("dialog")).to_contain_text("0.15.0")
        assert page.locator('dialog a[href$=".slc"]').count() == 0
        assert page.locator('#versions [aria-pressed="true"]').get_attribute('data-version') == "0.14"
        page.click("dialog .primary")
        expect(page.locator('dialog a[href$=".slc"]')).to_have_count(4)
        expect(page.locator("dialog .privacy")).to_contain_text("CC BY-NC")
        for platform in ["windows-x86_64", "macos-aarch64", "macos-x86_64", "linux-x86_64"]:
            stem = f'studio.voiceover-{voice["version"]}-{platform}'
            asset = f"https://github.com/JeffGuo7/Snapling-Plugins/releases/download/components-{stem}/{stem}.slc"
            assert page.locator(f'dialog a[href="{asset}"]').count() == 1
        for width in (320, 1280):
            page.set_viewport_size({"width": width, "height": 800})
            assert page.locator('dialog').evaluate('d => d.scrollWidth <= d.clientWidth + 1')
        page.keyboard.press("Escape")
        expect(page.locator("dialog")).to_be_hidden()
    for tool in ("pdf-tools", "batch-images", "batch-rename", "text-diff", "qr-code"):
        page.goto(base + "?lang=zh-CN#v=0.10&id=studio." + tool)
        expect(page.locator("dialog")).to_contain_text("0.11.0")
        assert not page.locator("dialog .download").count()
        page.click("dialog .primary")
        expect(page.locator("#body .stock-preview")).to_have_js_property("naturalWidth", 1098)
        page.keyboard.press("Escape")
        expect(page.locator("dialog")).to_be_hidden()
    # Exercise both types of preview on the published deep links.
    for code in LANGS:
        for key in ("action-items", "code-names", "work-report"):
            page.goto(base + f"?lang={code}#id=studio.{key}")
            expect(page.locator("dialog .model-example")).to_be_visible()
            assert page.locator("#trial").count() == 0
            page.keyboard.press("Escape")
            expect(page.locator("dialog")).to_be_hidden()
    for key, source, result in [
        ("list-lines", "東京、北京；New York | 서울", "東京\n北京\nNew York\n서울"),
        ("filename", "今日: 1/2?.png", "今日： 1／2？.png"),
        ("halfwidth-numbers", "折扣 ００．５０％", "折扣 00.50%"),
        ("html-escape", "<em>A&B</em>", "&lt;em&gt;A&amp;B&lt;/em&gt;"),
    ]:
        page.goto(base + f"?lang=zh-CN#id=studio.{key}")
        page.wait_for_selector("#trial")
        page.wait_for_load_state("networkidle")
        before = len(urls)
        page.fill("#trial", source)
        assert page.locator("#output").text_content() == result
        assert len(urls) == before, "Trying a tool must not send text over the network"
        page.keyboard.press("Escape")
        expect(page.locator("dialog")).to_be_hidden()
    # Check actual localized previews on a cold navigation.
    for code in LANGS:
        page.goto(base + "?lang=" + code + "#id=shopdesk.inventory-check")
        screenshot = page.locator("#body .stock-preview")
        suffix = "" if code == "zh-CN" else "-" + code[:2]
        expect(screenshot).to_have_attribute("src", f"./previews/inventory-check{suffix}.png")
        expect(screenshot).to_have_js_property("naturalWidth", 1320)
        page.keyboard.press("Escape")
        expect(page.locator("dialog")).to_be_hidden()
    # Deep links preserve version limits even for the new table capability.
    page.goto(base + "?lang=en-US#v=0.9&id=shopdesk.inventory-check")
    page.wait_for_selector('#body')
    assert "0.10.0" in page.locator("#body").inner_text()
    assert page.locator('#body button.download').count() == 0
    page.keyboard.press("Escape")
    page.fill("#search", "shopdesk.inventory-check")
    page.wait_for_selector("#empty button")
    page.click("#empty button")
    page.wait_for_selector(".detail")
    assert page.locator(".detail").count() == 1 and "v=0.9" not in page.url
    page.click(".detail")
    page.wait_for_selector("#body .privacy")
    # Poll the DOM property without string evaluation, which the deployed
    # site's script-src policy can block when images are still downloading.
    expect(page.locator("#body .stock-preview")).to_have_js_property("naturalWidth", 1320)
    details = page.locator("#body").inner_text()
    assert page.locator("#body .stock-feedback").get_attribute('href').endswith("template=inventory.yml")
    assert "Try sample" in details and "B minus A" in details and "HTTP" not in details
    page.keyboard.press("Escape")
    # Closing an in-page result can dispatch an asynchronous history.back().
    page.wait_for_url(lambda address: 'id=' not in address)
    page.goto(base + "?lang=en-US#v=0.8")
    expect(page.locator('#versions [aria-pressed="true"]')).to_have_attribute('data-version', '0.8')
    page.wait_for_selector("article.card")
    for lang in LANGS:
        for width in [320, 390, 768, 940, 1280]:
            check(page, lang, width, "light", None, issues)
    page.select_option("#lang", "en-US")
    page.fill("#search", "studio.lan-transfer")
    page.wait_for_selector("#empty")
    page.click("#empty button")
    assert page.locator(".detail").count() == 1 and "v=0.8" not in page.url
    page.fill("#search", "example.json")
    page.click('#versions [data-version="0.8"]')
    page.locator("#search").press("Enter")
    page.wait_for_selector("#trial")
    assert "v=0.8" in page.url
    page.wait_for_load_state("networkidle")
    n = len(urls)
    demo = page.locator("#trial")
    demo.fill('{"this text stays in the browser": true}')
    assert "stays in the browser" in page.locator("#output").inner_text()
    assert "stays" not in page.url
    demo.fill("{")
    assert demo.get_attribute("aria-invalid") == "true"
    assert page.locator(".example button").last.is_disabled()
    page.locator(".example button").first.click()
    assert demo.get_attribute("aria-invalid") == "false"
    assert len(urls) == n, "Editing examples should not send data"
    page.locator("dialog .actions button.plain").click()
    assert page.evaluate("window.testCopy") == base + "?lang=en-US#v=0.8&id=example.json"
    page.locator("dialog details summary").click()
    legacy = next(i["legacy"] for i in catalog if i["id"] == "example.json")
    assert legacy["sha256"] in page.locator("dialog details pre").first.inner_text()
    with page.expect_download() as pending:
        page.click("dialog .primary.compatible")
    assert hashlib.sha256(Path(pending.value.path()).read_bytes()).hexdigest() == legacy["sha256"]
    page.keyboard.press("Escape")
    page.wait_for_url(lambda address: 'id=' not in address)
    expect(page.locator(".detail:focus")).to_have_count(1)
    for row in (i for i in catalog if "legacy" in i):
        # Pace the automated burst of legacy downloads in one tab. Keep the
        # normal browser download policy and verify each file independently.
        print("Checking legacy download", row["id"], flush=True)
        page.fill("#search", row["id"])
        page.wait_for_timeout(170)
        target = page.locator(".card").filter(has=page.locator(f'[data-id="{row["id"]}"]')).first
        with page.expect_download() as pending:
            target.locator(".download").click()
        old = pending.value
        assert old.suggested_filename == row["id"] + "-0.8.snapling"
        assert hashlib.sha256(Path(old.path()).read_bytes()).hexdigest() == row["legacy"]["sha256"]
    page.goto(base + "?lang=en-US#v=0.8&id=studio.lan-transfer")
    page.wait_for_selector("dialog[open]")
    assert not page.locator("dialog .compatible").count()
    assert "0.9.0" in page.locator("#body").inner_text()
    assert page.locator("dialog .actions a").get_attribute("href") == "https://snapling.net/en/#start"
    page.click("dialog .primary")
    page.wait_for_selector("dialog details")
    assert "v=0.8" not in page.url
    page.click("#close")
    page.wait_for_url(lambda address: 'id=' not in address)
    page.route("**/catalog.json", lambda route: route.fulfill(status=503))
    page.reload()
    page.wait_for_selector("#empty button")
    page.unroute("**/catalog.json")
    page.click("#empty button")
    page.wait_for_selector(".detail")
    page.route("**/plugins/**/*.snapling", lambda route: route.fulfill(status=200, body="{}"))
    page.fill("#search", "studio.lan-transfer")
    rejected = []
    page.on("download", lambda d: rejected.append(d))
    page.click(".download")
    page.locator('#toast').filter(has_text='mismatch').wait_for()
    assert not rejected
    page.click(".detail")
    page.wait_for_selector("dialog .warning")
    assert page.locator("dialog .actions .primary").is_disabled()
    page.click("#close")
    page.wait_for_url(lambda address: 'id=' not in address)
    page.fill("#search", "studio.voiceover")
    page.click(".detail")
    page.wait_for_selector("dialog .warning")
    assert page.locator("dialog .actions .primary").is_disabled()
    assert page.locator('dialog a[href$=".slc"]').count() == 0
    page.unroute("**/plugins/**/*.snapling")
    page.locator("dialog .warning + button").click()
    expect(page.locator('dialog a[href$=".slc"]')).to_have_count(4)
    page.wait_for_selector("dialog details")
    assert page.locator("dialog .actions .primary").is_enabled()
    assert not rejected
    page.click("#close")
    page.wait_for_url(lambda address: 'id=' not in address)
    page.click("#clear")
    page.click("#install")
    assert page.locator("dialog li").count() == 3
    page.click("#close")
    page.set_viewport_size({"width": 375, "height": 735})
    page.click("#submit")
    page.wait_for_load_state("networkidle")
    n = len(urls)
    upload = page.locator("dialog input[type=file]")
    upload.set_input_files({"name": "invalid.snapling", "mimeType": "text/plain", "buffer": b"{"})
    page.wait_for_selector("dialog .warning")
    actions = next(p for p in catalog if p["mode"] == "actions")
    upload.set_input_files(str(ROOT / actions["file"]))
    expect(page.locator("dialog .warning")).to_be_visible()
    sample = next(p for p in catalog if p["id"] == "example.json")
    upload.set_input_files(str(ROOT / sample["file"]))
    page.wait_for_selector("dialog textarea")
    assert sample["id"] in page.locator("dialog textarea").input_value()
    assert page.locator("dialog a").first.get_attribute("href").endswith("template=submit.yml")
    assert len(urls) == n, "Preview must not upload a file or start a request"
    if save:
        page.screenshot(path=str(save / "submission.png"))
    assert not [u for u in urls if not u.startswith("blob:") and urlsplit(u).netloc != urlsplit(base).netloc]
    assert not errors, errors
    context.close()
    print("Downloads, both variants, rejection, retry, search, paging, history and private previews passed.")
    if issues:
        print("Layout issues", len(issues), issues[:12])
        raise AssertionError("Review clipped content")
    print("All four languages, light/dark and responsive layouts passed.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--chromium", help="optional local Chromium executable")
    parser.add_argument("--screens", type=Path, help="write synthetic UI screenshots")
    args = parser.parse_args()
    if args.screens:
        args.screens.mkdir(exist_ok=True, parents=True)
    with serve() as address, sync_playwright() as p:
        app = p.chromium.launch(executable_path=args.chromium)
        try:
            test(app, address, args.screens)
        finally:
            app.close()
