# ngpu

Slang ネイティブの GPU API ラッパー。Vulkan 1.4 / DX12 Enhanced Barriers / Metal Argument Buffers Tier 2 向けバインドレス GPU API。

- シェーダー: Slang → SPIR-V / DXIL / MSL
- 資源参照: `BindlessId(u32)` を Push Constants で受け渡し
- 設計指針・ロードマップ: [AGENTS.md](AGENTS.md)

## ライセンス

| 範囲 | ライセンス |
| --- | --- |
| [`Goldy` 由来のソースコード](https://github.com/koubaa/goldy) | [MIT](LICENSE.MIT) |
| [`ngpu` が変更・追加したソースコード](https://github.com/TeamNeoUtl/ngpu) | [MPL](LICENSE)
