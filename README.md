# 轻划插件库

简体中文 · [English](README.en.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

[打开插件库](https://jeffguo7.github.io/Snapling-Plugins/?lang=zh-CN) · [轻划官网](https://jeffguo7.github.io/Snapling/zh/) · [主程序源码](https://github.com/JeffGuo7/Snapling) · [制作插件](skills/snapling-plugin/SKILL.md) · [投稿与推荐](CONTRIBUTING.md)

一个工具，一个 `.snapling` 文件。先看样例、运行方式和数据去向，再按需导入。用四种语言搜索名称、描述或作者，按 `/` 聚焦搜索框，按 Page Up、Page Down 翻页。分享详情时不会带上搜索词。

[![轻划插件库，按运行方式筛选，支持四语搜索和分页](previews/catalog-zh.png)](https://jeffguo7.github.io/Snapling-Plugins/?lang=zh-CN)

## 安装一个工具

1. 点名称查看详情，下载与轻划版本匹配的文件。网页会核对文件长度、SHA-256、ID 和版本。
2. 在 Windows 上双击文件。也可以按 **Alt + Q** 打开「插件」，按 **Ctrl + I** 多选，或直接拖入文件。
3. 核对用途和权限，确认导入。以后在搜索框输入名称或关键词，按回车运行。用 **Ctrl + D** 固定到首页。

多语言名称、批量导入和局域网传文件需要 Windows 版轻划 0.9.0+。使用 0.8.0 时，在文本插件详情底部点「下载 0.8.0 兼容版」。[11 个兼容文件](legacy/)保留相同操作和 ID，使用旧版图标和默认名称。同一工具只安装一份。

## 官方插件

| 详情与下载 | 关键词 | 运行方式 | 仓库 |
| --- | --- | --- | --- |
| [局域网传文件](https://jeffguo7.github.io/Snapling-Plugins/?lang=zh-CN#id=studio.lan-transfer) | `lan` | 局域网 | [说明与源文件](plugins/official/studio.lan-transfer/) |
| [JSON 美化](https://jeffguo7.github.io/Snapling-Plugins/?lang=zh-CN#id=example.json) | `json` | 本机 | [说明与源文件](plugins/official/example.json/) |
| [JSON 压缩](https://jeffguo7.github.io/Snapling-Plugins/?lang=zh-CN#id=studio.json-minify) | `minify` | 本机 | [说明与源文件](plugins/official/studio.json-minify/) |
| [字符统计](https://jeffguo7.github.io/Snapling-Plugins/?lang=zh-CN#id=studio.character-count) | `count` | 本机 | [说明与源文件](plugins/official/studio.character-count/) |
| [整理空格](https://jeffguo7.github.io/Snapling-Plugins/?lang=zh-CN#id=studio.tidy-space) | `squeeze` | 本机 | [说明与源文件](plugins/official/studio.tidy-space/) |
| [标题转短链名](https://jeffguo7.github.io/Snapling-Plugins/?lang=zh-CN#id=example.slug) | `slug` | 本机 | [说明与源文件](plugins/official/example.slug/) |
| [URL 编码](https://jeffguo7.github.io/Snapling-Plugins/?lang=zh-CN#id=studio.url-encode) | `encode` | 本机 | [说明与源文件](plugins/official/studio.url-encode/) |
| [URL 解码](https://jeffguo7.github.io/Snapling-Plugins/?lang=zh-CN#id=studio.url-decode) | `decode` | 本机 | [说明与源文件](plugins/official/studio.url-decode/) |
| [新品商品名](https://jeffguo7.github.io/Snapling-Plugins/?lang=zh-CN#id=shopdesk.new-product-title) | `xinpin` | 本机 | [说明与源文件](plugins/official/shopdesk.new-product-title/) |
| [提炼要点](https://jeffguo7.github.io/Snapling-Plugins/?lang=zh-CN#id=studio.summary) | `summary` | 模型 | [说明与源文件](plugins/official/studio.summary/) |
| [校对原文](https://jeffguo7.github.io/Snapling-Plugins/?lang=zh-CN#id=studio.proofread) | `proofread` | 模型 | [说明与源文件](plugins/official/studio.proofread/) |
| [中文润色](https://jeffguo7.github.io/Snapling-Plugins/?lang=zh-CN#id=example.polish) | `polish` | 模型 | [说明与源文件](plugins/official/example.polish/) |

- **本机**　按清单处理输入，无需 API 密钥。JSON 工具可能改变键顺序和数字写法，字符统计按 Unicode 码点计算。
- **模型**　每次执行前询问，确认后会把输入和指令发送给配置的服务商，可能计费。
- **局域网**　打开小窗后仍需点「开始共享」。同网段持有链接的人可以通过明文 HTTP 收发文件。仅用于可信网络，结束前另存接收的文件。

## 制作和发布

把 [snapling-plugin](skills/snapling-plugin/) 整个目录交给 Agent，说明输入、期望输出和一个例子。也可以自己编辑 [JSON 示例](skills/snapling-plugin/assets/)。文件上限 32 KiB，不包含可执行脚本或密钥。

- 在插件库「提交插件」中本地预览，检查后把草稿放进 [GitHub 投稿表单](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=submit.yml)。
- 用[命令行投稿工具](scripts/submit.py)生成目录、说明和索引，再提 Pull Request。详见[贡献指南](CONTRIBUTING.md)。
- 只有原作者的公开链接时，请[推荐作品](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=recommend.yml)。确认来源、格式和授权后再收录。

[机器可读目录](catalog.json) · [发布文件](https://github.com/JeffGuo7/Snapling-Plugins/releases) · [MIT 许可](LICENSE)。社区插件保留各自的作者、来源与许可。
