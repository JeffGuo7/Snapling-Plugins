# 离线配音 · Voiceover · ナレーション · 더빙

Snapling 0.15.0+ · Windows x64 / macOS arm64 & x64 / Linux x64

[Source · MIT](../../../LICENSE) · [Model & third-party notices](../../../components/voiceover/NOTICES.md) · [Code](../../../components/voiceover/)

## [离线配音](https://plugins.snapling.net/?lang=zh-CN#id=studio.voiceover)

在轻划的「插件商店」搜索 `tts` 安装。手动安装时将清单 `.snapling` 和对应系统的签名组件 `.slc` 放在同一文件夹，只导入清单。打开「声音包」按需下载或从文件夹导入。文稿和音频在本机处理，可导出 WAV 和 SRT。

**1.1.0 智能下载**　打开「声音包」，默认根据实时连接自动选源，也可指定魔搭、GitHub 或 Hugging Face。支持系统 HTTP 代理、自动重试和暂停后继续。整包与分文件独立缓存，切换格式时进度会重新计算。

- Kokoro（约 365–388 MB）支持普通话和英语配音。
- ZipVoice（含声码器约 163–186 MB）使用 1 至 12 秒的普通话 WAV 和准确逐字稿。仅使用本人或获授权的声音。[预训练模型](https://huggingface.co/k2-fsa/ZipVoice) **仅限非商业用途（CC BY-NC）**。

## [Voiceover](https://plugins.snapling.net/?lang=en-US#id=studio.voiceover)

Search for `tts` in Snapling’s Plugin Store. For manual setup, save the manifest and the signed `.slc` for your system in the same folder. Import only the `.snapling` file. Download or import packs in Voice packs. Scripts and audio stay on the device. Export WAV and SRT.

**Adaptive downloads in 1.1.0**　In Voice packs, let Automatic test your connection or select ModelScope, GitHub or Hugging Face. Downloads use the system HTTP proxy, retry automatically and can be paused and resumed. Archives and individual files keep separate progress.

- Kokoro (365–388 MB) speaks Mandarin and English.
- ZipVoice (163–186 MB including the vocoder) requires a 1–12 second Mandarin WAV and an exact transcript. Use only your own voice or one you have permission to use. The [pretrained model](https://huggingface.co/k2-fsa/ZipVoice) is **for noncommercial use only (CC BY-NC)**.

## [ナレーション](https://plugins.snapling.net/?lang=ja-JP#id=studio.voiceover)

ストアで `tts` を検索して追加できます。手動の場合は、定義ファイルと対応する署名付きの `.slc` を同じフォルダーに保存し、`.snapling` だけを読み込んでください。「音声パック」で必要なファイルをダウンロードするか、端末から読み込みます。原稿と音声は端末内で処理し、WAV と SRT に書き出せます。

**1.1.0 のダウンロード機能**　「音声パック」で通信状況に応じた自動選択のほか、ModelScope、GitHub、Hugging Face も指定できます。システムの HTTP プロキシ、自動再試行、一時停止と再開に対応します。アーカイブと個別ファイルの進捗は別々に保存されます。

- Kokoro（約 365–388 MB）は中国語（普通話）と英語の読み上げに対応しています。
- ZipVoice（ボコーダーを含め約 163–186 MB）では 1〜12 秒の普通話の WAV と正確な書き起こしが必要です。本人または許可を得た声だけを使用してください。[学習済みモデル](https://huggingface.co/k2-fsa/ZipVoice) は**非営利目的に限ります（CC BY-NC）**。

## [더빙](https://plugins.snapling.net/?lang=ko-KR#id=studio.voiceover)

앱 내 스토어에서 `tts`를 검색해 설치하세요. 수동으로 설치하려면 매니페스트와 시스템에 맞는 서명된 `.slc`를 같은 폴더에 저장하고 `.snapling`만 가져오세요. 음성 팩 화면에서 필요한 팩을 받거나 기기에서 가져올 수 있습니다. 대본과 음성은 기기에서 처리하며 WAV와 SRT로 내보낼 수 있습니다.

**1.1.0 다운로드 기능**　음성 팩에서 연결 상태에 따른 자동 선택을 사용하거나 ModelScope, GitHub, Hugging Face를 지정하세요. 시스템 HTTP 프록시, 자동 재시도, 일시 정지 및 이어받기를 지원합니다. 압축 파일과 개별 파일은 진행 상황이 따로 저장됩니다.

- Kokoro(약 365–388 MB)는 표준 중국어와 영어 더빙을 지원합니다.
- ZipVoice(보코더 포함 약 163–186 MB)에는 1~12초의 표준 중국어 WAV와 정확한 대본이 필요합니다. 본인 또는 허가받은 목소리만 사용하세요. [사전 학습 모델](https://huggingface.co/k2-fsa/ZipVoice)은 **비상업적 용도로만 사용할 수 있습니다(CC BY-NC)**.
