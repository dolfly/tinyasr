# THIRD_PARTY_NOTICES

tinyasr（本仓，含 `models/` 下的模型权重）整体以 [Apache License 2.0](LICENSE) 分发。
本文件按三段披露对外交付涉及的第三方**代码 / 权重 / 数据集与注册模型**。逐条模型权重 `sha256` 见 `docs/SOURCE_MANIFEST.md`。

## 一、代码

本库为**零依赖** Rust 实现：`Cargo.toml` 的 `[dependencies]` 为空，未 vendored 任何第三方源码。
以下第三方项目的**架构 / 格式**被本库以自写代码实现，逐一披露：

| 组件 | 用途 | 上游 | 许可 | 备注 |
| --- | --- | --- | --- | --- |
| Zipformer2（icefall） | ASR 编码器（`src/model.rs`、`src/zapformer.rs`） | https://github.com/k2-fsa/icefall | Apache-2.0 | 自实现推理，非代码复制 |
| Silero VAD | 语音活动检测（`src/vad.rs`） | https://github.com/snakers4/silero-vad | MIT | 自实现 v5/v6 推理，权重见下 |
| OpenAI Whisper（tiny encoder） | 语言识别 tinylid（`src/lid/`） | https://github.com/openai/whisper | MIT | 自实现 4-bit 推理，权重见下 |
| ONNX（protobuf 格式） | 解析 `silero_vad.onnx`（`src/onnx.rs`） | https://github.com/onnx/onnx | Apache-2.0 | 仅实现取权重所需的格式子集 |

## 二、权重

| 文件 | 模型 | 来源 | 许可 |
| --- | --- | --- | --- |
| `models/*.tzf.gz`（38 个） | 量化 INT4 Zipformer2 ASR 模型（75 语种） | dkaraush/tinyasr，训练自 YODAS v3 | Apache-2.0 |
| `models/silero_vad.onnx.gz` | Silero VAD v5/v6（16 kHz） | https://github.com/snakers4/silero-vad | MIT |
| `models/tinylid.bin.gz` | 4-bit Whisper-tiny encoder 语言识别（78 语种） | 架构 OpenAI Whisper（MIT） | Apache-2.0（随仓分发） |
| `models/tinypar.tpar.gz` | 段落/换行切分（int4-g64，790 KB） | 本仓自训练 | Apache-2.0 |

## 三、数据集与注册模型

| 名称 | 用途 | 来源 | 许可 | 是否注册模型 |
| --- | --- | --- | --- | --- |
| YODAS v3 | 训练（主） | https://huggingface.co/datasets/espnet/yodas3 | CC BY 3.0 | 否 |
| FLEURS | 评测 | https://huggingface.co/datasets/google/fleurs | CC BY 4.0 | 否 |
| Common Voice 17 | 评测 | https://commonvoice.mozilla.org | CC0 | 否 |

无「需注册授权、不得再分发」的注册模型（如 SMPL/SMPL-X/MANO 类）。

## 备注

- Uzbek 模型与 kotib.ai 合作训练（数据集收集与评测），见 README「Attribution」。
- 各 `tzf.gz` 模型覆盖语种与精度见 README「Models」表。
