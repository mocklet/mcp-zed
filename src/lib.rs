use std::fs;
use zed_extension_api::{self as zed, Result};

struct MockletExtension;

impl zed::Extension for MockletExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_configuration(
        &mut self,
        context_server_id: &zed::ContextServerId,
        _project: &zed::Project,
    ) -> Result<Option<zed::ContextServerConfiguration>> {
        if context_server_id.as_ref() == "mocklet" {
            Ok(Some(zed::ContextServerConfiguration {
                installation_instructions: "Mocklet MCP Server requires an API URL and a Service Token.\n\nYou can set these via Zed's settings (`context_servers.mocklet.settings`).".to_string(),
                settings_schema: r#"{
                    "type": "object",
                    "properties": {
                        "MOCKLET_API_URL": {
                            "type": "string",
                            "description": "Mocklet API URL"
                        },
                        "MOCKLET_SERVICE_TOKEN": {
                            "type": "string",
                            "description": "Mocklet Service Token"
                        }
                    },
                    "required": ["MOCKLET_API_URL", "MOCKLET_SERVICE_TOKEN"]
                }"#.to_string(),
                default_settings: r#"{
                    "MOCKLET_API_URL": "http://localhost:3000",
                    "MOCKLET_SERVICE_TOKEN": ""
                }"#.to_string(),
            }))
        } else {
            Ok(None)
        }
    }

    fn context_server_command(
        &mut self,
        context_server_id: &zed::ContextServerId,
        project: &zed::Project,
    ) -> Result<zed::Command> {
        if context_server_id.as_ref() != "mocklet" {
            return Err(format!("Unknown context server ID: {}", context_server_id));
        }

        let release = zed::latest_github_release(
            "mocklet/mcp",
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;

        let (os, arch) = zed::current_platform();
        let asset_name = format!(
            "mocklet-mcp-{os}-{arch}{ext}",
            os = match os {
                zed::Os::Mac => "darwin",
                zed::Os::Linux => "linux",
                zed::Os::Windows => "windows",
            },
            arch = match arch {
                zed::Architecture::Aarch64 => "arm64",
                zed::Architecture::X8664 => "amd64",
                _ => return Err(format!("Unsupported architecture: {arch:?}")),
            },
            ext = match os {
                zed::Os::Windows => ".exe",
                _ => "",
            }
        );

        let asset = release
            .assets
            .iter()
            .find(|a| a.name == asset_name)
            .ok_or_else(|| format!("No asset found matching {:?}", asset_name))?;

        let version_dir = format!("mocklet-mcp-{}", release.version);
        let binary_path = format!("{version_dir}/{asset_name}");

        if !fs::metadata(&binary_path).map_or(false, |stat| stat.is_file()) {
            fs::create_dir_all(&version_dir)
                .map_err(|e| format!("failed to create directory {version_dir}: {e}"))?;

            zed::download_file(
                &asset.download_url,
                &binary_path,
                zed::DownloadedFileType::Uncompressed,
            )
            .map_err(|e| format!("failed to download mocklet-mcp: {e}"))?;

            zed::make_file_executable(&binary_path)
                .map_err(|e| format!("failed to make mocklet-mcp executable: {e}"))?;
        }

        let mut env = vec![];
        if let Ok(settings) = zed::settings::ContextServerSettings::for_project("mocklet", project) {
            if let Some(user_settings) = settings.settings {
                if let Some(obj) = user_settings.as_object() {
                    for (k, v) in obj {
                        if let Some(val_str) = v.as_str() {
                            env.push((k.clone(), val_str.to_string()));
                        }
                    }
                }
            }
        }

        Ok(zed::Command {
            command: binary_path,
            args: vec![],
            env,
        })
    }
}

zed::register_extension!(MockletExtension);
