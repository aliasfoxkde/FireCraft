# Application Integration Contract

**Status:** Proposed reusable engineering standard for new and existing applications.  
**Applies to:** desktop, browser, mobile, server, developer tools and local-first applications.  
**Default posture:** integrations are officially supported but disabled until explicitly enabled and authorized.

## 1. Policy

Every application SHOULD be designed with an official integration surface from its first architecture pass:

1. **Application operation contract** — the canonical, typed set of useful application actions and queries.
2. **HTTP API and backend mode** — a documented, versioned HTTP interface over those operations. The network server is optional at runtime for local-first applications.
3. **SDK** — maintained, typed client libraries that call the same API contract, with a first-party SDK for the app's primary ecosystem and generated SDKs where useful.
4. **CLI** — a supported command-line client with human and machine-readable modes.
5. **MCP** — a supported Model Context Protocol server exposing safe, useful operations and context to AI hosts.
6. **Events and long-running jobs** — progress, cancellation and change notifications where the app's operations need them.

These are not five implementations of the same behavior. They are adapters over one application-operation model. The GUI, CLI, SDK, REST API and MCP server must not each contain their own business rules or mutate stored data through private shortcuts.

## 2. Separate the application contract from its transports

The architecture must distinguish four things:

- **Domain behavior:** invariants and state transitions that define what the application does.
- **Application operations:** typed use cases, queries and mutations, with stable IDs, input schemas, output schemas, errors and authorization requirements.
- **Integration policy:** authentication, authorization, scopes, resource ownership, quotas, audit and confirmation requirements.
- **Transports:** in-process calls, HTTP, CLI, SDK and MCP.

The operation contract is authoritative. A transport validates its wire input, establishes the principal and request context, checks policy, calls the operation, and maps the typed result to its protocol. It must not reimplement business rules.

A desktop app may call the operation interface in process. Its optional local API server, MCP stdio process and CLI adapter may call the same interface or an authenticated local daemon. A hosted app deploys the same operation interface behind its remote API server. Do not force a local-only app to depend on an always-running cloud backend.

## 3. Canonical operation contract

Every externally exposed operation must define:

- stable operation ID and human-readable description;
- read or mutation classification;
- typed input and output schema;
- resource types and resource-level authorization checks;
- required scopes/capabilities;
- validation and typed error codes;
- idempotency/retry behavior for mutations;
- expected duration, progress and cancellation semantics;
- side effects, data retention and audit classification;
- compatibility and deprecation policy.

Use domain IDs rather than array indexes or UI coordinates. Avoid exposing database tables, internal Rust types, egui state or file-system implementation details as public wire contracts.

The operation interface is not a generic execute-string/JSON escape hatch for arbitrary code. Commands should be named, schema-validated, explicitly authorized and limited to the application's supported capabilities.

## 4. API and backend

### 4.1 HTTP contract

- Prefer a documented REST-style HTTP API for stable resource reads and mutations.
- Maintain an OpenAPI contract and validate it in CI. OpenAPI is the machine-readable source for endpoint discovery, request/response schemas, generated documentation and SDK generation.
- Version breaking contract changes explicitly (for example /v1). Adding optional fields may be compatible; removing/renaming fields, changing meaning, or narrowing accepted values requires a versioning/deprecation decision.
- Use stable typed errors and consistent request IDs. Document pagination, filters, limits, retry behavior and rate limits.
- Use an Idempotency-Key or equivalent for retryable mutations that create or replace state.
- For long-running operations, return a job/task identity with status, progress, cancellation policy and final result. Do not hold one HTTP request open indefinitely.
- Provide a minimum health/readiness and capability-discovery surface without exposing user data or secrets.
- Publish event streams or signed webhooks only where external consumers need changes without polling. Authenticate and authorize subscriptions separately.

Use the currently supported OpenAPI specification version deliberately. At the time this standard was prepared, OpenAPI 3.2.1 was the current published version; consumers and generators must be tested before upgrading the contract version.

### 4.2 Local-first applications

Network listeners are **off by default**.

- The UI and in-process SDK do not need an HTTP server just to call application operations.
- Local CLI can invoke the operation contract directly or connect to an explicitly enabled local daemon.
- A local MCP integration should prefer stdio launched by the host. Do not start a background network listener merely because MCP support exists. Stdio inherits the launched process's OS permissions and is not itself a sandbox; apply the same operation scopes and approved filesystem-root restrictions.
- When the user explicitly enables local HTTP integration, bind only to loopback (127.0.0.1 and/or ::1), not all interfaces.
- Require a high-entropy, revocable, process- or installation-scoped credential even on loopback. Do not treat loopback as authorization.
- Validate Origin and Host, reject unexpected origins, constrain CORS to configured clients, and defend against DNS rebinding and cross-origin browser requests.
- Show which integration is enabled, what it can access, how to revoke it, and whether it is currently connected.
- Disabling the endpoint must stop the listener and revoke local tokens. Do not silently re-enable it after upgrades or configuration migrations.

