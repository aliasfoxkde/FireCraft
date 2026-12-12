---
name: app-integration-architecture
description: Design and audit an application's official API, SDK, CLI, and MCP integration surfaces with secure opt-in local and remote modes.
disable-model-invocation: true
---

# App integration architecture

Use this skill when creating an application, exposing automation, adding a backend/API, designing an SDK or CLI, adding MCP, or reviewing how another app integrates with it.

## First principle

All official integration surfaces must be adapters over one typed application-operation contract. GUI, HTTP API, SDK, CLI and MCP must not independently implement business rules or bypass authorization.

Read docs/standards/APP-INTEGRATION-CONTRACT.md in the target repository. It is the detailed baseline; this skill is the execution checklist.

## 1. Classify deployment modes

Decide which modes the application supports:

- **In-process/local:** no network listener; GUI and embedded callers use the application operation interface directly.
- **Local integrations:** explicit CLI, MCP stdio, or optional local daemon/HTTP endpoint.
- **Remote/server:** independently deployed API backend for authenticated remote clients and multi-user use.
- **Hybrid:** local-first app with an optional authenticated remote sync/collaboration service.

Do not equate API support with always running a server or requiring a cloud account. Network listeners remain disabled by default unless product requirements explicitly justify otherwise.

## 2. Define canonical operations

For every use case, define stable identity, typed input/output, validation, typed errors, read/write classification, authorization scopes, resource-level permission checks, idempotency, job/cancellation and audit behavior.

Do not expose arbitrary code execution or generic JSON passthrough as the universal interface. Expose application concepts, not GUI coordinates or database tables.

## 3. Build adapters

Plan the same operation set across:

- HTTP REST endpoints with a versioned OpenAPI contract;
- an official SDK with typed models/errors/auth and contract tests;
- a CLI with stable commands, JSON output, exit codes and dry-run where possible;
- MCP tools/resources/prompts with schemas and clear side-effect annotations;
- UI actions that call the same operations;
- optional event subscriptions/webhooks and background-job endpoints.

Each adapter validates protocol data and delegates. No adapter may bypass the trusted operation/policy path.

## 4. Secure opt-in modes

### Local
- No listener by default.
- MCP stdio is preferred for local agent hosts. It is a process transport, not a sandbox: restrict process permissions, operation scopes and approved file roots.
- Optional HTTP binds only to loopback, has revocable high-entropy credentials, strict Origin/Host checks and DNS-rebinding protection.
- Use OS credential storage. Do not treat localhost as permission.
- Show enablement, connected clients, granted scopes and revocation.

### Remote
- TLS required.
- Use an established OAuth/OIDC authorization server.
- Apply OAuth RFC 9700 security requirements: PKCE S256 for public authorization-code clients, no implicit/password grants, scoped and audience-bound tokens, refresh-token rotation or sender constraint for public clients.
- Publish Protected Resource Metadata (RFC 9728) where appropriate.
- Enforce resource-level authorization on every operation, including MCP and CLI calls.
- Never trust a client-side tool list as authorization.

## 5. Apply the least-privilege model

Start with read-only access. Separate read, write, export, settings and administrator permissions. High-impact changes should support dry-run and explicit approval policies. Filesystem access is scoped to explicit roots; remote callers never receive arbitrary host file access.

## 6. Verify parity and security

Create contract tests proving the same operation and outcome through UI, SDK, CLI and MCP. Test malformed input, invalid/expired/revoked tokens, wrong audience, insufficient scopes, foreign resource IDs, path traversal, localhost Origin attacks, duplicate retries, cancellation and size/time quotas.

Use MCP stdio for local integrations and Streamable HTTP for remote integrations. Check the MCP protocol revision and SDK compatibility at implementation time; do not pin to an old transport by habit.

## 7. Required design review

Before implementation, provide:

- supported deployment modes and threat model;
- canonical operations and stable IDs;
- OpenAPI/version strategy;
- SDK language and support policy;
- CLI command/output contract;
- MCP tools/resources and scopes;
- local/remote auth and consent design;
- job/event semantics;
- test matrix, rollout and rollback.

Reject designs where API, SDK, CLI and MCP contain separate business rules, or where integrations are enabled without explicit grants and revocation.
