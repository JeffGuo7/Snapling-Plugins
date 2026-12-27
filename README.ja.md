# Snapling プラグイン

[简体中文](README.md) · [English](README.en.md) · 日本語 · [한국어](README.ko.md)

[プラグイン一覧](https://plugins.snapling.net/?lang=ja-JP) · [公式サイト](https://snapling.net/ja/) · [本体のソースコード](https://github.com/JeffGuo7/Snapling) · [作成用スキル](skills/snapling-plugin/) · [投稿方法](CONTRIBUTING.md)

1. 一覧でプラグイン名をクリックし、処理内容とデータの送信先を確認します。ダウンロード時にサイズと SHA-256 を照合します。
2. Windows で `.snapling` ファイルをダブルクリックし、内容を確認して追加します。0.9.0 以降ではプラグイン画面にドラッグするか、Ctrl + I で複数のファイルを選択できます。
3. Alt + Q で検索し、Enter で実行します。プラグイン画面で Ctrl + D を押すとホームに固定できます。

[JSON 整形](https://plugins.snapling.net/?lang=ja-JP#id=example.json) など、8 種類のローカルツールはインストール前に試せます。サンプルを書き換えると、その場で結果を確認できます。入力内容はブラウザー内だけで処理されます。

[Windows 版 Snapling 0.9.0](https://snapling.net/ja/#start) は標準一覧の 12 種類すべてに対応し、表示言語の切り替え、一括インポート、LAN 転送が利用できます。0.8 をお使いの方は [旧版対応一覧](https://plugins.snapling.net/?lang=ja-JP#v=0.8) から 11 種類のテキストツールをダウンロードできます。同じプラグインはどちらか一方だけをインストールしてください。

| 詳細とダウンロード | 検索語 | 処理 | ソース |
| --- | --- | --- | --- |
| [LAN ファイル転送](https://plugins.snapling.net/?lang=ja-JP#id=studio.lan-transfer) | `lan` | LAN | [Files](plugins/official/studio.lan-transfer/) |
| [JSON 整形](https://plugins.snapling.net/?lang=ja-JP#id=example.json) | `json` | Local | [Files](plugins/official/example.json/) |
| [JSON 圧縮](https://plugins.snapling.net/?lang=ja-JP#id=studio.json-minify) | `minify` | Local | [Files](plugins/official/studio.json-minify/) |
| [文字数カウント](https://plugins.snapling.net/?lang=ja-JP#id=studio.character-count) | `count` | Local | [Files](plugins/official/studio.character-count/) |
| [空白を整理](https://plugins.snapling.net/?lang=ja-JP#id=studio.tidy-space) | `squeeze` | Local | [Files](plugins/official/studio.tidy-space/) |
| [スラッグ作成](https://plugins.snapling.net/?lang=ja-JP#id=example.slug) | `slug` | Local | [Files](plugins/official/example.slug/) |
| [URL エンコード](https://plugins.snapling.net/?lang=ja-JP#id=studio.url-encode) | `encode` | Local | [Files](plugins/official/studio.url-encode/) |
| [URL デコード](https://plugins.snapling.net/?lang=ja-JP#id=studio.url-decode) | `decode` | Local | [Files](plugins/official/studio.url-decode/) |
| [新商品ラベル](https://plugins.snapling.net/?lang=ja-JP#id=shopdesk.new-product-title) | `xinpin` | Local | [Files](plugins/official/shopdesk.new-product-title/) |
| [要点を抽出](https://plugins.snapling.net/?lang=ja-JP#id=studio.summary) | `summary` | Model | [Files](plugins/official/studio.summary/) |
| [原文を校正](https://plugins.snapling.net/?lang=ja-JP#id=studio.proofread) | `proofread` | Model | [Files](plugins/official/studio.proofread/) |
| [中国語の推敲](https://plugins.snapling.net/?lang=ja-JP#id=example.polish) | `polish` | Model | [Files](plugins/official/example.polish/) |

**Local** は端末内で処理します。**Model** は毎回確認後、設定したサービスに入力と指示を送ります。料金が発生する場合があります。**LAN** は共有開始後、同一サブネットでリンクを知る人がファイルを送受信できます。暗号化されない HTTP のため、信頼できるネットワークでのみご利用ください。共有終了前に必要なファイルを保存してください。

投稿画面ではファイルを端末内でプレビューします。内容を確認してから[公開フォーム](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=submit.yml)に貼り付けてください。再配布の許可が不明な場合は[原作者のリンク](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=recommend.yml)のみご紹介ください。

[MIT](LICENSE) · コミュニティ作品には各作者のライセンスが適用されます。
