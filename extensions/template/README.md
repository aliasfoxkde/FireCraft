# FireCraft Extension Package Template

This directory is the clean-room starting point for documenting an optional
FireCraft extension. It contains the current, validated package metadata
contract and the authoring checklist. Copy this directory to begin a package;
replace the example identity and capability declarations with the minimum
needed by your workflow.

## Current boundary

The manifest is descriptive metadata. It does not authorize capabilities,
provide a sandbox, or load executable code. FireCraft's production app has not
yet converged on the canonical `engine::Session` and command registry, so this
template intentionally does not invent a parallel extension operation API.
Executable extensions must wait for the reviewed SDK and host dispatch contract.

## Author checklist

1. Choose a stable reverse-domain `id`; do not change it after publication.
2. Keep `default_enabled` false. Installation must not activate a package.
3. Declare only capabilities the documented workflow needs.
4. List only targets on which the package has been verified.
5. Describe actual behavior, data read or changed, network destinations, and
   known limitations in the eventual package documentation.
6. Write new implementation code from FireCraft's own specification. Do not
   copy code, assets, or algorithms from reference projects.
7. Before executable packages are accepted, add package-specific tests, an
   accessibility review, provenance/license records, and screenshots captured
   from the exact build that implements the described behavior.

## Manifest validation

The schema is implemented by the side-effect-free `extensions` crate. Validate
it from the repository root with:

```sh
cargo test -p extensions --offline
```

When the SDK is approved, this template will gain a minimal working extension,
local package build/verification commands, compatibility guidance, and an
end-to-end example that exercises the same public operations as built-ins.
