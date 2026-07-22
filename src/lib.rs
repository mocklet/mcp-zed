use zed_extension_api as zed;

struct MockletExtension;

impl zed::Extension for MockletExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        context_server_id: &zed::ContextServerId,
        _project: &zed::Project,
    ) -> zed::Result<zed::Command> {
        // We only support the mocklet server defined in extension.toml
        if context_server_id.as_ref() == "mocklet" {
            Ok(zed::Command {
                command: "mocklet-mcp".to_string(),
                args: vec![],
                env: vec![],
            })
        } else {
            Err(format!("Unknown context server ID: {}", context_server_id))
        }
    }
}

zed::register_extension!(MockletExtension);
