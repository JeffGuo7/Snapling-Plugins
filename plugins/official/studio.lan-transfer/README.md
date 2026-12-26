# 局域网传文件 · LAN transfer

[下载插件](https://jeffguo7.github.io/Snapling-Plugins/plugins/official/studio.lan-transfer/studio.lan-transfer.snapling) · `studio.lan-transfer` · 搜索 `lan`、`传文件` 或 `局域网快传`

需要 Windows 版轻划 0.9.0 或更高版本。**公开版 0.8.0 不支持此插件。** 插件声明调用主程序的传输功能，单独下载它不会给旧版增加网络能力。回退到 0.8.0 前请先移除此插件。

1. 电脑和另一台设备连上同一个可信局域网。在轻划里搜 `lan`，回车打开桌面小窗。
2. 确认网卡，点「开始共享」。用手机扫码，或在另一台设备的浏览器打开共享链接。访客无需安装轻划。
3. 在电脑上拖入文件或点「选择文件」发送，手机端点「下载」。手机上传后，在电脑上点「另存为」，选择未被占用的新路径。
4. 确认已保存需要的文件，再结束共享。会话最长 30 分钟，结束后链接失效并清除临时文件。

单个文件最大 512 MiB，总量上限 1 GiB。传输使用明文 HTTP，同网段持有链接的人都能上传和下载。不要公开二维码或传输敏感内容。无法连接时请确认网段相同，并检查路由器的设备隔离设置。

窗口可以最小化。再次搜 `lan` 会回到同一窗口。下图使用演示数据，请扫描自己电脑生成的二维码。

<img src="../../../previews/lan-start.png" width="380" alt="打开后尚未开始共享"> <img src="../../../previews/lan-transfer.png" width="380" alt="传文件小窗与双向传输列表">

## Snapling 0.9.0+

LAN transfer · Share files with a phone or computer on the same local network.

LAN ファイル転送 · 同じネットワークのスマホやパソコンとファイルを送受信します。

LAN 파일 전송 · 같은 네트워크의 휴대폰이나 컴퓨터와 파일을 주고받습니다.

Windows · Share only on a trusted network. Anyone with the link can transfer files over unencrypted HTTP. Links expire after 30 minutes. Save received files before stopping.
