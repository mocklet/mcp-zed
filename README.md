# Mocklet MCP Extension for Zed

Bring the power of Mocklet directly into your Zed editor through the Model Context Protocol (MCP). This extension seamlessly integrates the Mocklet MCP server, allowing Zed's AI assistant to interact with your Mocklet configurations, API definitions, and mock environments in real-time.

## Features

- **Native Zed Integration**: Connects Zed's AI Assistant with the `mocklet-mcp` context server natively.
- **Context-Aware AI**: Allows Zed to understand and interact with your Mocklet projects effortlessly, generating mocks and resolving API context.
- **Plug-and-Play**: Install the extension, ensure the Mocklet CLI is in your path, and you're ready to go.

## Prerequisites

This extension relies on the `mocklet-mcp` executable being installed and available in your system's `PATH`.

If you haven't already, install the Mocklet CLI tools (which provide the `mocklet-mcp` binary). For example, if you are building from the Mocklet workspace:

```bash
cargo install --path path/to/mocklet-cli
```
*(Ensure that the binary is placed somewhere in your PATH, such as `~/.cargo/bin`)*

Test that the executable is accessible by running:
```bash
mocklet-mcp --help
```

## Installation

### From the Zed Marketplace (Recommended)
1. Open Zed.
2. Open the command palette (`cmd-shift-p` on Mac / `ctrl-shift-p` on Linux/Windows).
3. Search for and select **`zed: extensions`**.
4. Search for **`Mocklet MCP`** and click **Install**.

### Local Development / Manual Installation
1. Clone the Mocklet repository or download the `mocklet-zed` directory.
2. Open Zed.
3. Open the extensions page via the command palette (`zed: extensions`).
4. Click on **Install Dev Extension** and select the `mocklet-zed` directory.

## Usage

Once installed, Zed will automatically spin up the Mocklet context server when you use the AI features.

1. Open Zed's Assistant panel (`cmd-?` / `ctrl-?`).
2. The AI assistant can now utilize Mocklet's context, tools, and resources automatically.
3. You can reference specific Mocklet resources via the slash command (`/`) or by directly querying the assistant to interact with your mock configurations.

## Troubleshooting

- **Extension fails to start / Server Error**: The most common issue is that `mocklet-mcp` is not in your `PATH`. If you've just installed it, try completely restarting Zed.
- **View Logs**: Open the command palette and run `zed: open log` to view Zed's logs. Look for lines mentioning `mocklet-zed` or `mcp` for detailed error outputs.

## Publishing to the Marketplace

If you are a maintainer looking to publish or update this extension in the Zed marketplace:
1. Ensure the `version` in `extension.toml` and `Cargo.toml` are bumped appropriately.
2. Create a Pull Request to the [zed-industries/extensions](https://github.com/zed-industries/extensions) repository adding or updating the `mocklet-zed` submodule.
3. Make sure a GitHub release or tag matches the version.

## Contributing

Contributions are welcome! Please submit issues and pull requests to the main [Mocklet Repository](https://github.com/mocklet/mcp-zed).

## License

This project is licensed under the MIT License.
