# Snapling Voiceover · Third-party notices and voice pack terms

**中文**　轻划配音的自有代码采用 MIT 许可。声音包按需从魔搭、GitHub 或 Hugging Face 下载，也可从本地文件夹导入。Kokoro v1.1-zh 模型采用 Apache-2.0。ZipVoice-Distill Emilia 预训练模型需要署名，限非商业用途。请仅克隆自己的声音或已取得明确授权的声音。对外分享前请核实文稿、声音和发布场景的相关权利。

**English**　Snapling's own plugin code uses MIT. Download optional packs from ModelScope, GitHub or Hugging Face, or import them locally. Kokoro v1.1-zh uses Apache-2.0. The ZipVoice-Distill Emilia checkpoint requires attribution and is for noncommercial use only. Clone only your own voice or a voice you have explicit permission to use. Check rights to the script, the voice and the intended use before publishing.

**日本語**　プラグイン独自のコードは MIT です。音声パックは ModelScope、GitHub、Hugging Face から取得するか、ローカルで読み込めます。Kokoro v1.1-zh は Apache-2.0 です。ZipVoice-Distill Emilia の学習済みモデルはクレジット表示が必要で、非営利利用に限られます。自分の声または明示的な許可を得た声だけを使用し、公開前に原稿や音声の権利を確認してください。

**한국어**　플러그인 자체 코드는 MIT 라이선스를 따릅니다. 음성 팩은 ModelScope, GitHub 또는 Hugging Face에서 받거나 로컬에서 가져옵니다. Kokoro v1.1-zh는 Apache-2.0입니다. ZipVoice-Distill Emilia 사전 학습 모델은 저작자 표시가 필요하며 비상업적 용도로만 사용할 수 있습니다. 본인의 목소리 또는 명시적으로 허락받은 목소리만 복제하고, 공개 전에 대본과 음성에 관한 권리를 확인하세요.

## Optional voice packs

The application and signed component contain no model weights, training audio or reference recordings. The plugin checks the size and SHA-256 digests in [src/packs.rs](src/packs.rs) and installs only the listed files. The upstream packages may include additional assets. Sample recordings and eSpeak data are excluded from installation. A speaker's consent and rights to the input text remain separate from a model license.

- **Kokoro v1.1-zh** by hexgrad. The [original model card](https://huggingface.co/hexgrad/Kokoro-82M-v1.1-zh) and the license inside `kokoro-multi-lang-v1_1.tar.bz2` identify Apache-2.0. See the [sherpa-onnx model documentation](https://k2-fsa.github.io/sherpa/onnx/tts/all/Chinese-English/kokoro-multi-lang-v1_1.html) for the ONNX package and voice IDs. The upstream card credits LongMaoData for the Mandarin training data.
- **ZipVoice-Distill, Emilia checkpoint** by Han Zhu et al., k2-fsa. [Original model and license](https://huggingface.co/k2-fsa/ZipVoice#4-license) · [research paper](https://arxiv.org/abs/2506.13053) · [sherpa-onnx package](https://k2-fsa.github.io/sherpa/onnx/tts/zipvoice.html). The [project code](https://github.com/k2-fsa/ZipVoice) uses Apache-2.0. The upstream model card specifies **CC BY-NC** for the pretrained weights, without a version number. The plugin uses the upstream INT8 ONNX conversion in `sherpa-onnx-zipvoice-distill-int8-zh-en-emilia.tar.bz2`. Retain attribution, the source link and the noncommercial condition when sharing the model. For commercial use, obtain a separate grant from the rights holders first. This model license alone does not determine the rights in every generated recording.
- **Vocos**, Hubert Siuzdak, Charactr Inc. The [24 kHz model card](https://huggingface.co/charactr/vocos-mel-24khz) lists MIT. The [sherpa-onnx ZipVoice setup](https://k2-fsa.github.io/sherpa/onnx/tts/zipvoice.html) uses the separate `vocos_24khz.onnx` vocoder. The ZipVoice weights remain subject to their own noncommercial condition.

### Download sources

Downloads use HTTPS and pinned file digests. Source repositories include [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx/releases), [csukuangfj](https://huggingface.co/csukuangfj/kokoro-multi-lang-v1_1), [k2-fsa](https://modelscope.cn/models/k2-fsa/ZipVoice), and community copies from [Lorqa](https://modelscope.cn/models/Lorqa/kokoro-multi-lang-v1_1), [lexuan](https://modelscope.cn/models/lexuan/sherpa-onnx-tts-models), [finchxu](https://modelscope.cn/models/finchxu/sherpa-onnx-zipvoice-distill-int8-zh-en-emilia) and [DannyINTJ](https://huggingface.co/DannyINTJ/neuvatar-models). See [the pinned revisions](src/sources.rs). The upstream model terms apply regardless of host.

## In the executable

- **Kokoro Chinese lexicon delta**. Snapling converted the differences between two versions of sherpa-onnx `lexicon-zh.txt` into a small binary patch. Upstream generator copyright 2025 Xiaomi Corp. (Fangjun Kuang). Apache License 2.0, full text included in THIRD_PARTY.txt. [Generator](https://github.com/k2-fsa/sherpa-onnx/blob/master/scripts/kokoro/v1.1-zh/generate_lexicon_zh.py) · [Upstream lexicon](https://huggingface.co/csukuangfj/kokoro-multi-lang-v1_1/tree/ab6064781289267ddf04cba00aeb701911449da0) · [Reproduction script](scripts/make_lexicon_delta.py). The resulting dictionary is byte-for-byte identical to the verified upstream file.

- [sherpa-onnx v2.0.4](https://github.com/k2-fsa/sherpa-onnx/tree/v2.0.4) and its Rust bindings, Apache-2.0. Static runtime dependencies include Kaldi components, OpenFst, SentencePiece, KISS FFT, utf8proc and ONNX Runtime. The v2 runtime uses lexicons for these voices. [Removal of eSpeak NG and Piper](https://github.com/k2-fsa/sherpa-onnx/issues/3731).
- [ONNX Runtime](https://github.com/microsoft/onnxruntime), Microsoft Corporation, MIT. See also the upstream [third-party notices](https://github.com/microsoft/onnxruntime/blob/v1.28.2/ThirdPartyNotices.txt).
- The Rust dependency versions are pinned in [Cargo.lock](Cargo.lock). Bundled eframe fonts include Hack, Ubuntu Light, Noto Emoji and Emoji Icon Font. Additional platform fonts are read from the user's system.

[License texts and third-party attributions](licenses/THIRD_PARTY.txt)
