# Snapling プラグイン

[简体中文](README.md) · [English](README.en.md) · 日本語 · [한국어](README.ko.md)

[プラグイン一覧](https://jeffguo7.github.io/Snapling-Plugins/?lang=ja-JP) · [公式サイト](https://jeffguo7.github.io/Snapling/ja/) · [本体のソースコード](https://github.com/JeffGuo7/Snapling) · [作成用スキル](skills/snapling-plugin/) · [投稿方法](CONTRIBUTING.md)

1. 一覧でプラグイン名をクリックし、処理内容とデータの送信先を確認します。ダウンロード時にサイズと SHA-256 を照合します。
2. Windows で `.snapling` ファイルをダブルクリックし、内容を確認して追加します。0.9.0 以降ではプラグイン画面にドラッグするか、Ctrl + I で複数のファイルを選択できます。
3. Alt + Q で検索し、Enter で実行します。プラグイン画面で Ctrl + D を押すとホームに固定できます。

多言語表示と LAN 転送には Windows 版 0.9.0 以降が必要です。0.8.0 をお使いの場合は、テキストプラグインの詳細から互換版を選択してください。

| 詳細とダウンロード | 検索語 | 処理 | ソース |
| --- | --- | --- | --- |
| [LAN ファイル転送](https://jeffguo7.github.io/Snapling-Plugins/?lang=ja-JP#id=studio.lan-transfer) | `lan` | LAN | [Files](plugins/official/studio.lan-transfer/) |
| [JSON 整形](https://jeffguo7.github.io/Snapling-Plugins/?lang=ja-JP#id=example.json) | `json` | Local | [Files](plugins/official/example.json/) |
| [JSON 圧縮](https://jeffguo7.github.io/Snapling-Plugins/?lang=ja-JP#id=studio.json-minify) | `minify` | Local | [Files](plugins/official/studio.json-minify/) |
| [文字数カウント](https://jeffguo7.github.io/Snapling-Plugins/?lang=ja-JP#id=studio.character-count) | `count` | Local | [Files](plugins/official/studio.character-count/) |
| [空白を整理](https://jeffguo7.github.io/Snapling-Plugins/?lang=ja-JP#id=studio.tidy-space) | `squeeze` | Local | [Files](plugins/official/studio.tidy-space/) |
| [スラッグ作成](https://jeffguo7.github.io/Snapling-Plugins/?lang=ja-JP#id=example.slug) | `slug` | Local | [Files](plugins/official/example.slug/) |
| [URL エンコード](https://jeffguo7.github.io/Snapling-Plugins/?lang=ja-JP#id=studio.url-encode) | `encode` | Local | [Files](plugins/official/studio.url-encode/) |
| [URL デコード](https://jeffguo7.github.io/Snapling-Plugins/?lang=ja-JP#id=studio.url-decode) | `decode` | Local | [Files](plugins/official/studio.url-decode/) |
| [新商品ラベル](https://jeffguo7.github.io/Snapling-Plugins/?lang=ja-JP#id=shopdesk.new-product-title) | `xinpin` | Local | [Files](plugins/official/shopdesk.new-product-title/) |
| [要点を抽出](https://jeffguo7.github.io/Snapling-Plugins/?lang=ja-JP#id=studio.summary) | `summary` | Model | [Files](plugins/official/studio.summary/) |
| [原文を校正](https://jeffguo7.github.io/Snapling-Plugins/?lang=ja-JP#id=studio.proofread) | `proofread` | Model | [Files](plugins/official/studio.proofread/) |
| [中国語の推敲](https://jeffguo7.github.io/Snapling-Plugins/?lang=ja-JP#id=example.polish) | `polish` | Model | [Files](plugins/official/example.polish/) |

**Local** は端末内で処理します。**Model** は毎回確認後、設定したサービスに入力と指示を送ります。料金が発生する場合があります。**LAN** は共有開始後、同一サブネットでリンクを知る人がファイルを送受信できます。暗号化されない HTTP のため、信頼できるネットワークでのみご利用ください。共有終了前に必要なファイルを保存してください。

投稿画面ではファイルを端末内でプレビューします。内容を確認してから[公開フォーム](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=submit.yml)に貼り付けてください。再配布の許可が不明な場合は[原作者のリンク](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=recommend.yml)のみご紹介ください。

[MIT](LICENSE) · コミュニティ作品には各作者のライセンスが適用されます。
