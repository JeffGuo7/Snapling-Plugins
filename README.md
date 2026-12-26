# 轻划插件

**简体中文** · [English](README.en.md) · [轻划主程序](https://github.com/JeffGuo7/Snapling) · [制作 Skill](skills/snapling-plugin) · [投稿](CONTRIBUTING.md)

从这里挑选单文件插件，或把制作 Skill 交给你的 Agent，做一个自己的工具。

## 下载与安装

下载所选的 `.snapling` 文件，双击导入。也可以按 **Alt + Q** 打开轻划，点「插件」→「导入插件」。核对名称、ID、版本和数据去向，确认后直接搜索使用。若浏览器显示了文件内容，请右键下载链接，选择「链接另存为」，保留 `.snapling` 后缀。

| 插件与说明 | 搜索词 | 运行方式 | 文件 |
| --- | --- | --- | --- |
| [局域网传文件](plugins/official/studio.lan-transfer/) | `lan` | Windows 小窗开启共享，另一台设备扫码 | [下载](https://github.com/JeffGuo7/Snapling-Plugins/raw/refs/heads/main/plugins/official/studio.lan-transfer/studio.lan-transfer.snapling) |
| [JSON 美化](plugins/official/example.json/) | `json` | 本机整理缩进 | [下载](https://github.com/JeffGuo7/Snapling-Plugins/raw/refs/heads/main/plugins/official/example.json/example.json.snapling) |
| [标题转短链名](plugins/official/example.slug/) | `slug` | 本机把英文标题转为短链名 | [下载](https://github.com/JeffGuo7/Snapling-Plugins/raw/refs/heads/main/plugins/official/example.slug/example.slug.snapling) |
| [新品商品名](plugins/official/shopdesk.new-product-title/) | `xinpin` | 本机统一格式，添加新品前缀 | [下载](https://github.com/JeffGuo7/Snapling-Plugins/raw/refs/heads/main/plugins/official/shopdesk.new-product-title/shopdesk.new-product-title.snapling) |
| [中文润色](plugins/official/example.polish/) | `rs` | 每次确认后发送给已配置的在线模型，可能计费 | [下载](https://github.com/JeffGuo7/Snapling-Plugins/raw/refs/heads/main/plugins/official/example.polish/example.polish.snapling) |

**兼容性**　公开的 Windows 版轻划 0.8.0 可使用四个文本插件。局域网传文件需要主程序支持 `lan-transfer`，0.8.0 不支持该能力。文件版本、来源、兼容性和 SHA-256 见[完整索引](catalog.json)。

## 局域网传文件

在电脑搜 `lan` 打开小窗，点「开始共享」。另一台设备连接同一可信局域网，用浏览器扫码或打开链接即可收发，无需安装轻划。文件以明文 HTTP 传输，持有链接的同网段设备均可上传和下载。请在结束共享前保存需要的文件。

<p align="center"><img src="previews/lan-transfer.png" width="440" alt="局域网传文件桌面小窗示例"></p>

图片仅作演示，请使用自己小窗里生成的二维码。

## 制作与收录

把 [skills/snapling-plugin](skills/snapling-plugin) 整个目录交给 Agent，或直接让它阅读 [SKILL.md](skills/snapling-plugin/SKILL.md)。例如，你可以这样说

> 用 $snapling-plugin 做一个「工单标题」插件，把多余空格合并、英文转为大写，再加上 [QA] 和一个空格。只在本机运行。请给我可导入的文件和测试结果。

自制或获授权的作品可以提交到[社区插件目录](plugins/community/)。只有原始链接时可以先[推荐插件](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=recommend.yml)。详见[贡献指南](CONTRIBUTING.md)。

仓库自有内容使用 [MIT 许可](LICENSE)。第三方插件保留各自署名、来源和许可证。
