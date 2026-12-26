# 提交轻划插件

[English summary](#contribute-a-plugin) · [制作规范](skills/snapling-plugin/SKILL.md) · [社区目录](plugins/community/)

## 制作和测试

复制 [Skill 示例](skills/snapling-plugin/assets/) 为工作区里的 `my-tool.json`。选择独立 ID，例如 `mystudio.clean-text`，按需求更换名称、别名和处理方式。已有插件更新时保留 ID，递增三段版本号。

用 Python 3.10 或更新版在仓库根目录执行以下命令。只安装插件的用户无需安装 Python。

```sh
python skills/snapling-plugin/scripts/build.py my-tool.json -o mystudio.clean-text.snapling
python skills/snapling-plugin/scripts/build.py --check mystudio.clean-text.snapling
```

在轻划中导入成品，搜索一个别名并验证效果。文本工具写入可复测的 `example`。在线模型工具说明指令、发送范围与费用，只在获得用户同意后发起实际请求。宿主能力工具说明平台、操作入口和数据去向，使用无敏感信息的样例测试。

## 投稿内容

一个插件对应一个目录。以 `mystudio.clean-text` 为例，建议一次 PR 只提交一款插件。

```text
plugins/community/mystudio.clean-text/
  mystudio.clean-text.snapling
  README.md
  provenance.json
  LICENSE
```

- `README.md` 写明用途、作者、搜索词、操作示例、兼容版本、能力、数据去向和实测范围。更新时注明变化和新增权限。
- `LICENSE` 放原作者的许可文本、署名与必要声明。转载前确认许可允许再分发。作者直接投稿时也需明确自己的授权。
- `provenance.json` 记录以下信息。请把示例值换成真实资料。原创插件可使用个人仓库中该插件的永久链接，转载作品应指向原始发布页或对应版本源码。

```json
{
  "author": "原作者或团队名",
  "source": "https://example.org/path/to/original",
  "license": "MIT",
  "permission": "请填真实许可文件或公开授权的链接与说明"
}
```

只有推荐链接、来源不明或授权不清时，请先[开 Issue](https://github.com/JeffGuo7/Snapling-Plugins/issues/new)。请勿代填作者、冒充原创，或附带未经授权的文件、凭据、个人资料和有效的传输二维码。仅收录轻划支持的声明式插件，可执行文件、脚本、外部程序包和其他平台的插件包不在收录范围内。

## 生成索引并提交

```sh
python scripts/catalog.py --write
python scripts/catalog.py
```

把该目录与生成的 `catalog.json` 一起提交。索引由脚本生成，包含文件 SHA-256。每次修改文件都应递增版本。CI 会检查插件格式、样例、ID、名称和别名冲突、版本、来源字段与索引一致性。检查不会调用在线模型，也不会启动共享。

维护者审核来源、署名、再分发授权、提示词、行为说明和兼容性，确认后再合并。官方插件与 Skill 中对应的示例内容要保持字节一致。不要在社区插件 PR 中顺带修改 Skill、校验脚本或工作流。

## Contribute a plugin

Use the [authoring skill](skills/snapling-plugin) to create and test your manifest. Place the resulting `<id>.snapling`, a usage and privacy guide in `README.md`, the original `LICENSE` and `provenance.json` in `plugins/community/<id>/`. Include the real author, original HTTPS URL, license and redistribution permission. If permission is unclear, open an issue with the original link.

Run the two catalog commands above with Python 3.10 or newer. Commit the generated `catalog.json` and your plugin directory together. Keep the ID and increment the version for updates. Include test results and describe any changes to data access in the pull request.
