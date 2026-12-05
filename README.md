# Mocklet for Zed

Connects Zed's Agent Panel to [Mocklet](https://mocklet.io) through the
[Mocklet MCP server](https://github.com/mocklet/mcp). Ask the agent to turn a
HAR recording into a template, spawn a mock from it, list your mocks or look at
their traffic, without leaving the editor.

Tools available to the agent:

| Tool | What it does |
|---|---|
| `mocklet_validate_har` | check a HAR file before uploading it |
| `mocklet_create_template` | create a template from a HAR file |
| `mocklet_upload_template_revision` | add a new revision to a template |
| `mocklet_list_templates` | list templates in the workspace |
| `mocklet_spawn_mock` | start a mock from a template |
| `mocklet_create_mock` / `mocklet_delete_mock` | manage mocks |
| `mocklet_list_mocks` | list mocks and their URLs |
| `mocklet_get_mock_stats` | request counts, matched endpoints and unmatched calls |

## Install

Open the command palette, run **zed: extensions**, search for **Mocklet** and
click **Install**. On first use the extension downloads the `mocklet-mcp`
release for your platform from GitHub (macOS and Linux on x64 and arm64,
Windows on x64) and keeps it up to date; without network access it uses the
last installed version.

## Configure

The server needs a Mocklet service token:

```shell
mocklet auth login
mocklet auth service-token issue
```

Paste it in the configuration dialog Zed opens after installing, or add it to
your settings (`zed: open settings`):

```json
{
  "context_servers": {
    "mocklet": {
      "settings": {
        "MOCKLET_SERVICE_TOKEN": "your-service-token"
      }
    }
  }
}
```

`MOCKLET_API_URL` defaults to `https://mocklet.io`; set it only for a
self-hosted Mocklet. No other settings are passed to the server.

## Troubleshooting

Run **zed: open log** and look for lines mentioning `mocklet`. A missing or
expired token shows up there as an authentication error from the server.

## Development

```shell
cargo test
cargo clippy --target wasm32-wasip2 -- -D warnings
```

Then **zed: install dev extension** and select this directory.

Developed on [GitLab](https://gitlab.com/keystr0ke/mocklet-zed) and mirrored
to [GitHub](https://github.com/mocklet/mcp-zed). MIT licensed.
