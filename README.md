# Mocklet MCP Extension for Zed

Bring the power of Mocklet directly into your Zed editor through the Model Context Protocol (MCP). This extension seamlessly integrates the Mocklet MCP server, allowing Zed's AI assistant to interact with your Mocklet configurations, API definitions, and mock environments in real-time.

## Open Source & Repositories

Mocklet components are developed in GitLab, with read-only mirrors maintained on GitHub for integrations and releases.

| Component | Origin (GitLab) | Mirror (GitHub) |
|-----------|-----------------|-----------------|
| **MCP Server** | [keystr0ke/mocklet-mcp](https://gitlab.com/keystr0ke/mocklet-mcp/) | [mocklet/mcp](https://github.com/mocklet/mcp) |
| **Zed Extension** | [keystr0ke/mocklet-zed](https://gitlab.com/keystr0ke/mocklet-zed/) | [mocklet/mcp-zed](https://github.com/mocklet/mcp-zed) |

---

## Features

- **Native Zed Integration**: Connects Zed's AI Assistant with the `mocklet-mcp` context server natively.
- **Context-Aware AI**: Allows Zed to understand and interact with your Mocklet projects effortlessly, generating mocks and resolving API context.
- **Plug-and-Play**: Install the extension, ensure the Mocklet CLI is in your path, and you're ready to go.

## Prerequisites

The extension will **automatically download and install** the `mocklet-mcp` binary for your platform when you first use it. You do not need to install anything manually!

*(If you are developing locally, you can still place your own `mocklet-mcp` binary in your PATH, and Zed will use it if you configure your settings accordingly, but by default it is fully plug-and-play).*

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

## Configuration (settings.json)

To point the extension to your Mocklet API backend and provide authentication, open your Zed settings (`~/.config/zed/settings.json`) and add the `settings` block for the `mocklet` context server:

```json
{
  "context_servers": {
    "mocklet": {
      "settings": {
        "MOCKLET_API_URL": "https://api.mocklet.io",
        "MOCKLET_SERVICE_TOKEN": "your_service_token_here"
      }
    }
  }
}
```

## Usage

Once installed, Zed will automatically spin up the Mocklet context server when you use the AI features.

1. Open Zed's Assistant panel (`cmd-?` / `ctrl-?`).
2. The AI assistant can now utilize Mocklet's context, tools, and resources automatically.
3. You can reference specific Mocklet resources via the slash command (`/`) or by directly querying the assistant to interact with your mock configurations.

## Troubleshooting

- **Extension fails to start / Server Error**: The most common issue is that `mocklet-mcp` is not in your `PATH`. If you've just installed it, try completely restarting Zed.
- **View Logs**: Open the command palette and run `zed: open log` to view Zed's logs. Look for lines mentioning `mocklet-zed` or `mcp` for detailed error outputs.

## Contributing

Contributions are welcome! Please submit issues and pull requests to the main [Mocklet Repository](https://github.com/mocklet/mcp-zed).

## License

This project is licensed under the MIT License.
