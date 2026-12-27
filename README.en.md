# Snapling plugins

[简体中文](README.md) · English · [日本語](README.ja.md) · [한국어](README.ko.md)

[Browse plugins](https://plugins.snapling.net/?lang=en-US) · [Snapling website](https://snapling.net/en/) · [App source](https://github.com/JeffGuo7/Snapling) · [Authoring skill](skills/snapling-plugin/) · [Contribute](CONTRIBUTING.md#contribute-a-plugin)

Each tool is a single `.snapling` file. Search by name, description, alias or author across all four languages. Use `/` to focus search, then Page Up and Page Down to browse. A shared detail link omits your search.

[![Snapling catalog with local, model and LAN tools](previews/catalog-en.png)](https://plugins.snapling.net/?lang=en-US)

## Install

1. Open a plugin’s details. Check the example, requested capability and minimum version. The catalog checks the download against its listed size, SHA-256, ID and version.
2. Double-click the downloaded file on Windows. With Snapling 0.9.0+, open Plugins from **Alt + Q**, then drag files in or use **Ctrl + I** to select several.
3. Review and confirm. Type a keyword and press Enter. Press **Ctrl + D** in Plugins to pin a favorite.

Try [Format JSON](https://plugins.snapling.net/?lang=en-US#id=example.json) and seven other local tools before installing. Edit the sample and see the result in your browser. Your input stays on your device.

Using the Windows installer? The [0.8 catalog](https://plugins.snapling.net/?lang=en-US#v=0.8) offers [compatible files](legacy/) for 11 text tools. They keep the same actions and IDs with default names and classic icons. Install one variant per ID. Multilingual names, batch import and LAN transfer require Snapling 0.9.0 or later on Windows.

## Official collection

| Details and download | Search | Runs via | Repository |
| --- | --- | --- | --- |
| [LAN transfer](https://plugins.snapling.net/?lang=en-US#id=studio.lan-transfer) | `lan` | LAN | [Files](plugins/official/studio.lan-transfer/) |
| [Format JSON](https://plugins.snapling.net/?lang=en-US#id=example.json) | `json` | Local | [Files](plugins/official/example.json/) |
| [Minify JSON](https://plugins.snapling.net/?lang=en-US#id=studio.json-minify) | `minify` | Local | [Files](plugins/official/studio.json-minify/) |
| [Character count](https://plugins.snapling.net/?lang=en-US#id=studio.character-count) | `count` | Local | [Files](plugins/official/studio.character-count/) |
| [Clean up spacing](https://plugins.snapling.net/?lang=en-US#id=studio.tidy-space) | `squeeze` | Local | [Files](plugins/official/studio.tidy-space/) |
| [Title to slug](https://plugins.snapling.net/?lang=en-US#id=example.slug) | `slug` | Local | [Files](plugins/official/example.slug/) |
| [URL encode](https://plugins.snapling.net/?lang=en-US#id=studio.url-encode) | `encode` | Local | [Files](plugins/official/studio.url-encode/) |
| [URL decode](https://plugins.snapling.net/?lang=en-US#id=studio.url-decode) | `decode` | Local | [Files](plugins/official/studio.url-decode/) |
| [New product label](https://plugins.snapling.net/?lang=en-US#id=shopdesk.new-product-title) | `xinpin` | Local | [Files](plugins/official/shopdesk.new-product-title/) |
| [Key points](https://plugins.snapling.net/?lang=en-US#id=studio.summary) | `summary` | Model | [Files](plugins/official/studio.summary/) |
| [Proofread text](https://plugins.snapling.net/?lang=en-US#id=studio.proofread) | `proofread` | Model | [Files](plugins/official/studio.proofread/) |
| [Polish Chinese](https://plugins.snapling.net/?lang=en-US#id=example.polish) | `polish` | Model | [Files](plugins/official/example.polish/) |

- Local tools process text without a key. JSON formatting can change key order and number representation. Character count uses Unicode code points.
- Model tools ask for confirmation each time. The configured provider receives your input and the displayed prompt. Charges may apply.
- LAN transfer starts only when you choose to share. Anyone on the subnet with the link can upload and download over unencrypted HTTP. Use a trusted network. Save incoming files before ending the session.

## Share a plugin

Give your agent the entire [authoring skill](skills/snapling-plugin/) and an input/output example, or edit a [sample manifest](skills/snapling-plugin/assets/). The limit is 32 KiB. Keep scripts, credentials and private data out of the file.

Use **Submit** in the catalog for a local preview, then [send a reviewed draft](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=submit.yml). You can also [prepare a pull request](CONTRIBUTING.md#contribute-a-plugin) with the offline CLI or [recommend the original URL](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=recommend.yml) if permission is unclear.

[Catalog JSON](catalog.json) · [Releases](https://github.com/JeffGuo7/Snapling-Plugins/releases) · [MIT](LICENSE). Community plugins retain their own license and credit.
