"""Lightweight zero-dependency Python SDK for FireCraft CLI & MCP JSON-RPC 2.0."""

from __future__ import annotations

import json
import subprocess
from pathlib import Path
from typing import Any


class FireCraftError(RuntimeError):
    """Raised when the FireCraft MCP/CLI process returns an error."""


class FireCraftClient:
    """Synchronous stdio JSON-RPC 2.0 client for `firecraft mcp`."""

    def __init__(self, binary: str | Path = "firecraft", cwd: str | Path | None = None) -> None:
        self.binary = str(binary)
        self.cwd = str(cwd) if cwd is not None else None
        self._proc: subprocess.Popen[str] | None = None
        self._next_id = 1

    def __enter__(self) -> FireCraftClient:
        self.connect()
        return self

    def __exit__(self, *_: object) -> None:
        self.close()

    def connect(self) -> dict[str, Any]:
        if self._proc is None:
            self._proc = subprocess.Popen(
                [self.binary, "mcp"],
                stdin=subprocess.PIPE,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
                cwd=self.cwd,
            )
        return self.request("initialize", {"protocolVersion": "2024-11-05"})

    def close(self) -> None:
        if self._proc is not None:
            if self._proc.stdin:
                self._proc.stdin.close()
            self._proc.wait(timeout=5)
            self._proc = None

    def request(self, method: str, params: dict[str, Any] | None = None) -> dict[str, Any]:
        if self._proc is None or self._proc.stdin is None or self._proc.stdout is None:
            raise FireCraftError("FireCraftClient is not connected; call connect() or use `with`")
        req_id = self._next_id
        self._next_id += 1
        payload: dict[str, Any] = {"jsonrpc": "2.0", "id": req_id, "method": method}
        if params is not None:
            payload["params"] = params
        self._proc.stdin.write(json.dumps(payload) + "\n")
        self._proc.stdin.flush()
        line = self._proc.stdout.readline()
        if not line:
            stderr = self._proc.stderr.read() if self._proc.stderr else ""
            raise FireCraftError(f"FireCraft MCP closed stdout unexpectedly: {stderr.strip()}")
        resp = json.loads(line)
        if "error" in resp:
            raise FireCraftError(f"MCP error {resp['error'].get('code')}: {resp['error'].get('message')}")
        return resp.get("result", {})

    def list_tools(self) -> list[dict[str, Any]]:
        return self.request("tools/list").get("tools", [])

    def call_tool(self, name: str, arguments: dict[str, Any] | None = None) -> dict[str, Any]:
        return self.request("tools/call", {"name": name, "arguments": arguments or {}})

    def apply(self, command: str) -> dict[str, Any]:
        return self.call_tool("apply", {"command": command})

    def script(self, commands: list[str]) -> dict[str, Any]:
        return self.call_tool("script", {"commands": commands})

    def info(self) -> dict[str, Any]:
        return self.call_tool("info", {})

    def export(self, output: str | Path) -> dict[str, Any]:
        return self.call_tool("export", {"output": str(output)})
