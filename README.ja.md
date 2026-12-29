<p align="center"><img src="site/icons/swift.svg" width="72" alt="Snapling"></p>
<h1 align="center">Snapling プラグイン</h1>
<p align="center"><a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <strong>日本語</strong> · <a href="README.ko.md">한국어</a></p>
<p align="center">ローカルツールをブラウザーで試して、使いたいものだけ <code>.snapling</code> ファイルで追加できます。</p>
<p align="center"><strong><a href="https://plugins.snapling.net/?lang=ja-JP">プラグインを探す</a></strong> · <a href="https://snapling.net/ja/">公式サイト</a> · <a href="https://github.com/JeffGuo7/Snapling">本体のソースコード</a> · <a href="skills/snapling-plugin/SKILL.md">作成用スキル</a> · <a href="CONTRIBUTING.md">投稿方法</a> · <a href="https://snapling.net/ja/#contact">お問い合わせ</a></p>

[![プラグイン一覧の検索、絞り込み、プレビューとダウンロード](previews/catalog-ja.png)](https://plugins.snapling.net/?lang=ja-JP)

## インストール

<kbd>/</kbd> キーで検索欄に移動します。名前、説明、別名、作者を 4 言語で検索でき、<kbd>Page Up</kbd> と <kbd>Page Down</kbd> でページを切り替えられます。共有リンクに検索語は含まれません。

1. 一覧でプラグイン名をクリックし、処理内容とデータの送信先を確認します。ダウンロード時にサイズと SHA-256 を照合します。
2. Windows で `.snapling` ファイルをダブルクリックし、内容を確認して追加します。0.9.0 以降ではプラグイン画面にドラッグするか、Ctrl + I で複数のファイルを選択できます。
3. Alt + Q で検索し、Enter で実行します。プラグイン画面で Ctrl + D を押すとホームに固定できます。

[JSON 整形](https://plugins.snapling.net/?lang=ja-JP#id=example.json) など、12 種類のローカルツールはインストール前に試せます。サンプルを書き換えると、その場で結果を確認できます。入力内容はブラウザー内だけで処理されます。

[Windows 版 Snapling 0.14.0](https://snapling.net/ja/#start) は標準一覧の 28 種類すべてに対応し、表示言語の切り替え、一括インポート、LAN 転送が利用できます。0.8 をお使いの方は [旧版対応一覧](https://plugins.snapling.net/?lang=ja-JP#v=0.8) から 18 種類のテキストツールをダウンロードできます。同じプラグインはどちらか一方だけをインストールしてください。

0.14.0 にファイル検索、最近のスクリーンショット、クリップ一時保存を追加しました。旧版では「0.11–0.13」を選ぶと対応プラグインを表示できます。

Mac と Linux のプレビュー版も同じプラグインファイルを使います。ストアから追加するか、管理画面で Ctrl + I を押してください。

Alt + Q で「ストア」を開き、検索してインストールまたは更新します。権限を確認したらすぐに開けます。Ctrl + D でホームに固定できます。

**0.10.0 からの新機能・在庫照合**。`SKU` を検索してサンプルを試すか、2つの表をドロップします。品番別に数量を照合し、差分を出力できます。端末内で処理し、API キーは不要です。

## 公式プラグイン

| 詳細とダウンロード | 検索語 | 処理 | ソース |
| --- | --- | --- | --- |
| [テキスト比較](https://plugins.snapling.net/?lang=ja-JP#id=studio.text-diff) | `diff` | ローカル | [ファイル](plugins/official/studio.text-diff/) |
| [ファイル検索 · 0.14](https://plugins.snapling.net/?lang=ja-JP#id=studio.file-search) | `ファイル探し` | ローカル | [ファイル](plugins/official/studio.file-search/) |
| [最近のスクリーンショット · 0.14](https://plugins.snapling.net/?lang=ja-JP#id=studio.recent-shots) | `スクショ履歴` | ローカル | [ファイル](plugins/official/studio.recent-shots/) |
| [クリップ一時保存 · 0.14](https://plugins.snapling.net/?lang=ja-JP#id=studio.clip-shelf) | `テキスト一時保存` | ローカル | [ファイル](plugins/official/studio.clip-shelf/) |
| [QR コード作成](https://plugins.snapling.net/?lang=ja-JP#id=studio.qr-code) | `qr` | ローカル | [ファイル](plugins/official/studio.qr-code/) |
| [一括リネーム](https://plugins.snapling.net/?lang=ja-JP#id=studio.batch-rename) | `batchrename` | ローカル | [ファイル](plugins/official/studio.batch-rename/) |
| [画像の一括処理](https://plugins.snapling.net/?lang=ja-JP#id=studio.batch-images) | `图片压缩` | ローカル | [ファイル](plugins/official/studio.batch-images/) |
| [PDF ツール](https://plugins.snapling.net/?lang=ja-JP#id=studio.pdf-tools) | `pdf` | ローカル | [ファイル](plugins/official/studio.pdf-tools/) |
| [在庫照合](https://plugins.snapling.net/?lang=ja-JP#id=shopdesk.inventory-check) | `SKU` | ローカル表計算 | [ファイル](plugins/official/shopdesk.inventory-check/) |
| [LAN ファイル転送](https://plugins.snapling.net/?lang=ja-JP#id=studio.lan-transfer) | `lan` | LAN | [ファイル](plugins/official/studio.lan-transfer/) |
| [JSON 整形](https://plugins.snapling.net/?lang=ja-JP#id=example.json) | `json` | ローカル | [ファイル](plugins/official/example.json/) |
| [JSON 圧縮](https://plugins.snapling.net/?lang=ja-JP#id=studio.json-minify) | `minify` | ローカル | [ファイル](plugins/official/studio.json-minify/) |
| [文字数カウント](https://plugins.snapling.net/?lang=ja-JP#id=studio.character-count) | `count` | ローカル | [ファイル](plugins/official/studio.character-count/) |
| [空白を整理](https://plugins.snapling.net/?lang=ja-JP#id=studio.tidy-space) | `squeeze` | ローカル | [ファイル](plugins/official/studio.tidy-space/) |
| [リストを行に分割](https://plugins.snapling.net/?lang=ja-JP#id=studio.list-lines) | `splitlist` | ローカル | [ファイル](plugins/official/studio.list-lines/) |
| [見出しをファイル名に](https://plugins.snapling.net/?lang=ja-JP#id=studio.filename) | `filename` | ローカル | [ファイル](plugins/official/studio.filename/) |
| [数字を半角に変換](https://plugins.snapling.net/?lang=ja-JP#id=studio.halfwidth-numbers) | `halfnum` | ローカル | [ファイル](plugins/official/studio.halfwidth-numbers/) |
| [HTML 文字のエスケープ](https://plugins.snapling.net/?lang=ja-JP#id=studio.html-escape) | `html` | ローカル | [ファイル](plugins/official/studio.html-escape/) |
| [スラッグ作成](https://plugins.snapling.net/?lang=ja-JP#id=example.slug) | `slug` | ローカル | [ファイル](plugins/official/example.slug/) |
| [URL エンコード](https://plugins.snapling.net/?lang=ja-JP#id=studio.url-encode) | `encode` | ローカル | [ファイル](plugins/official/studio.url-encode/) |
| [URL デコード](https://plugins.snapling.net/?lang=ja-JP#id=studio.url-decode) | `decode` | ローカル | [ファイル](plugins/official/studio.url-decode/) |
| [新商品ラベル](https://plugins.snapling.net/?lang=ja-JP#id=shopdesk.new-product-title) | `xinpin` | ローカル | [ファイル](plugins/official/shopdesk.new-product-title/) |
| [会話からタスクを抽出](https://plugins.snapling.net/?lang=ja-JP#id=studio.action-items) | `todo` | AI モデル | [ファイル](plugins/official/studio.action-items/) |
| [作業メモから週報を作成](https://plugins.snapling.net/?lang=ja-JP#id=studio.work-report) | `weekly` | AI モデル | [ファイル](plugins/official/studio.work-report/) |
| [コードの命名支援](https://plugins.snapling.net/?lang=ja-JP#id=studio.code-names) | `naming` | AI モデル | [ファイル](plugins/official/studio.code-names/) |
| [要点を抽出](https://plugins.snapling.net/?lang=ja-JP#id=studio.summary) | `summary` | AI モデル | [ファイル](plugins/official/studio.summary/) |
| [原文を校正](https://plugins.snapling.net/?lang=ja-JP#id=studio.proofread) | `proofread` | AI モデル | [ファイル](plugins/official/studio.proofread/) |
| [中国語の推敲](https://plugins.snapling.net/?lang=ja-JP#id=example.polish) | `polish` | AI モデル | [ファイル](plugins/official/example.polish/) |

**ローカル** は端末内で処理します。**AI モデル** は毎回確認後、設定したサービスに入力と指示を送ります。料金が発生する場合があります。**LAN** は共有開始後、同一サブネットでリンクを知る人がファイルを送受信できます。暗号化されない HTTP のため、信頼できるネットワークでのみご利用ください。共有終了前に必要なファイルを保存してください。

## 作成と投稿

[投稿ガイド](CONTRIBUTING.md) · [コマンドラインツール](scripts/submit.py)

[作成用スキル](skills/snapling-plugin/)をフォルダーごと AI エージェントに渡し、入力と出力の例を伝えてください。[サンプル](skills/snapling-plugin/assets/)を直接編集することもできます。ファイルは 32 KiB 以内で、スクリプトや API キーは含めないでください。

投稿画面ではファイルを端末内でプレビューします。内容を確認してから[公開フォーム](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=submit.yml)に貼り付けてください。再配布の許可が不明な場合は[原作者のリンク](https://github.com/JeffGuo7/Snapling-Plugins/issues/new?template=recommend.yml)のみご紹介ください。

[カタログ JSON](catalog.json) · [リリース](https://github.com/JeffGuo7/Snapling-Plugins/releases) · [MIT](LICENSE) · コミュニティ作品には各作者のライセンスが適用されます。

## お問い合わせとフィードバック

- **<a href="mailto:guojeff7@gmail.com">guojeff7@gmail.com</a>**　ご質問や共同開発のご相談、公開を控えたい内容はメールでお送りください。
- **[プラグインの不具合を報告](https://github.com/JeffGuo7/Snapling-Plugins/issues/new)**　プラグイン名、Snapling のバージョン、再現手順をお知らせください。

GitHub の投稿は公開されます。本文やスクリーンショットから API キーや個人情報を削除してください。
