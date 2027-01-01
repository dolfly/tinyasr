# 供应链清单（模型权重 · sha256）

tinyasr 对外交付的**模型权重与二进制产物**清单，与代码分开。逐条固定 `sha256`，可复跑校验。
源码第三方许可见 `docs/THIRD_PARTY_NOTICES.md` 的「代码」段。

## 校验

```bash
cd tinyasr
# 逐条复算并对照下表第三列
sha256sum models/*
```

## 类型与许可速查

| 文件 | 类型 | 许可 |
| --- | --- | --- |
| `models/*.tzf.gz`（38 个） | ASR 模型权重（量化 INT4 Zipformer2） | Apache-2.0 |
| `models/silero_vad.onnx.gz` | VAD 权重（Silero VAD v5/v6，16 kHz） | MIT |
| `models/tinylid.bin.gz` | 语言识别（4-bit Whisper-tiny encoder，78 语种） | Apache-2.0（架构 MIT） |
| `models/tinypar.tpar.gz` | 段落/换行切分（int4-g64） | Apache-2.0 |

## 清单

| 文件 | 类型 | 许可 | sha256 |
| --- | --- | --- | --- |
| models/am.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `51a75b6df8bdc1b1d220015c5a9849499dfe63b8e1c59b7e9d4fa5777f6bb827` |
| models/ar.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `5fe1ead077de58c3ad899b9ca8f25bf64797872ca8f8a380d41a8ed927e8cbb4` |
| models/be.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `550c75a2e67f7d9a8f9a294a30d174ea3d4e6823035ce7905581f034c406f744` |
| models/bg-sr-hr-bs-sl-mk.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `633afa5ce0d5f8395bf340c40d74135e8c688e9039d7a29b2f3793ceb1fe55a9` |
| models/bn.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `acf676cdf33b97072f83224a5af7af105f1a4d86d7e448b6a4afc5d387cba791` |
| models/el.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `d3f8672c1908d2bcc34c92ee33b32ea89deea0c0e94559b923d5b4a7f3cc2361` |
| models/en-es-it-pt.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20` |
| models/en-fa.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411` |
| models/en-km.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `3c967ecf85208ef859f8610084df306b844f01a82f072aeda1413f960774d590` |
| models/en-ru-uk.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53` |
| models/fa.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `aaec798b1752cac92070a21f76ade1eb5773d118990345006f92891978a81514` |
| models/fr-de.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226` |
| models/gu-bn-pa-si-or-as.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `5199fb8981ed019731d7baa1b078043607814b9c10ee76f0ef741a4583d9c83d` |
| models/he.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `dcda824d137c690816796803af6dfccaab82beb3a1d9387e446803b12aa2d365` |
| models/hi-mr-ur.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `5f537351717b1770462a9d5b5c073e02a8f861b7610afcf517f7b7127cff3840` |
| models/hu-fi-et.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `1a9748a89206e1dd0d34111d36e9c26e6ce81118da9258287601adcaaebca353` |
| models/id-ms.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `6182c427226c7ac59e92690fb86cde8414eba8ecb41af1d048bfb19d0e552756` |
| models/ja.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `a45ae9ceefd835f445129186d305162ee40a2c7603b2c8bd762e4a51cbb303d7` |
| models/ka-hy.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `28977ea8f4dae34968e1bc8f717dc8c34773fdbad97e5991c4fa369e22e5d73b` |
| models/kk-ky.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `8cebf29c2f128fbbeed46a93681f47303dc80d0418a723671ba56fe2c2da1f06` |
| models/ko.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `90628502ceb88b0d06f7d47a0d01f2a2c5be7ff5df940050c8a58837396a24f0` |
| models/ku.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `9036cad19914bbdef6e57e75632c397bfea8a38fa2c247ac07098deb73e4b04a` |
| models/lt-lv.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `908d833e27a77289c20ff114b9567e45836d33eb7b79af037df649906b7d6991` |
| models/mn.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `4ad0c074a4996f2e7de27a96504b5967fb53dc218b1c701c7c7b34d87f50f295` |
| models/my.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `d0deec7b8c745e5f66424c3b98e745d300b0c5f881372a040216dfcbdffda7ce` |
| models/nl-sv-no-da-is-af.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `f3953e13b986071c11fc333ae6d9ca973fc0a67e9364fb5203e4ac7082e8d234` |
| models/pl-cs-sk.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `571550b959e5214de3d8426db75cf108eda63bb532795200c32f0838fbb91849` |
| models/ro-sq.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `3ded1e7a2330cf38ebabbf1521d90f91ab6f3c32fbf01be009910fc190546d91` |
| models/silero_vad.onnx.gz | VAD 权重（Silero VAD v5/v6） | MIT | `4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13` |
| models/ta-te-kn-ml.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `650a602c38c3472f0edc7aed79419fa059dc1b8887dc2e49e2333503add04853` |
| models/tg.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `33eaf337b15c98673606e8865be06aa5847c329aed16fd623ac80cdf46592785` |
| models/th-lo.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `eb8454822468b5d6b84846cd51ad92b1714278d435cefb818f8b43de68916e5c` |
| models/tinylid.bin.gz | 语言识别（4-bit Whisper-tiny encoder） | Apache-2.0（架构 MIT） | `3c5a84e8ef21c8245f07a9fe1f3ea2c0bf1366b2a2db7ecc26668d491ecf8e79` |
| models/tinypar.tpar.gz | 段落/换行切分（int4-g64） | Apache-2.0 | `e8b35212b43fd673de7fd86ced813fe44a2b126132a52b1c394d227e04917f4c` |
| models/tk.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `17c8a03f92f6a80f3d20536fea81b685b8fe801f7b2226c767cf0f27fb27c967` |
| models/tr-az.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `84120b4649fa4d0d44888ef149d03cac9e4cdfd895d3dd17739f07cc63c85f67` |
| models/tt-ba.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `ef115fb5378a2dfed47504c39383fb64a57561fdc417044e1732a2959b7feb7c` |
| models/uz.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `525696fb30a35ca5adb5615faec55553f451b9c2aa5401b33fa15bec2ae833b6` |
| models/vi.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `3181dd5e2382c447fb09e204b90dd43f5cf93d44dab32ee20bb2b162cee139bb` |
| models/yue.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `8e7cce5aed5c546930259bb7f0eb5073b72194c2a403775b5b30e00c32fec29e` |
| models/zh.tzf.gz | ASR 模型（Zipformer2） | Apache-2.0 | `5c381dab6ed388ac485c957835e3fe0d67edaebf00c98163b0666dabab478eea` |