### 4.3 Hosted or remote applications

Remote API mode requires:

- TLS for all external traffic;
- an established OAuth 2.0 / OpenID Connect authorization server or identity provider;
- the API/MCP server acting as a resource server that validates tokens, rather than inventing its own sign-in/token protocol;
- resource/audience-bound tokens, minimum scopes, short token lifetimes and revocation;
- object/resource-level authorization on every request, not just a role check at login;
- tenant/workspace isolation where the product has multiple users or tenants;
- rate, size, concurrency and execution quotas;
- security audit logs that omit credentials and minimize sensitive payloads.

Use OAuth security best practice. Public/native clients use Authorization Code with PKCE (S256) where applicable. Public-client refresh tokens must be sender-constrained or rotated. Avoid implicit and password grants. A CLI may use a device authorization flow where the environment is genuinely unsuitable for browser-based authorization; do not use the device flow as an excuse to weaken verification or consent.

The application API should publish protected-resource metadata for discoverable OAuth integrations where appropriate. The application should normally integrate with an established identity provider rather than become a home-grown authorization server.

## 5. Authentication, authorization and consent

Authentication answers **who is calling**. Authorization answers **what that caller may do**. They are separate decisions.

### 5.1 Integration identities

- Give each integration/client a separate identity and grant. Do not reuse a single global API key for every SDK, CLI, MCP host and agent.
- Display the client name, installation/user identity, requested scopes, resource scope and expiry/revocation behavior at consent time.
- Store local credentials in the OS credential manager/keyring where available. Remote refresh tokens must use secure storage appropriate to the host.
- Never place credentials in source control, logs, telemetry, URLs, shell history or crash dumps.
- Support revoking one integration without invalidating every other integration.

### 5.2 Least privilege

Start with narrow scopes such as:

- app:discover
- documents:read
- documents:write
- assets:read
- assets:write
- exports:create
- jobs:read
- jobs:cancel
- settings:read
- settings:write
- admin:manage-integrations

These are examples, not a mandatory universal vocabulary. Each application defines resource-appropriate scopes. Default to read-only access; require explicit opt-in for mutation scopes. Do not issue wildcard/admin grants as the default.

Authorization must be enforced inside the trusted operation execution path for every resource identifier. Client-side hiding, tool descriptions and MCP annotations are not security controls.

### 5.3 High-impact actions

Require a policy check and, where configured, a user confirmation or approval step for destructive or externally visible operations such as deleting projects, overwriting originals, changing credentials, installing code, publishing content, sending messages, spending money or changing account/tenant settings.

Support dry-run/preview when feasible. Bind approval to the exact action, target and parameters; do not let an agent obtain approval for one operation and mutate a different target afterward.

### 5.4 Filesystem and local machine access

- Expose application-owned resources by opaque IDs where possible.
- If integrations need paths, enforce explicit read/write root grants and canonical path checks, including symlink and traversal handling.
- Never allow a remote integration to access arbitrary host paths.
- Do not provide arbitrary shell, process execution or unrestricted file access as a generic tool.
- Explain any operating-system permission escalation and require separate consent.

## 6. SDK

The SDK is an official supported product surface, not a thin unversioned example.

- Maintain stable typed models, request options, typed errors, pagination, auth providers and retry behavior.
- Provide one first-party SDK for the primary app ecosystem, then add languages according to demonstrated consumers.
- Generate low-level clients from OpenAPI where practical; keep ergonomic wrappers thin and covered by the same contract tests.
- Support local in-process usage only where safe and useful; network SDKs should use the documented API and supported auth.
- Include examples for discovery, auth, reading, a mutation, jobs/progress, cancellation, errors and revocation.
- Publish versioning, support windows, changelog and migration notes.
- Test each released SDK against a live contract test server for the matching API version.

Avoid generating many unmaintained SDKs merely to create a language count. Official means versioned, tested, documented, released and supported.

## 7. CLI

The CLI must use the same operations and authorization checks as the GUI and HTTP API.

Required qualities:

- documented stable command tree and exit codes;
- human-friendly default output and explicit --json machine-readable output;
- structured errors with stable codes;
- --help and examples on every command;
- dry-run/preview for supported mutations;
- progress and cancellation for long jobs;
- deterministic output where practical;
- explicit local vs remote endpoint selection;
- secure interactive login/token storage and revocation;
- no secret values echoed to terminal or logs.

Do not make scripting depend on scraping human-readable terminal output. Maintain a JSON schema or a documented stable output contract.

## 8. MCP

MCP is a first-class adapter over the same operation contract, not a parallel implementation.

