#!/usr/bin/env bash
set -euo pipefail

# Safely configures Epidemic Sound MCP with your MCP Server API Key (hidden input).
# Never echoes the key or stores it in this repository.

CONFIG_PATH="${HOME}/.gemini/config/mcp_config.json"

if [ ! -f "${CONFIG_PATH}" ]; then
  echo "Error: ${CONFIG_PATH} not found." >&2
  exit 1
fi

printf "Paste your Epidemic Sound MCP Server API Key (input hidden): "
read -rs API_KEY
echo ""

if [ -z "${API_KEY}" ]; then
  echo "Error: API key cannot be empty." >&2
  exit 1
fi

EPIDEMIC_KEY="${API_KEY}" CONFIG_PATH="${CONFIG_PATH}" python3 - <<'PY'
import json, os

path = os.environ["CONFIG_PATH"]
key = os.environ["EPIDEMIC_KEY"].strip()

with open(path, "r", encoding="utf-8") as f:
    data = json.load(f)

data.setdefault("mcpServers", {})["epidemic-sound"] = {
    "serverUrl": "https://www.epidemicsound.com/a/mcp-service/mcp",
    "headers": {
        "Authorization": f"Bearer {key}"
    }
}

with open(path, "w", encoding="utf-8") as f:
    json.dump(data, f, indent=2)
    f.write("\n")

print("Updated epidemic-sound with Bearer API Key in", path)
PY

echo "Done! Now click Refresh on epidemic-sound in Antigravity MCP Servers."
