

# Batch 397 continuation checkpoint

Codex prepared this repository-aligned local design under AGENTS.md section 8. The fast-forward pull confirmed main at `0801fdb6807c99f985a6a8ace878cf9de42345c6`. The exact Batch 396 archive and manifest were verified and used as the baseline.

| Primary source | Work-package supplement | Readiness |
|---|---|---|
| `rust/apps/api-server/src/identity.rs` | [Supplement](../../docs/architecture/book-sync-at-scale.md) | D2 candidate |
| `rust/crates/platform/identity/src/jose.rs` | [Supplement](../../docs/architecture/book-access-and-navigation.md) | D2 candidate |

The verifier supplement defines a distinct first-party profile, which accepts keys from a qualified deployment snapshot. The proposed initial ES256 algorithm aligns with the existing locked P-256 verification dependency. Scheme, dependency and custodian approvals remain outstanding. The issuance supplement imposes durable session commit before signing and a live key fence during sync admission and receipt access. A release after commit does not establish authorization at the engine.

Inspection found legacy audit handling that stores a raw MFA code. Protected qualification requires redaction across all contributing factor paths and auditable completion evidence. The runtime code remains unchanged in this design-only milestone.

The isolated key resolver reached D4 and passed 16 synthetic reference cases. The integrated signer and verifier, custody and publication controls, route negotiation, durable issuance and provider fences remain D2. The ZIP checks include CRC and digest verification for every entry, retained history, design structure and new links. Vimbai runtime tests, cryptographic conformance, preflight and design freeze have not been performed. No PR or repository change.

Next dependency group covers durable key fence representation and admission ordering across qualifying database backends. It precedes hosted and local runtime conformance.
