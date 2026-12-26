

# Batch 395 continuation checkpoint

Contributor: Codex, local unclaimed preparation under AGENTS.md section 8. Source is Vimbai main `0801fdb6807c99f985a6a8ace878cf9de42345c6`, checked after a fast-forward pull. The reviewed open PRs 92 and 93 concern dependency updates. This archive continues the exact Batch 394 baseline, preserving existing architecture paths and the confirmed tenancy and detachment decisions.

| Source | Work-package supplement | Readiness |
|---|---|---|
| `rust/crates/adapters/database/src/lib.rs` | [Specification](../../docs/architecture/book-sync-at-scale.md) | D2 candidate |
| `rust/crates/platform/identity/src/accounts.rs` | [Specification](../../docs/architecture/book-access-and-navigation.md) | D2 candidate |

The access supplement specifies verified session evidence, protected credential migration and the distinction between refresh revocation and a session sign-out. The sync supplement defines ordering between push and revoke, current policy and session checks, scoped provider rows and a D4 isolated session selector. Existing source access tokens do not carry a durable session binding; no legacy session is implicitly promoted.

Validated 12 reference selector cases and three SQLite ordering scenarios using separate disposable connections: revoke first, write first, and revoke rollback. Static archive checks cover previous baseline, file hashes, CRC, new sections and links. These are design fixture checks. Production identity profile, approved session/policy consistency ownership, real provider fences and client activation remain D2. No Vimbai runtime tests, preflight, source changes, PR or design freeze.
