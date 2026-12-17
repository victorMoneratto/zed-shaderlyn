# Shaderlyn for Zed

English | [日本語](README.ja.md)

A [Zed](https://zed.dev) extension providing Unity ShaderLab syntax support, HLSL include syntax support, and [Shaderlyn](https://github.com/OmojiP/shaderlyn) language server (`shaderlyn-lsp`) integration.

## Features

- **ShaderLab syntax support** for `.shader` files (`tree-sitter-shaderlab`) with nested HLSL and GLSL highlighting, auto-indentation, bracket matching, and symbol outline
- **HLSL include and compute syntax support** for `.cginc`, `.hlslinc`, `.hlsli`, `.compute`, `.usf`, and `.ush` files (`tree-sitter-hlsl`) without conflicting with Zed's `HLSL` extension for `.hlsl`
- **Language server integration (`shaderlyn-lsp`)** for `ShaderLab`, `HLSL`, `HLSL Include`, `GLSL`, `Godot Shader`, `Slang`, and `WGSL`:
  - Real-time diagnostics and quick fixes
  - Hover documentation and signature help
  - Context-aware completion
  - Cross-file Go to Definition (`#include` files, functions, structs, macros, and ShaderLab properties), references, and rename
- **Automatic binary resolution**: checks `lsp.shaderlyn.binary.path`, then `shaderlyn-lsp` on `PATH`, and otherwise downloads the matching platform release archive from GitHub Releases (with offline caching)
- **English diagnostics and hover by default** (`"locale": "en"`), overridable per user or workspace

## Supported Languages

| Language | File Extensions |
| --- | --- |
| ShaderLab (Unity) | `.shader` |
| HLSL / HLSL Include | `.hlsl`, `.hlsli`, `.cginc`, `.hlslinc`, `.compute`, `.usf`, `.ush` |
| GLSL | Supported when a Zed GLSL extension provides the `GLSL` language |
| Godot Shader | Supported when a Zed Godot extension provides the `Godot Shader` language |
| Slang | Supported when Zed's `Slang` extension is installed |
| WGSL | Supported when a Zed WGSL extension provides the `WGSL` language |

## Installation

### From Zed Dev Extension

1. Clone this repository:

   ```sh
   git clone https://github.com/victorMoneratto/zed-shaderlyn.git
   ```

2. In Zed, open the Command Palette, run **zed: install dev extension**, and select the cloned `zed-shaderlyn` folder.

## Configuration

### Custom `shaderlyn-lsp` Binary

By default, the extension checks `shaderlyn-lsp` on `PATH` and falls back to downloading a release binary from GitHub. To use a local or custom build (for example, an English-localized build of `shaderlyn-lsp`), set `lsp.shaderlyn.binary.path` in Zed's `settings.json`:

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

### Changing the Language Server Locale

The extension passes `{"locale": "en"}` in `initializationOptions` by default. To switch diagnostics and hover popups to Japanese, add:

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

### Custom Release Repository

To download prebuilt `shaderlyn-lsp` release archives from a fork instead of `OmojiP/shaderlyn`:

```json
{
  "lsp": {
    "shaderlyn": {
      "settings": {
        "releaseRepository": "victorMoneratto/shaderlyn"
      }
    }
  }
}
```

## Development

Prerequisites:

- Rust toolchain with the `wasm32-wasip2` target (`rustup target add wasm32-wasip2`)

Run checks locally:

```sh
cargo fmt --all -- --check
cargo test
cargo clippy --target wasm32-wasip2 -- -D warnings
cargo build --release --target wasm32-wasip2
```

## License

MIT. See [LICENSE](LICENSE).
