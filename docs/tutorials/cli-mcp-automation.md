# Advanced: CLI, MCP and Repeatable Automation

**Level:** Advanced · **Evidence:** Draft; run examples on the exact binary before release publication.

## Outcome

Repeat document operations from the command line or MCP server while preserving the original file.

```sh
firecraft-cli info source.fw.png
firecraft-cli convert source.fw.png copy.fw.png
firecraft-cli export source.fw.png preview.png
firecraft-cli batch ./source-pages --format webp --out ./exports
firecraft-cli mcp source.fw.png
```

Use command-specific help from the installed binary. Configure the MCP client to launch the local CLI over stdio; verify the executable and target file before granting mutation access.

## Safety and repeatability

- Work on copies and keep output paths separate from source files.
- Record app version and source SHA for repeatable jobs.
- Prefer structured arguments over shell-generated command strings.
- Check tool errors, exit codes and output existence.
- Keep secrets out of prompts/logs and re-run from a clean input to check determinism.

**Related:** [Usage](../USAGE.md) · [API, MCP & SDK](../features/API-MCP-SDK-REFERENCE.md) · [All Tools](../features/TOOLS-REFERENCE.md)
