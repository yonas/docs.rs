# Security Requirements — harness.rs Ecosystem

## Plugin trust model (DOC-035)
The plugin system is the largest attack surface in the ecosystem.
Until DOC-035 is resolved and ratified, apply conservative defaults:

- First-party harnesses (in the harness.rs org): trusted
- Community plugins: untrusted until reviewed
- Unknown plugins: untrusted

WASM plugins run in a sandboxed environment. FFI plugins do not.
Never load an FFI plugin from an untrusted source without explicit
user acknowledgement in the application's manifest.

## Capability permissions
A plugin may only access capabilities it has declared in its manifest.
A plugin that attempts to read or write capabilities it has not declared
is a security violation — reject it at load time with a typed error.

## Secrets and credentials
- NEVER log secrets, tokens, API keys, or credentials at any level
- NEVER include secrets in error messages (including help text)
- Config harness must redact sensitive fields in its meta output
- Use `secrecy::Secret<T>` for sensitive values in memory

## Ceremony signatures
Ceremony TOML files contain SHA256 signatures. The CLI verifies these
before advancing a document. Signature verification is not optional and
cannot be bypassed by a flag or environment variable.

## Dependency hygiene
- Run `cargo audit` before every release
- Pin transitive dependencies in lockfiles for binary crates
- Library crates specify minimum compatible versions, not exact versions
- Any dependency with a known CVE blocks release until patched or replaced

## Generated code
- Generated files must never contain secrets or environment-specific values
- engine.rs must never read environment variables during code generation
- Template expansion must not allow arbitrary code execution

## IMPORTANT
- Security issues go through a private disclosure process, not public issues
- Any change to the plugin loading path requires a DEC- entry and review
- The `ceremony` stage is required for any change to security-critical
  boundaries: plugin ABI, capability permission model, signing keys