- Expose well-named tools for useful actions, resources for read-only application context, and prompts only where they add reusable workflow guidance.
- Give each tool a clear input schema, output schema, description, read-only/destructive annotation and required authorization scope.
- Implement the MCP protocol version and transport supported by the app's current SDK. At the time of this standard, the stable specification is 2026-07-28; plan compatibility deliberately for older supported clients.
- Prefer **stdio** for local process-spawned integrations. Use **Streamable HTTP** for remote MCP deployments; do not start new implementations on deprecated HTTP+SSE.
- For Streamable HTTP, validate Origin on every connection. Local servers bind to loopback and implement authentication. Remote servers use the MCP authorization profile and a real OAuth resource-server design.
- Tools must call the shared operation interface. A tool must not have more authority than the authenticated grant and application policy allow.
- Mark mutating/destructive tools clearly, return typed/structured results and report partial/unsupported behavior honestly.
- Bound input sizes, result sizes, execution time, concurrency and resource access. Provide cancellation for jobs that support it.
- Test protocol conformance, authorization failures, hostile inputs, reconnect/retry behavior and tool/operation parity.

MCP tool annotations are hints to clients, not a replacement for server-side authorization, confirmation policy or domain validation.

## 9. Events, jobs and observability

Use an explicit job model for expensive import/export, rendering, indexing, batch processing and AI-assisted operations:

accepted → running → awaiting-approval (optional) → committing → succeeded | failed | cancelled

Define which states can be cancelled. Once a mutation is committed, do not report that it was cancelled. Store progress/result references with retention and authorization.

Where integrations need notifications, expose a versioned event contract with sequence/cursor semantics, delivery/retry policy and a way to recover missed changes. Webhooks must be signed, replay-protected, retry-bounded and independently revocable. Never put full private documents or credentials into event payloads by default.

Every integration request should carry a request/correlation ID and log the principal/client, operation, resource class/ID, authorization decision, duration, result and job ID where applicable. Redact credentials and avoid logging private document contents.

## 10. Threat model and minimum controls

Threat-model local and remote modes separately. At minimum test for:

- missing, invalid, expired, revoked and wrong-audience tokens;
- insufficient scopes and cross-user/cross-tenant object IDs;
- authorization bypass through CLI, MCP, SDK or a secondary endpoint;
- localhost DNS rebinding, invalid Origin/Host and over-broad CORS;
- path traversal, symlinks and out-of-root file access;
- oversized payloads, decompression bombs, deep nesting and expensive parameters;
- replayed requests, duplicate retries and conflicting concurrent writes;
- long-running work that ignores cancellation or overuses CPU/memory;
- secret leakage in logs, process arguments, crash reports and telemetry;
- MCP tool poisoning/confused-deputy scenarios and untrusted tool output;
- permission changes while sessions/jobs are active.

Use OWASP API Security Top 10 as a baseline, then add product-specific assets and abuse cases.

## 11. Official-support definition

Do not call an integration feature officially supported until it has:

- a published contract and version policy;
- user-facing enable/disable and authorization controls;
- stable installation/configuration documentation;
- SDK/CLI/MCP release and compatibility information;
- automated contract, authorization and parity tests;
- security threat-model review;
- support/error-reporting path and known limitations;
- release artifacts that include the exact integration code and dependency inventory.

## 12. Required acceptance checklist for each application

- [ ] The application has a canonical typed operation interface.
- [ ] GUI and automation call the same operations.
- [ ] HTTP/OpenAPI contract is versioned and contract-tested.
- [ ] Local server/listener is disabled by default.
- [ ] Local MCP uses explicit stdio launch or an explicitly enabled authenticated loopback endpoint.
- [ ] Remote mode uses TLS and standard OAuth/OIDC resource-server authorization.
- [ ] Every operation checks scopes and resource ownership server-side.
- [ ] Separate grants can be reviewed and revoked.
- [ ] Official SDK is released and contract-tested.
- [ ] CLI has stable JSON output, exit codes, auth and dry-run where applicable.
- [ ] MCP tools/resources have schemas, authorization, bounded execution and parity tests.
- [ ] Long jobs have progress, cancellation and commit semantics.
- [ ] Events/webhooks, where present, are authenticated and replay-protected.
- [ ] Threat tests, docs, versioning and release artifacts are complete.

## 13. Standards and current references

- [OpenAPI Specification 3.2.1](https://spec.openapis.org/oas/v3.2)
- [OAuth 2.0 Security Best Current Practice — RFC 9700](https://www.rfc-editor.org/rfc/rfc9700.html)
- [OAuth 2.0 Protected Resource Metadata — RFC 9728](https://www.rfc-editor.org/rfc/rfc9728.html)
- [OAuth 2.0 Device Authorization Grant — RFC 8628](https://datatracker.ietf.org/doc/html/rfc8628)
- [Model Context Protocol 2026-07-28 specification](https://modelcontextprotocol.io/specification/2026-07-28)
- [MCP Streamable HTTP security and transport](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/docs/specification/2026-07-28/basic/transports/streamable-http.mdx)
- [OWASP API Security Top 10](https://owasp.org/API-Security/editions/2023/en/0x11-t10/)
