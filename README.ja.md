# Shaderlyn for Zed

[English](README.md) | 日本語

Unity ShaderLab・HLSL インクルードの構文サポートと、[Shaderlyn](https://github.com/OmojiP/shaderlyn) 言語サーバー (`shaderlyn-lsp`) 連携を提供する [Zed](https://zed.dev) 拡張です。

## 主な機能

- `.shader` 向けの **ShaderLab 構文サポート** (`tree-sitter-shaderlab`、HLSL / GLSL ブロックのインジェクション、インデント、アウトライン対応)
- `.cginc` / `.hlslinc` / `.hlsli` / `.compute` / `.usf` / `.ush` 向けの **HLSL 構文サポート** (Zed の `HLSL` 拡張が担当する `.hlsl` とは競合しません)
- `ShaderLab` / `HLSL` / `HLSL Include` / `GLSL` / `Godot Shader` / `Slang` / `WGSL` 向けの **LSP 連携**:
  - 診断とクイックフィックス
  - ホバーとシグネチャヘルプ
  - 補完
  - ファイルをまたいだ定義へ移動 (`#include` 先や ShaderLab プロパティを含む)・参照検索・名前変更
- **バイナリ自動解決**: `lsp.shaderlyn.binary.path`、`PATH` 上の `shaderlyn-lsp`、GitHub Releases からの自動ダウンロードの順に解決します

## インストール (開発用拡張)

1. このリポジトリをクローンします。

   ```sh
   git clone https://github.com/victorMoneratto/zed-shaderlyn.git
   ```

2. Zed のコマンドパレットで **zed: install dev extension** を実行し、クローンした `zed-shaderlyn` フォルダを選択します。

## 設定

### ローカルの `shaderlyn-lsp` を使う

```json
{
  "lsp": {
    "shaderlyn": {
      "binary": {
        "path": "/path/to/shaderlyn-lsp"
      }
    }
  }
}
```

### 表示言語を切り替える

既定では `initializationOptions` に `{"locale": "en"}` を渡します。日本語で表示するには Zed の `settings.json` に次を追加してください。

```json
{
  "lsp": {
    "shaderlyn": {
      "initialization_options": {
        "locale": "ja"
      }
    }
  }
}
```

## ライセンス

MIT ([LICENSE](LICENSE))
