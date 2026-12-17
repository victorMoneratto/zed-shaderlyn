use std::fs;
use zed_extension_api::{
    self as zed,
    lsp::{Completion, CompletionKind},
    serde_json,
    settings::LspSettings,
    CodeLabel, CodeLabelSpan, LanguageServerId, Result, Worktree,
};

const SERVER_ID: &str = "shaderlyn";
const BINARY_NAME: &str = "shaderlyn-lsp";
const DEFAULT_RELEASE_REPO: &str = "OmojiP/shaderlyn";
const DEFAULT_LOCALE: &str = "en";
const LATEST_BINARY_MARKER: &str = "latest-binary";

struct ShaderlynExtension {
    cached_binary_path: Option<String>,
}

struct ShaderlynBinary {
    path: String,
    args: Vec<String>,
    env: Vec<(String, String)>,
}

impl ShaderlynExtension {
    fn language_server_binary(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<ShaderlynBinary> {
        let lsp_settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree).ok();
        let binary_settings = lsp_settings.as_ref().and_then(|s| s.binary.as_ref());

        let args = binary_settings
            .and_then(|b| b.arguments.clone())
            .unwrap_or_default();
        let configured_env: Option<Vec<(String, String)>> = binary_settings
            .and_then(|b| b.env.clone())
            .map(|map| map.into_iter().collect());

        // 1. Explicit path configured in Zed settings.json (lsp.shaderlyn.binary.path)
        if let Some(configured_path) = binary_settings
            .and_then(|b| b.path.as_deref())
            .map(str::trim)
            .filter(|p| !p.is_empty())
        {
            return Ok(ShaderlynBinary {
                path: configured_path.to_string(),
                args,
                env: configured_env.unwrap_or_else(|| worktree.shell_env()),
            });
        }

        // 2. Executable already installed on PATH
        if let Some(path) = worktree.which(BINARY_NAME) {
            return Ok(ShaderlynBinary {
                path,
                args,
                env: configured_env.unwrap_or_else(|| worktree.shell_env()),
            });
        }

        // 3. Previously resolved download cached in memory
        if let Some(path) = &self.cached_binary_path {
            if fs::metadata(path).is_ok_and(|stat| stat.is_file()) {
                return Ok(ShaderlynBinary {
                    path: path.clone(),
                    args,
                    env: configured_env.unwrap_or_default(),
                });
            }
        }

        // 4. Download the platform-specific shaderlyn-lsp binary from GitHub Releases
        let release_repo =
            resolve_release_repository(lsp_settings.as_ref().and_then(|s| s.settings.as_ref()));

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let release = match zed::latest_github_release(
            &release_repo,
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        ) {
            Ok(release) => release,
            Err(err) => {
                // Offline fallback to the last downloaded binary if still present
                if let Some(cached) = read_latest_binary_marker() {
                    self.cached_binary_path = Some(cached.clone());
                    return Ok(ShaderlynBinary {
                        path: cached,
                        args,
                        env: configured_env.unwrap_or_default(),
                    });
                }

                return Err(format!(
                    "Failed to check {release_repo} releases ({err}). Add {BINARY_NAME} to PATH or set lsp.{SERVER_ID}.binary.path in Zed settings.json."
                ));
            }
        };

        let (platform, arch) = zed::current_platform();
        let asset_name = release_asset_name(platform, arch)?;
        let asset = release
            .assets
            .iter()
            .find(|asset| asset.name == asset_name)
            .ok_or_else(|| {
                format!(
                    "No release asset matching '{asset_name}' in {release_repo} ({}). Add {BINARY_NAME} to PATH or set lsp.{SERVER_ID}.binary.path in Zed settings.json.",
                    release.version
                )
            })?;

        let version_dir = format!("{SERVER_ID}-{}", release.version);
        let binary_path = extracted_binary_path(&version_dir, platform);

        if !fs::metadata(&binary_path).is_ok_and(|stat| stat.is_file()) {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );

            zed::download_file(
                &asset.download_url,
                &version_dir,
                zed::DownloadedFileType::Zip,
            )
            .map_err(|err| format!("Failed to download {asset_name}: {err}"))?;

            if !fs::metadata(&binary_path).is_ok_and(|stat| stat.is_file()) {
                return Err(format!(
                    "Downloaded {asset_name}, but expected server binary was not found at {binary_path}."
                ));
            }

            zed::make_file_executable(&binary_path)?;
            prune_stale_versions(&version_dir);
            let _ = fs::write(LATEST_BINARY_MARKER, &binary_path);
        }

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::None,
        );

        self.cached_binary_path = Some(binary_path.clone());
        Ok(ShaderlynBinary {
            path: binary_path,
            args,
            env: configured_env.unwrap_or_default(),
        })
    }
}

