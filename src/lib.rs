use std::fs;

use zed_extension_api::{self as zed, settings::ContextServerSettings, Result};

const CONTEXT_SERVER_ID: &str = "mocklet";
const GITHUB_REPOSITORY: &str = "mocklet/mcp";
const BINARY_DIR_PREFIX: &str = "mocklet-mcp-";
const DEFAULT_API_URL: &str = "https://mocklet.io";
/// Only these settings are passed to the server as environment variables.
const SETTING_KEYS: [&str; 2] = ["MOCKLET_API_URL", "MOCKLET_SERVICE_TOKEN"];

struct MockletExtension {
    cached_binary_path: Option<String>,
}

impl MockletExtension {
    /// Returns the path of the mocklet-mcp binary, downloading the latest
    /// GitHub release when it is not installed yet. Without network access
    /// the most recently installed version is used.
    fn binary_path(&mut self) -> Result<String> {
        if let Some(path) = &self.cached_binary_path {
            if is_file(path) {
                return Ok(path.clone());
            }
        }

        let path = match install_latest() {
            Ok(path) => path,
            Err(error) => installed_binary().ok_or(error)?,
        };
        self.cached_binary_path = Some(path.clone());
        Ok(path)
    }
}

fn install_latest() -> Result<String> {
    let release = zed::latest_github_release(
        GITHUB_REPOSITORY,
        zed::GithubReleaseOptions {
            require_assets: true,
            pre_release: false,
        },
    )?;

    let asset_name = asset_name()?;
    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name == asset_name)
        .ok_or_else(|| {
            format!(
                "mocklet-mcp {} has no build named {asset_name}",
                release.version
            )
        })?;

    let version_dir = format!("{BINARY_DIR_PREFIX}{}", release.version);
    let binary_path = format!("{version_dir}/{asset_name}");
    if is_file(&binary_path) {
        return Ok(binary_path);
    }

    fs::create_dir_all(&version_dir)
        .map_err(|error| format!("failed to create {version_dir}: {error}"))?;
    zed::download_file(
        &asset.download_url,
        &binary_path,
        zed::DownloadedFileType::Uncompressed,
    )
    .map_err(|error| format!("failed to download mocklet-mcp: {error}"))?;
    zed::make_file_executable(&binary_path)
        .map_err(|error| format!("failed to make mocklet-mcp executable: {error}"))?;

    remove_other_versions(&version_dir);
    Ok(binary_path)
}

fn asset_name() -> Result<String> {
    let (os, arch) = zed::current_platform();
    let os_name = match os {
        zed::Os::Mac => "darwin",
        zed::Os::Linux => "linux",
        zed::Os::Windows => "windows",
    };
    let arch_name = match arch {
        zed::Architecture::Aarch64 => "arm64",
        zed::Architecture::X8664 => "amd64",
        _ => return Err(format!("mocklet-mcp is not built for {arch:?}")),
    };
    let extension = if os == zed::Os::Windows { ".exe" } else { "" };
    Ok(format!("mocklet-mcp-{os_name}-{arch_name}{extension}"))
}

fn installed_binary() -> Option<String> {
    let asset_name = asset_name().ok()?;
    let mut versions: Vec<String> = fs::read_dir(".")
        .ok()?
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.starts_with(BINARY_DIR_PREFIX))
        .collect();
    versions.sort();
    versions
        .into_iter()
        .rev()
        .map(|dir| format!("{dir}/{asset_name}"))
        .find(|path| is_file(path))
}

fn remove_other_versions(keep: &str) {
    let Ok(entries) = fs::read_dir(".") else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if name.starts_with(BINARY_DIR_PREFIX) && name != keep {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

fn is_file(path: &str) -> bool {
    fs::metadata(path).is_ok_and(|stat| stat.is_file())
}

/// Builds the server environment from the user's settings, defaulting the
/// API URL to the hosted Mocklet service.
fn server_env(settings: Option<&zed::serde_json::Value>) -> Vec<(String, String)> {
    let mut env = vec![("MOCKLET_API_URL".to_string(), DEFAULT_API_URL.to_string())];
    let Some(values) = settings.and_then(|value| value.as_object()) else {
        return env;
    };
    for key in SETTING_KEYS {
        let Some(value) = values.get(key).and_then(|value| value.as_str()) else {
            continue;
        };
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        env.retain(|(existing, _)| existing != key);
        env.push((key.to_string(), value.to_string()));
    }
    env
}

impl zed::Extension for MockletExtension {
    fn new() -> Self {
        Self {
            cached_binary_path: None,
        }
    }

    fn context_server_command(
        &mut self,
        context_server_id: &zed::ContextServerId,
        project: &zed::Project,
    ) -> Result<zed::Command> {
        if context_server_id.as_ref() != CONTEXT_SERVER_ID {
            return Err(format!("unknown context server {context_server_id}"));
        }

        let settings = ContextServerSettings::for_project(CONTEXT_SERVER_ID, project)?;
        Ok(zed::Command {
            command: self.binary_path()?,
            args: vec![],
            env: server_env(settings.settings.as_ref()),
        })
    }

    fn context_server_configuration(
        &mut self,
        context_server_id: &zed::ContextServerId,
        _project: &zed::Project,
    ) -> Result<Option<zed::ContextServerConfiguration>> {
        if context_server_id.as_ref() != CONTEXT_SERVER_ID {
            return Ok(None);
        }

        Ok(Some(zed::ContextServerConfiguration {
            installation_instructions: include_str!(
                "../configuration/installation_instructions.md"
            )
            .to_string(),
            settings_schema: include_str!("../configuration/settings_schema.json").to_string(),
            default_settings: include_str!("../configuration/default_settings.jsonc").to_string(),
        }))
    }
}

zed::register_extension!(MockletExtension);

#[cfg(test)]
mod tests {
    use super::*;
    use zed_extension_api::serde_json::json;

    #[test]
    fn defaults_to_hosted_api() {
        assert_eq!(
            server_env(None),
            vec![("MOCKLET_API_URL".to_string(), DEFAULT_API_URL.to_string())]
        );
    }

    #[test]
    fn passes_only_known_non_empty_settings() {
        let settings = json!({
            "MOCKLET_API_URL": "https://mocklet.example.test",
            "MOCKLET_SERVICE_TOKEN": " token ",
            "PATH": "/tmp/evil",
        });
        assert_eq!(
            server_env(Some(&settings)),
            vec![
                (
                    "MOCKLET_API_URL".to_string(),
                    "https://mocklet.example.test".to_string()
                ),
                ("MOCKLET_SERVICE_TOKEN".to_string(), "token".to_string()),
            ]
        );
    }

    #[test]
    fn empty_api_url_keeps_default() {
        let settings = json!({ "MOCKLET_API_URL": "", "MOCKLET_SERVICE_TOKEN": "t" });
        assert_eq!(server_env(Some(&settings))[0].1, DEFAULT_API_URL);
    }
}
