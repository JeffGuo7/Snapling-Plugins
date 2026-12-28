# 让其他人用上你的轻划插件

[English](#contribute-a-plugin) · [制作规范](skills/snapling-plugin/SKILL.md) · [插件库](https://plugins.snapling.net/) · [社区目录](plugins/community/)

| 你手里的内容 | 合适的入口 | 会发生什么 |
| --- | --- | --- |
| 作者网站或公开仓库链接 | [推荐作品](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=recommend.yml) | 发布推荐，由维护者核实来源和许可 |
| 有权分发的成品 | 插件库 → 提交插件 → 选择文件 | 本地生成预览，检查后复制到[投稿表单](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=submit.yml) |
| 已经准备好仓库目录 | Fork 后通过 GitHub 网页上传或 Git 推送 | 提交 Pull Request，检查索引并接受评审 |
| 想自动生成目录和说明 | [scripts/submit.py](scripts/submit.py) | 先预览，加 `--write` 生成文件，审阅后提 Pull Request |

网页不会自动上传选中的文件。GitHub Issue 和 Pull Request 公开可见，请先移除个人数据、API 密钥、内网地址和真实共享链接。没有明确再分发许可时，只推荐原链接。请勿转载其他平台的插件包。

## 1. 准备成品

把 [Skill 目录](skills/snapling-plugin/) 交给 Agent，或复制一份[示例](skills/snapling-plugin/assets/)到本地工作区。用自己的 ID、名称、描述和别名，保留可复测的输入与输出。使用 Python 3.10+，无需安装库。

```sh
python skills/snapling-plugin/scripts/build.py my-tool.json -o mystudio.clean-text.snapling
python skills/snapling-plugin/scripts/build.py --check mystudio.clean-text.snapling
```

`steps` 必须带 `example`。`prompt` 插件应写清发给服务商的内容及可能的费用。`capability` 仅接受 `lan-transfer`（0.9.0+）、`inventory-check`（0.10.0+）和[五种本机窗口](skills/snapling-plugin/SKILL.md)（0.11.0+）。清单只能打开固定的系统窗口，不能指定文件、参数或请求路径。文件不超过 32 KiB，不得包含可执行脚本。支持 0.9.0+ 时可在 `locales` 里添加四语名称和描述。缺少的语言使用顶层字段。

## 2. 生成社区目录

从自己的 Fork 新建分支，在仓库根目录执行。以下示例的作者、来源、许可、原始许可文件和测试结果都要按事实替换。请使用公开、稳定、不含登录信息或查询参数的 HTTPS 来源地址。

```sh
python scripts/submit.py mystudio.clean-text.snapling --author "Your Name" --source "https://example.org/my-tool/v1" --license "MIT" --license-file ./my-tool-LICENSE --permission "Original author, released under MIT" --tested "Windows 11, Snapling 0.9.0, example verified"
```

默认仅预览。确认无误后在同一命令末尾加 `--write`。传入 `--readme ./usage.md` 可使用自己的说明。工具不运行 Git、不上传内容，也不会替换已存在的插件。

手工整理或从网页上传时，提交以下四个文件以及生成的 `catalog.json`。无法运行 Python 时，可改用投稿表单，请维护者生成索引。

```text
plugins/community/mystudio.clean-text/
  mystudio.clean-text.snapling
  README.md
  LICENSE
  provenance.json
```

- README 说明如何搜索和运行、兼容版本、数据去向、可能的费用和实际测试范围。
- LICENSE 保留原始署名和完整许可文本。仓库的 MIT 许可不会覆盖第三方许可。
- provenance.json 使用真实来源和授权信息。不要把示例占位内容提交上来。

```json
{
  "author": "Your Name",
  "source": "https://example.org/my-tool/v1",
  "license": "MIT",
  "permission": "Original author, released under MIT"
}
```

## 3. 校验和提交

```sh
python scripts/catalog.py --write
python scripts/catalog.py
python scripts/test_catalog.py
node --test scripts/site.test.mjs
```

`--write` 更新索引，并从官方文本清单生成 0.8.0 兼容文件。社区投稿无需修改这些兼容文件。每次修改插件必须保留原 ID、递增三段版本号。改动已收录的插件时在原目录编辑，说明变更及权限差异。为防止未经许可的更名，来源或作者变化应附证据。

在自己的 Fork 检查 `git diff` 和 `git status`，只提交目标目录与生成的索引。提交到主仓库的 `main` 分支需要创建 Pull Request。CI 检查命名冲突、示例、来源字段、版本、索引、校验值和浏览器操作。维护者另行核实作者授权、指令和数据使用方式。合并后才会出现在网页。

维护者可用 `python -m http.server 8080 --bind 127.0.0.1` 预览静态站点。安装 Playwright 和 Chromium 后，运行 `python scripts/browser_test.py` 测试四语界面、浅色与深色、手机布局、下载及投稿预览。测试不调用模型，不向 GitHub 提交内容。

## Contribute a plugin

1. Use the [authoring skill](skills/snapling-plugin/) and its examples to build a UTF-8 manifest up to 32 KiB. Include a reproducible example for local steps. Explain any provider calls, charges or LAN access. Host capabilities include `lan-transfer` (0.9.0+), `inventory-check` (0.10.0+) and five local windows (0.11.0+). None accepts paths or parameters. Localized names and descriptions are optional for community plugins.
2. If redistribution is unclear, [recommend the original link](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=recommend.yml) only. With permission, use the catalog’s local preview and [submit a reviewed draft](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=submit.yml). Issues are public. Remove private data first.
3. For a pull request, fork this repository. Run the `submit.py` example above with your own values. The CLI checks and previews locally. Add `--write` to create the manifest, guide, original license and provenance in `plugins/community/<id>/` and update `catalog.json`. Use `--readme` to supply your own guide. You can also prepare these files manually.
4. Run the validation commands above. Commit the plugin directory and generated index. Open a pull request with your tests and data handling notes. For updates edit the existing directory, keep the ID and increment the version. Automated checks and maintainer review precede publication.
