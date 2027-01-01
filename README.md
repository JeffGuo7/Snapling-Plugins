<p align="center"><img src="site/icons/swift.svg" width="72" alt="Snapling"></p>
<h1 align="center">轻划插件库</h1>
<p align="center"><strong>简体中文</strong> · <a href="README.en.md">English</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a></p>
<p align="center">在浏览器里试用本机工具，再到轻划插件商店安装需要的插件。</p>
<p align="center"><strong><a href="https://plugins.snapling.net/?lang=zh-CN">打开插件库</a></strong> · <a href="https://snapling.net/zh/">轻划官网</a> · <a href="https://github.com/JeffGuo7/Snapling">主程序源码</a> · <a href="skills/snapling-plugin/SKILL.md">制作插件</a> · <a href="CONTRIBUTING.md">投稿与推荐</a> · <a href="https://snapling.net/zh/#contact">联系作者</a></p>

[![轻划插件库，按名称搜索，按运行方式筛选，查看示例和下载插件](previews/catalog-zh.png)](https://plugins.snapling.net/?lang=zh-CN)

## 安装一个工具

按 <kbd>/</kbd> 聚焦搜索框，可用中、英、日、韩四种语言搜索名称、描述、别名或作者。用 <kbd>Page Up</kbd> 和 <kbd>Page Down</kbd> 翻页。分享插件详情时，链接不会带上搜索词。

1. 点名称查看详情，下载与轻划版本匹配的文件。网页会核对文件长度、SHA-256、ID 和版本。
2. 在 Windows 上双击文件。也可以按 **Alt + Q** 打开「插件」，按 **Ctrl + I** 多选，或直接拖入文件。
3. 核对用途和权限，确认导入。以后在搜索框输入名称或关键词，按回车运行。用 **Ctrl + D** 固定到首页。

先试再装。[JSON 美化](https://plugins.snapling.net/?lang=zh-CN#id=example.json)等 12 款本机工具支持直接改写示例，输入只在当前浏览器中处理。

使用 [轻划 0.19.0](https://snapling.net/zh/#start) 可安装全部 34 款插件。仍在使用 0.8 的用户可从 [旧版兼容列表](https://plugins.snapling.net/?lang=zh-CN#v=0.8) 下载 18 个[兼容文件](legacy/)。同一插件只安装一个版本。

按需先装对应插件。音频报告需要「媒体处理」，查重报告需要「订单检查」，编号另存需要「编号整理」。

界面提供中英日韩四语。0.14 用户可选 [0.14 兼容列表](https://plugins.snapling.net/?lang=zh-CN#v=0.14)，0.11 至 0.13 用户请选择「0.11–0.13」。

三端都可从商店安装。手动安装配音插件请将对应平台的 `.slc` 和 `.snapling` 放到同一文件夹，只导入 `.snapling`。

按 Alt + Q 打开「插件商店」，搜索后点「安装」或「更新」。确认用途和权限后即可打开，Ctrl + D 可固定到首页。

**新增 · 离线配音**　在内置商店搜索 `tts`。Kokoro 支持中英配音，ZipVoice 支持普通话声音克隆。仅使用本人或获授权的声音。[ZipVoice 预训练模型](https://huggingface.co/k2-fsa/ZipVoice) 仅限非商业用途（CC BY-NC）。

## 官方插件

| 详情与下载 | 关键词 | 运行方式 | 仓库 |
| --- | --- | --- | --- |
| [编号整理 · 0.19](https://plugins.snapling.net/?lang=zh-CN#id=example.codes) | `codetidy` | 组合操作 | [使用说明](plugins/official/example.codes/) |
| [媒体处理 · 0.19](https://plugins.snapling.net/?lang=zh-CN#id=example.media-lab) | `medialab` | 组合操作 | [使用说明](plugins/official/example.media-lab/) |
| [订单检查 · 0.19](https://plugins.snapling.net/?lang=zh-CN#id=example.order-check) | `ordercheck` | 组合操作 | [使用说明](plugins/official/example.order-check/) |
| [库存预警 · 0.19](https://plugins.snapling.net/?lang=zh-CN#id=example.stock-check) | `stockalert` | 组合操作 | [使用说明](plugins/official/example.stock-check/) |
| [本机报告 · 0.19](https://plugins.snapling.net/?lang=zh-CN#id=example.reports) | `reportkit` | 组合操作 | [使用说明](plugins/official/example.reports/) |
| [离线配音 · 0.15](https://plugins.snapling.net/?lang=zh-CN#id=studio.voiceover) | `tts` | 本机独立组件 | [声音包与授权说明](plugins/official/studio.voiceover/) |
| [文本差异对比](https://plugins.snapling.net/?lang=zh-CN#id=studio.text-diff) | `diff` | 本机 | [说明与源文件](plugins/official/studio.text-diff/) |
| [文件搜索 · 0.14](https://plugins.snapling.net/?lang=zh-CN#id=studio.file-search) | `找文件` | 本机 | [说明与源文件](plugins/official/studio.file-search/) |
| [截图回看 · 0.14](https://plugins.snapling.net/?lang=zh-CN#id=studio.recent-shots) | `历史截图` | 本机 | [说明与源文件](plugins/official/studio.recent-shots/) |
| [剪贴板暂存 · 0.14](https://plugins.snapling.net/?lang=zh-CN#id=studio.clip-shelf) | `文字暂存` | 本机 | [说明与源文件](plugins/official/studio.clip-shelf/) |
| [二维码生成](https://plugins.snapling.net/?lang=zh-CN#id=studio.qr-code) | `qr` | 本机 | [说明与源文件](plugins/official/studio.qr-code/) |
| [批量重命名](https://plugins.snapling.net/?lang=zh-CN#id=studio.batch-rename) | `batchrename` | 本机 | [说明与源文件](plugins/official/studio.batch-rename/) |
| [图片批量处理](https://plugins.snapling.net/?lang=zh-CN#id=studio.batch-images) | `图片压缩` | 本机 | [说明与源文件](plugins/official/studio.batch-images/) |
| [PDF 工具箱](https://plugins.snapling.net/?lang=zh-CN#id=studio.pdf-tools) | `pdf` | 本机 | [说明与源文件](plugins/official/studio.pdf-tools/) |
| [库存核对](https://plugins.snapling.net/?lang=zh-CN#id=shopdesk.inventory-check) | `SKU` | 本机表格 | [说明与源文件](plugins/official/shopdesk.inventory-check/) |
| [局域网传文件](https://plugins.snapling.net/?lang=zh-CN#id=studio.lan-transfer) | `lan` | 局域网 | [说明与源文件](plugins/official/studio.lan-transfer/) |
| [JSON 美化](https://plugins.snapling.net/?lang=zh-CN#id=example.json) | `json` | 本机 | [说明与源文件](plugins/official/example.json/) |
| [JSON 压缩](https://plugins.snapling.net/?lang=zh-CN#id=studio.json-minify) | `minify` | 本机 | [说明与源文件](plugins/official/studio.json-minify/) |
| [字符统计](https://plugins.snapling.net/?lang=zh-CN#id=studio.character-count) | `count` | 本机 | [说明与源文件](plugins/official/studio.character-count/) |
| [整理空格](https://plugins.snapling.net/?lang=zh-CN#id=studio.tidy-space) | `squeeze` | 本机 | [说明与源文件](plugins/official/studio.tidy-space/) |
| [清单分行](https://plugins.snapling.net/?lang=zh-CN#id=studio.list-lines) | `splitlist` | 本机 | [说明与源文件](plugins/official/studio.list-lines/) |
| [标题转文件名](https://plugins.snapling.net/?lang=zh-CN#id=studio.filename) | `filename` | 本机 | [说明与源文件](plugins/official/studio.filename/) |
| [数字转半角](https://plugins.snapling.net/?lang=zh-CN#id=studio.halfwidth-numbers) | `halfnum` | 本机 | [说明与源文件](plugins/official/studio.halfwidth-numbers/) |
| [HTML 文本转义](https://plugins.snapling.net/?lang=zh-CN#id=studio.html-escape) | `html` | 本机 | [说明与源文件](plugins/official/studio.html-escape/) |
| [标题转短链名](https://plugins.snapling.net/?lang=zh-CN#id=example.slug) | `slug` | 本机 | [说明与源文件](plugins/official/example.slug/) |
| [URL 编码](https://plugins.snapling.net/?lang=zh-CN#id=studio.url-encode) | `encode` | 本机 | [说明与源文件](plugins/official/studio.url-encode/) |
| [URL 解码](https://plugins.snapling.net/?lang=zh-CN#id=studio.url-decode) | `decode` | 本机 | [说明与源文件](plugins/official/studio.url-decode/) |
| [新品商品名](https://plugins.snapling.net/?lang=zh-CN#id=shopdesk.new-product-title) | `xinpin` | 本机 | [说明与源文件](plugins/official/shopdesk.new-product-title/) |
| [聊天提待办](https://plugins.snapling.net/?lang=zh-CN#id=studio.action-items) | `todo` | 模型 | [说明与源文件](plugins/official/studio.action-items/) |
| [工作记录转周报](https://plugins.snapling.net/?lang=zh-CN#id=studio.work-report) | `weekly` | 模型 | [说明与源文件](plugins/official/studio.work-report/) |
| [代码命名助手](https://plugins.snapling.net/?lang=zh-CN#id=studio.code-names) | `naming` | 模型 | [说明与源文件](plugins/official/studio.code-names/) |
| [提炼要点](https://plugins.snapling.net/?lang=zh-CN#id=studio.summary) | `summary` | 模型 | [说明与源文件](plugins/official/studio.summary/) |
| [校对原文](https://plugins.snapling.net/?lang=zh-CN#id=studio.proofread) | `proofread` | 模型 | [说明与源文件](plugins/official/studio.proofread/) |
| [中文润色](https://plugins.snapling.net/?lang=zh-CN#id=example.polish) | `polish` | 模型 | [说明与源文件](plugins/official/example.polish/) |

- **本机**　按清单处理输入，无需 API 密钥。JSON 工具可能改变键顺序和数字写法，字符统计按 Unicode 码点计算。
- **模型**　每次执行前询问，确认后会把输入和指令发送给配置的服务商，可能计费。
- **局域网**　打开小窗后仍需点「开始共享」。同网段持有链接的人可以通过明文 HTTP 收发文件。仅用于可信网络，结束前另存接收的文件。

## 制作和发布

把 [snapling-plugin](skills/snapling-plugin/) 整个目录交给 Agent，说明输入、期望输出和一个例子。也可以自己编辑 [JSON 示例](skills/snapling-plugin/assets/)。文件上限 32 KiB，不包含可执行脚本或密钥。

- 在插件库「提交插件」中本地预览，检查后把草稿放进 [GitHub 投稿表单](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=submit.yml)。
- 用[命令行投稿工具](scripts/submit.py)生成目录、说明和索引，再提 Pull Request。详见[贡献指南](CONTRIBUTING.md)。
- 只有原作者的公开链接时，请[推荐作品](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=recommend.yml)。确认来源、格式和授权后再收录。

[机器可读目录](catalog.json) · [发布文件](https://github.com/JeffGuo7/Snapling-Plugins/releases) · [MIT 许可](LICENSE)。社区插件保留各自的作者、来源与许可。

## 联系与反馈

- **<a href="mailto:guojeff7@gmail.com">guojeff7@gmail.com</a>**　有使用疑问、合作想法或需要私下沟通的内容，欢迎写信给我。
- **[反馈插件问题](https://github.com/JeffGuo7/Snapling-Plugins/issues/new)**　请附上插件名称、轻划版本和复现步骤。

GitHub 上的反馈会公开。请先移除 API 密钥、个人信息和截图中的敏感内容。