impl zed::Extension for ShaderlynExtension {
    fn new() -> Self {
        Self {
            cached_binary_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        let binary = self.language_server_binary(language_server_id, worktree)?;
        Ok(zed::Command {
            command: binary.path,
            args: binary.args,
            env: binary.env,
        })
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<serde_json::Value>> {
        let user_options = LspSettings::for_worktree(language_server_id.as_ref(), worktree)
            .ok()
            .and_then(|s| s.initialization_options);

        Ok(Some(merge_initialization_options(user_options)))
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<serde_json::Value>> {
        let settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree)
            .ok()
            .and_then(|s| s.settings);

        Ok(settings)
    }

    fn label_for_completion(
        &self,
        _language_server_id: &LanguageServerId,
        completion: Completion,
    ) -> Option<CodeLabel> {
        format_completion_label(&completion)
    }
}

fn release_asset_name(platform: zed::Os, arch: zed::Architecture) -> Result<String> {
    let os_slug = match platform {
        zed::Os::Mac => "darwin",
        zed::Os::Linux => "linux",
        zed::Os::Windows => "win32",
    };

    let arch_slug = match arch {
        zed::Architecture::Aarch64 => "arm64",
        zed::Architecture::X8664 => "x64",
        zed::Architecture::X86 => {
            return Err("Shaderlyn does not publish 32-bit x86 binaries.".to_string());
        }
    };

    Ok(format!("shaderlyn-vscode-{os_slug}-{arch_slug}.vsix"))
}

fn extracted_binary_path(version_dir: &str, platform: zed::Os) -> String {
    match platform {
        zed::Os::Windows => format!("{version_dir}/extension/server/win32/{BINARY_NAME}.exe"),
        zed::Os::Mac => format!("{version_dir}/extension/server/darwin/{BINARY_NAME}"),
        zed::Os::Linux => format!("{version_dir}/extension/server/linux/{BINARY_NAME}"),
    }
}

fn resolve_release_repository(settings: Option<&serde_json::Value>) -> String {
    settings
        .and_then(|s| s.get("releaseRepository"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.contains('/'))
        .unwrap_or(DEFAULT_RELEASE_REPO)
        .to_string()
}

fn merge_initialization_options(user_options: Option<serde_json::Value>) -> serde_json::Value {
    match user_options {
        Some(serde_json::Value::Object(mut map)) => {
            if !map.contains_key("locale") {
                map.insert(
                    "locale".to_string(),
                    serde_json::Value::String(DEFAULT_LOCALE.to_string()),
                );
            }
            serde_json::Value::Object(map)
        }
        Some(other) => other,
        None => serde_json::json!({
            "locale": DEFAULT_LOCALE,
        }),
    }
}

fn format_completion_label(completion: &Completion) -> Option<CodeLabel> {
    let label = completion.label.as_str();
    let highlight = match completion.kind? {
        CompletionKind::Function | CompletionKind::Method => "function",
        CompletionKind::Struct | CompletionKind::Class | CompletionKind::Interface => "type",
        CompletionKind::Keyword => "keyword",
        CompletionKind::Constant | CompletionKind::EnumMember => "constant",
        CompletionKind::Field | CompletionKind::Property => "property",
        CompletionKind::Variable => "variable",
        _ => return None,
    };

    let mut code = label.to_string();
    let mut spans = vec![CodeLabelSpan::literal(label, Some(highlight.to_string()))];

    if let Some(detail) = completion.detail.as_deref().filter(|d| !d.is_empty()) {
        let separator = "  ";
        code.push_str(separator);
        code.push_str(detail);
        spans.push(CodeLabelSpan::literal(separator, None));
        spans.push(CodeLabelSpan::literal(detail, Some("comment".to_string())));
    }

    Some(CodeLabel {
        code,
        spans,
        filter_range: (0..label.len()).into(),
    })
}

fn read_latest_binary_marker() -> Option<String> {
    let path = fs::read_to_string(LATEST_BINARY_MARKER).ok()?;
    let trimmed = path.trim();
    if !trimmed.is_empty() && fs::metadata(trimmed).is_ok_and(|stat| stat.is_file()) {
        Some(trimmed.to_string())
    } else {
        None
    }
}

fn prune_stale_versions(current_version_dir: &str) {
    let Ok(entries) = fs::read_dir(".") else {
        return;
    };

    let prefix = format!("{SERVER_ID}-");
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if name_str.starts_with(&prefix) && name_str != current_version_dir {
            fs::remove_dir_all(entry.path()).ok();
        }
    }
}

zed::register_extension!(ShaderlynExtension);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_locale_to_english_when_no_options_configured() {
        let options = merge_initialization_options(None);
        assert_eq!(options, serde_json::json!({ "locale": "en" }));
    }

    #[test]
    fn injects_english_locale_when_object_omits_locale() {
        let options = merge_initialization_options(Some(serde_json::json!({
            "inactiveRegions": true
        })));
        assert_eq!(
            options,
            serde_json::json!({
                "inactiveRegions": true,
                "locale": "en"
            })
        );
    }

    #[test]
    fn preserves_explicit_user_locale() {
        let options = merge_initialization_options(Some(serde_json::json!({
            "locale": "ja"
        })));
        assert_eq!(options, serde_json::json!({ "locale": "ja" }));
    }

    #[test]
    fn builds_expected_release_asset_names_for_all_supported_platforms() {
        assert_eq!(
            release_asset_name(zed::Os::Windows, zed::Architecture::X8664).unwrap(),
            "shaderlyn-vscode-win32-x64.vsix"
        );
        assert_eq!(
            release_asset_name(zed::Os::Windows, zed::Architecture::Aarch64).unwrap(),
            "shaderlyn-vscode-win32-arm64.vsix"
        );
        assert_eq!(
            release_asset_name(zed::Os::Mac, zed::Architecture::Aarch64).unwrap(),
            "shaderlyn-vscode-darwin-arm64.vsix"
        );
        assert_eq!(
            release_asset_name(zed::Os::Mac, zed::Architecture::X8664).unwrap(),
            "shaderlyn-vscode-darwin-x64.vsix"
        );
        assert_eq!(
            release_asset_name(zed::Os::Linux, zed::Architecture::X8664).unwrap(),
            "shaderlyn-vscode-linux-x64.vsix"
        );
        assert_eq!(
            release_asset_name(zed::Os::Linux, zed::Architecture::Aarch64).unwrap(),
            "shaderlyn-vscode-linux-arm64.vsix"
        );
    }

    #[test]
    fn rejects_unsupported_32bit_x86() {
        let err = release_asset_name(zed::Os::Windows, zed::Architecture::X86).unwrap_err();
        assert!(err.contains("x86"));
    }

    #[test]
    fn resolves_extracted_binary_paths_per_platform() {
        assert_eq!(
            extracted_binary_path("shaderlyn-v0.3.6", zed::Os::Windows),
            "shaderlyn-v0.3.6/extension/server/win32/shaderlyn-lsp.exe"
        );
        assert_eq!(
            extracted_binary_path("shaderlyn-v0.3.6", zed::Os::Mac),
            "shaderlyn-v0.3.6/extension/server/darwin/shaderlyn-lsp"
        );
        assert_eq!(
            extracted_binary_path("shaderlyn-v0.3.6", zed::Os::Linux),
            "shaderlyn-v0.3.6/extension/server/linux/shaderlyn-lsp"
        );
    }

    #[test]
    fn resolves_default_and_overridden_release_repositories() {
        assert_eq!(resolve_release_repository(None), "OmojiP/shaderlyn");
        assert_eq!(
            resolve_release_repository(Some(&serde_json::json!({
                "releaseRepository": "victorMoneratto/shaderlyn"
            }))),
            "victorMoneratto/shaderlyn"
        );
        assert_eq!(
            resolve_release_repository(Some(&serde_json::json!({
                "releaseRepository": "invalid-without-slash"
            }))),
            "OmojiP/shaderlyn"
        );
    }

    #[test]
    fn formats_function_completion_label_with_detail() {
        let completion = Completion {
            label: "ComputeTint".to_string(),
            label_details: None,
            detail: Some("float4(float4, float)".to_string()),
            kind: Some(CompletionKind::Function),
            insert_text_format: None,
        };
        let label = format_completion_label(&completion).unwrap();
        assert_eq!(label.code, "ComputeTint  float4(float4, float)");
        assert_eq!((label.filter_range.start, label.filter_range.end), (0, 11));
        assert_eq!(label.spans.len(), 3);
    }
}
