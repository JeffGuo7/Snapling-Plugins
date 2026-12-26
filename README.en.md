# Snapling Plugins

[简体中文](README.md) · **English** · [Snapling](https://github.com/JeffGuo7/Snapling) · [Authoring skill](skills/snapling-plugin) · [Contribute](CONTRIBUTING.md)

Pick a single-file plugin or give the authoring skill to your agent to build one.

## Download and install

Download a `.snapling` file and double-click it. Alternatively, press **Alt + Q** in Snapling and choose **插件 → 导入插件**. Check the ID, version and data access before confirming. Search for the keyword below to run the plugin. If your browser displays the file as text, use **Save link as** and keep the `.snapling` extension.

| Plugin and guide | Keyword | Behavior | File |
| --- | --- | --- | --- |
| [LAN transfer](plugins/official/studio.lan-transfer/) | `lan` | Start sharing in a native Windows window and scan the QR code on another device | [Download](https://github.com/JeffGuo7/Snapling-Plugins/raw/refs/heads/main/plugins/official/studio.lan-transfer/studio.lan-transfer.snapling) |
| [Pretty-print JSON](plugins/official/example.json/) | `json` | Format JSON locally | [Download](https://github.com/JeffGuo7/Snapling-Plugins/raw/refs/heads/main/plugins/official/example.json/example.json.snapling) |
| [Title to slug](plugins/official/example.slug/) | `slug` | Lowercase titles and join words locally | [Download](https://github.com/JeffGuo7/Snapling-Plugins/raw/refs/heads/main/plugins/official/example.slug/example.slug.snapling) |
| [Product title](plugins/official/shopdesk.new-product-title/) | `xinpin` | Format product titles locally | [Download](https://github.com/JeffGuo7/Snapling-Plugins/raw/refs/heads/main/plugins/official/shopdesk.new-product-title/shopdesk.new-product-title.snapling) |
| [Polish Chinese text](plugins/official/example.polish/) | `rs` | Send text to your configured online model after confirmation each time. Charges may apply. | [Download](https://github.com/JeffGuo7/Snapling-Plugins/raw/refs/heads/main/plugins/official/example.polish/example.polish.snapling) |

**Compatibility**　Snapling 0.8.0 for Windows supports the four text plugins. LAN transfer requires a Windows build with the `lan-transfer` capability, which the public 0.8.0 release lacks. See the [catalog](catalog.json) for versions, sources, host requirements and SHA-256 checksums.

## LAN transfer

Search for `lan` on the PC and choose **开始共享**. Connect another device to the same trusted network and scan the QR code or open the link in a browser. Guests need no app. Anyone on the same subnet with the link can upload and download files over unencrypted HTTP. Save the files you need before ending the session.

<p align="center"><img src="previews/lan-transfer.png" width="440" alt="Example Snapling LAN transfer window"></p>

This screenshot is an example. Scan the code generated on your own PC.

## Build and contribute

Give your agent the entire [skills/snapling-plugin](skills/snapling-plugin) directory, including [SKILL.md](skills/snapling-plugin/SKILL.md), the validator and examples. Try this request

> Use $snapling-plugin to make an offline ticket title tool. Collapse whitespace, uppercase the text and prepend [QA] followed by a space. Return a tested .snapling file.

Read the [contribution guide](CONTRIBUTING.md) to submit a plugin you own or have permission to distribute. You can also [suggest an existing plugin](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=recommend.yml) by sharing its original URL.

The project's own materials use the [MIT license](LICENSE). Third-party plugins retain their original licenses and attribution.
