# 轻划配音 · 开发与验证

独立原生窗口，使用 Rust、eframe、sherpa-onnx 和本机 CPU。主程序只负责安装、验签和启动。插件无需常驻服务，无需 Python 或 API 密钥。构建及发行工具另计。

## 使用

1. 轻划 0.15 开发版使用签名组件。已发布的 0.14 不能加载它。独立调试可在本目录运行 `cargo run --locked -- zh-CN`。语言可换为 `en-US`、`ja-JP` 或 `ko-KR`。第二个参数可指定绝对数据目录，单独调试默认使用本机的 `Snapling-Voiceover-Dev`。
2. [ZipVoice 预训练模型](https://huggingface.co/k2-fsa/ZipVoice#4-license) 仅限非商业用途（CC BY-NC）。请查看[第三方许可](NOTICES.md)。在「声音包」选下载或从文件夹导入。下载时显示进度，可取消并在重试时续传。导入选择包含以下原始文件的目录，无需手动解压。已安装的包可以独立删除。预设包与克隆包互不依赖。

| 用途 | 原始文件 | 下载 | 安装后 |
| --- | --- | ---: | ---: |
| 中英配音 | [Kokoro 1.1](https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/kokoro-multi-lang-v1_1.tar.bz2) | 364.8 MB | 387.6 MB |
| 普通话克隆 | [ZipVoice INT8](https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/sherpa-onnx-zipvoice-distill-int8-zh-en-emilia.tar.bz2) 和 [Vocos](https://github.com/k2-fsa/sherpa-onnx/releases/download/vocoder-models/vocos_24khz.onnx) | 163.3 MB | 186.7 MB |

3. 点「使用此包」。预设配音可先听示例。克隆时请选自己或获授权的 1–12 秒清晰普通话 WAV，填写与录音一致的逐字稿并确认授权。把数字和英文改写为中文读法。仅在点击「保存到本机」后才持久化个人声音，保存内容含录音和逐字稿，未加密。可单独删除。不会上传录音或文稿。
4. 粘贴文稿，点击生成。最多 3000 字、200 句、每句 300 字。可修改句子或填「读作」更正读音，保留字幕文本。改动后仅重做缺少音频的句子。切换发音人或语速将使已有合成失效。选一个新文件名导出单声道 24 kHz WAV，可同时导出按音频采样数计算的 SRT。关闭插件前请保存作品。
5. 日语与韩语已适配界面，当前没有对应语音包。模型权重、训练数据和音色有独立许可，发行和商用前需单独核实。

## 开发检查

在此目录执行，以加载 Windows 静态 CRT 配置。构建时 sherpa-onnx-sys 会取对应目标的原生库。可将官方预下载档案放入 `SHERPA_ONNX_ARCHIVE_DIR` 指定目录。Linux 依赖参见 [原生检查](../../.github/workflows/voiceover.yml)，中文、日文和韩文需要系统有对应字体。

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
```

- `VOICE_TEST_PACKS` 指向上述三个文件所在目录后，运行 `cargo test --locked offline_both -- --ignored --nocapture` 走本地导入、中文和英文生成、合成录音驱动克隆及独立删除。`VOICE_TEST_SAMPLES` 可指定空目录保留三份测试 WAV。
- `cargo test --locked online_packs -- --ignored --nocapture` 会实际下载约 528 MB，完成同样的推理检查。默认测试跳过这两个大文件用例。候选版本与手动运行原生 CI 时附加模型下载测试。
- 下载和导入都核对长度、原始文件与解包文件的 SHA-256。只解出预先登记的数据文件。每次新加载时重新核验，空闲 60 秒释放推理引擎。临时取消不保证打断正在运行的单次原生推理。
- 清单位于 [studio.voiceover](../../plugins/official/studio.voiceover/)。发行时使用 [签名工具](../../scripts/sign_component.py) 和仓库外的 Ed25519 私钥。平台签名必须在组件签名之前完成。发布流程和双仓联调见主仓库 `docs/独立插件加载.md`。
