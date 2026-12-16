# AStack Baseline Audit — 2026-12-16

**Repository**: aliasfoxkde/FireCraft  
**Branch**: nightly  
**HEAD**: 532a98ef8a815b3a09e8c281ad563633ee84f303  
**Audit Date**: 2026-12-16  
**Auditor**: AStack baseline-audit skill

## Executive Summary

FireCraft is a clean-room reimplementation of Adobe Fireworks CS6 in pure Rust, with a two-tree architecture (standalone `app/` GUI and root workspace `crates/*` engine). The repository is in good shape with comprehensive documentation, active CI, and a clear roadmap toward v1.0.

## Current State

### Project Structure
- **Two-tree layout**: `app/` (standalone GUI) + root workspace (`crates/*`, `xtask/`)
- **Source boundaries**: 15+ crates (doc, engine, compose, filters, fwpng, geom, vector, etc.)
- **Documentation**: 590 markdown files across 23 directories
- **CI**: 9 GitHub Actions workflows (format, clippy, test, coverage, wasm, docs, docker, pages, release)
- **Tests**: Comprehensive test suite with coverage floor

### Quality Gates
- ✅ Format check: passing
- ✅ Clippy: passing (with warnings in web-sys dependencies)
- ✅ Tests: passing (13 tests in webexport crate)
- ✅ Docs link check: passing (442 files)
- ⚠️ Coverage: floor exists but exact percentage not measured in this audit

### Documentation
- ✅ Comprehensive README with feature list
- ✅ Roadmap documented (docs/ROADMAP.md)
- ✅ ADRs (136 decisions documented)
- ✅ Task ledger (docs/TASKS.md + docs/tasks/*)
- ✅ Planning docs (docs/planning/*)
- ✅ Feature docs (docs/features/*)
- ✅ Tutorials (docs/tutorials/*)
- ✅ Wiki (docs/wiki/*)

### Recent Work
- Docker containers published (ghcr.io/aliasfoxkde/firecraft-web, firecraft-desktop)
- Nightly branch created for experimental features
- Old release branches cleaned up
- CraftAnything documentation migrated and expanded
- AStack skills installed (.agents/skills/)

## Findings

### Strengths
1. **Comprehensive documentation**: 590 markdown files covering architecture, features, tutorials, and decisions
2. **Strong CI**: 9 workflows covering format, lint, test, coverage, wasm, docs, docker, pages, release
3. **Clear architecture**: Two-tree layout with well-defined boundaries
4. **Active development**: Recent commits show ongoing work on features, fixes, and cleanup
5. **Good tooling**: AStack skills installed, xtask commands available, comprehensive test suite

### Areas for Improvement
1. **Coverage measurement**: Exact coverage percentage not measured in this audit
2. **Web-sys warnings**: Clippy warnings in web-sys dependencies (not actionable in FireCraft code)
3. **Integration status**: AStack integrations (GitForge, Amortyx, OpenCodifier) are design references only
4. **Release cadence**: Need to establish regular release schedule

## Phased Remediation Plan

### Phase 1: Quality Baseline (Immediate)
**Objective**: Establish measured quality baseline

| Task | Scope | Acceptance | Status |
|---|---|---|---|
| Measure coverage | Run coverage tool, record baseline | Coverage percentage recorded | todo |
| Audit test suite | Identify gaps in test coverage | Test gap report | todo |
| Review CI workflows | Verify all workflows are passing | CI status report | todo |
| Check dependencies | Audit for outdated/vulnerable deps | Dependency report | todo |

### Phase 2: Documentation Polish (Week 1)
**Objective**: Ensure documentation is current and complete

| Task | Scope | Acceptance | Status |
|---|---|---|---|
| Update README | Verify feature list is current | README updated | todo |
| Review roadmap | Ensure roadmap reflects current state | Roadmap updated | todo |
| Audit tutorials | Verify tutorials match current UI | Tutorials updated | todo |
| Check ADRs | Verify ADRs are accurate | ADR audit report | todo |

### Phase 3: Code Quality (Week 2)
**Objective**: Improve code quality and maintainability

| Task | Scope | Acceptance | Status |
|---|---|---|---|
| Run AStack repo-hygiene | Audit repository structure | Hygiene report | todo |
| Run AStack doc-structure | Audit documentation structure | Doc structure report | todo |
| Review architecture | Apply AStack improve-codebase-architecture | Architecture report | todo |
| Code review | Apply AStack code-review skill | Code review report | todo |

### Phase 4: Feature Completion (Week 3-4)
**Objective**: Complete remaining v0.4.0 features

| Task | Scope | Acceptance | Status |
|---|---|---|---|
| Backend API | Validate API surface | API tests passing | todo |
| CLI | Validate CLI commands | CLI tests passing | todo |
| SDK | Validate SDK surface | SDK tests passing | todo |
| MCP | Validate MCP tools | MCP tests passing | todo |

### Phase 5: Release Preparation (Week 5)
**Objective**: Prepare v0.4.0 release

| Task | Scope | Acceptance | Status |
|---|---|---|---|
| Version bump | Update version in Cargo.toml | Version updated | todo |
| Changelog | Curate changelog | Changelog updated | todo |
| Release notes | Write release notes | Release notes drafted | todo |
| Tag release | Create v0.4.0 tag | Tag created | todo |
| Publish release | Create GitHub release | Release published | todo |

## Risk Assessment

| Risk | Impact | Likelihood | Mitigation |
|---|---|---|---|
| Coverage below target | Medium | Low | Measure baseline, set realistic target |
| Breaking changes in v0.4.0 | High | Medium | Comprehensive testing, migration guide |
| CI failures | Medium | Low | Monitor CI, fix failures promptly |
| Documentation drift | Low | Medium | Regular doc audits, automated link checks |

## Next Steps

1. **Immediate**: Measure coverage baseline and identify test gaps
2. **Week 1**: Complete documentation polish
3. **Week 2**: Run AStack skills for code quality audit
4. **Week 3-4**: Complete remaining v0.4.0 features
5. **Week 5**: Prepare and publish v0.4.0 release

## References

- [AStack Skills](../../.agents/skills/README.md)
- [Roadmap](ROADMAP.md)
- [Task Ledger](../TASKS.md)
- [Architecture Decisions](../decisions/)
- [Planning Docs](.)
