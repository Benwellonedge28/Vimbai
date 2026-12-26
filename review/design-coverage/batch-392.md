

# Batch 392 continuation checkpoint

Contributor: Codex, local and unclaimed preparation under AGENTS.md section 8. Source: Vimbai main `0801fdb6807c99f985a6a8ace878cf9de42345c6` after fast-forward pull. Only root AGENTS.md is tracked. Open PRs 92 and 93 concern dependencies, and open issue 70 concerns gateway dependencies; no competing work claim was found in that open set or the inspected branch names. No GitHub claim was made. The owner requested the cumulative ZIP and deferred PRs.

## Existing repository structure

The changes extend the already-indexed architecture work packages below directly under docs/architecture. Their existing repository text is retained, and the additions follow the applicable contents in AGENTS.md section 14. No new implementation or documentation hierarchy. The existing batch ZIP sections are supporting history and coverage. The accepted ADRs remain authoritative.

| Source | Design | Readiness |
|---|---|---|
| `rust/apps/api-server/src/tenancy_gate.rs` | [Specification](../../docs/architecture/book-access-and-navigation.md) | D2 candidate |
| `rust/crates/adapters/database/src/lib.rs` | [Specification](../../docs/architecture/book-sync-at-scale.md) | D2 candidate |

The isolated sync authority stamp codec is D4. Provider mutation coverage, trusted runtime transmission and release fences remain D2. This package preserves the owner-approved organisation-only access for attached Books and retirement of detachment. No platform or policy authority is moved between layers.

## Verification and application

Checked two golden frames and digests independently, all ten field/revision mutations, a scope tag change, original repository file prefixes, applicable section structure, links, current Git base and archive/manifest integrity. Rust tests, repository preflight, deployment verification and actual stale-write/restore trials have not run. Application is documentation-only after a work claim, source revalidation and applicable preflight. ZIP manifest includes the full cumulative inventory. No proposed code, migration or configuration is executable.

Open work: resolve the authority storage row layout and identify all authority-changing mutators; qualify read and write ports, authenticated transport and deployment cutover against both providers and supported runtimes. Update coverage after independently reviewing the final integration.
