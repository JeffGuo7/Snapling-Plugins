# 轻划插件库网站

[轻划 0.9.0 插件](https://plugins.snapling.net/?lang=zh-CN) · [旧版 0.8](https://plugins.snapling.net/?lang=zh-CN#v=0.8) · [试用 JSON 美化](https://plugins.snapling.net/?lang=zh-CN#id=example.json) · [贡献插件](../CONTRIBUTING.md)

从仓库根目录启动本地服务器，访问 [本地插件库](http://127.0.0.1:8040/)。直接打开 HTML 文件会影响目录读取和文件校验。

```sh
python -I -m http.server 8040 --bind 127.0.0.1
```

## 页面与数据

- 默认显示 [Windows 正式版](https://snapling.net/zh/#start)的插件。发布客户端时，核对[官网发布信息](https://snapling.net/release.json)，同步更新 [release](strings.mjs)、入口的中文默认文字和四语介绍。兼容性按插件的最低版本判断。旧链接中的 <code>#v=0.8</code> 仍指向兼容列表。

- [入口](../index.html)和[样式](catalog.css)支持明暗主题与小屏。使用[四语词条](strings.mjs)时，各语言的占位符要一致。语言选择取自链接、本地偏好或浏览器语言。
- [交互](catalog.mjs)将筛选和翻页状态存入网址片段。切换版本时，卡片和详情都使用对应的文件、大小和摘要。复制详情链接仅保留语言、插件 ID 和兼容版本。手动复制整个地址栏可能带上搜索词。
- [目录校验](model.mjs)先检查[索引](../catalog.json)，下载前再核对文件长度、SHA-256、插件 ID、版本和格式。索引与文件同源，匹配摘要并不能证明作者身份。用户仍需确认来源和权限。
- [本机试用](examples.mjs)仅对列入名单且示例结果匹配的官方文字工具开放。在浏览器内使用预定义函数，输入不离开设备。网页不执行下载的插件，不调用在线模型，也不会开启局域网共享。JSON 演示受浏览器数字精度限制。
- 投稿草稿仅在本地预览。公开提交前，贡献者自行检查内容并在 GitHub 上确认发布。完整的清单检查由仓库脚本和持续集成执行。

## 测试和发布

在仓库根目录运行以下命令。最后一项在临时本地服务上执行，需先安装 Playwright 和 Chromium，步骤见[工作流](../.github/workflows/catalog.yml)。

```sh
python -I scripts/catalog.py
python -I scripts/test_catalog.py
node --test scripts/site.test.mjs
python -I scripts/browser_test.py
```

GitHub Pages 发布 main 分支的根目录，保留仓库根目录的 `CNAME` 与 `.nojekyll`。更新网站后核对四语入口、两版下载和详情分享链接。不要把密钥、投稿人的私有文件或本地测试输出提交到仓库。

山湖插画和 Manrope 字体子集来自[轻划官网](https://github.com/JeffGuo7/Snapling/tree/main/website/assets)。[插画来源](assets/railway.webp.json)和[字体许可](assets/OFL-en.txt)随资源一同保存。

## English

Serve the repository root on loopback and open the local URL above. Run the catalog, Node and browser tests before publishing. GitHub Pages serves the root of `main` at [plugins.snapling.net](https://plugins.snapling.net/?lang=en-US). Keep `CNAME`, `.nojekyll` and the font license in place. Local demos use built-in browser functions, validate the published examples and never run code from a plugin file. The detail link excludes demo inputs and search terms.
