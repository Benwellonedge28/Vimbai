

# Batch 394 continuation checkpoint

Contributor: Codex, unclaimed local draft under AGENTS.md section 8. Source is Vimbai main `0801fdb6807c99f985a6a8ace878cf9de42345c6`, checked after pull. Open PRs 92 and 93 concern dependencies. The verified Batch 393 ZIP is retained as the baseline. This batch uses the existing AGENTS.md section 14 architecture work-package layout.

| Source | Work-package supplement | Readiness |
|---|---|---|
| `rust/apps/api-server/src/identity.rs` | [Specification](../../docs/architecture/book-access-and-navigation.md) | D2 candidate |
| `rust/crates/adapters/database/src/lib.rs` | [Specification](../../docs/architecture/book-sync-at-scale.md) | D2 candidate |

- The Book access supplement records inspected writer families, including current role mutation result handling, in-process revocation, semantic authority commands and generic restore paths. It explicitly tracks remaining deployment writer completeness.
- The sync supplement specifies a qualified authority layout, transaction operation shape, scoped revision bindings and a no-I/O policy callback boundary. The SQL remains a specimen. Existing Book ownership, detachment retirement and sync receipt scope are preserved.

The isolated SQLite specimen passed 8 constraint refusals and 5 scoped projection cases, including former standalone membership on an attached Book, revoked organisation membership, and device/subject mismatch. The query fixture does not establish product authorization, transaction races or PostgreSQL migration. No product tests, preflight, source edits, implementation or PR.

Next close the current authority context construction and revocation ordering, qualify the writer register and provider DDL, then test actual SQLite/PostgreSQL and runtime paths. No design freeze or release claim.
