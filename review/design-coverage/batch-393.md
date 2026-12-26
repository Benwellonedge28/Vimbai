

# Batch 393 continuation checkpoint

Contributor: Codex, unclaimed local draft under AGENTS.md section 8. Source is Vimbai main `0801fdb6807c99f985a6a8ace878cf9de42345c6`, checked after a fast-forward pull. Root AGENTS.md is the only tracked instruction file. Open PRs 92 and 93 concern dependencies. The design continues the verified Batch 392 ZIP. The existing Book access and sync files remain the authoritative draft locations for their responsibilities.

| Source | Work-package supplement | Readiness |
|---|---|---|
| `rust/crates/adapters/database/src/shared.rs` | [Specification](../../docs/architecture/book-sync-at-scale.md) | D2 candidate |
| `rust/crates/platform/tenancy/src/organisation.rs` | [Specification](../../docs/architecture/book-access-and-navigation.md) | D2 candidate |

The Book access supplement identifies organisation and standalone membership, one-way attachment, device authorization and policy changes that advance revisions. Ordinary sync watermark and display-only writes leave revisions unchanged. The sync supplement defines the checked pure revision planner and integrates policy into the provider lock order. The owner's two tenancy decisions are preserved.

Verified seven fixed planner examples and 1,024 combinations of selected fields and maximum-value fields in a local reference fixture. Section 14 check, design path links, pinned repo snapshot, preserved previous paths, per-file SHA-256 and archive CRC are independently verified. This is design validation, with no Rust, PostgreSQL, SQLite or runtime tests, no preflight and no source changes or PR.

Next dependency is exact authority row and mutation port definition with a complete writer audit, including identity and policy publication, bootstrap/import and provider migration. Provider/runtime procedures remain D2, and no freeze is claimed. Revalidate source base and work claim before applying the design.
