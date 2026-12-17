# BOOK-IDENTITY

**Workstream:** Books. **Status:** Proposed / NotRun.  
**Design anchors:** [BOOKS-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md); [OFFLINE-SYNC-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md). These anchors identify ownership and design context; the old behaviour must be confirmed independently for the intended scope.

## What must survive

Existing Book IDs, scoped aliases, owner references and prior lineage Record any part that is absent, unsupported or unverified as such. Do not turn a historic defect into an approved guarantee.

## Evidence for switching

Compare explicit bijection of source and target IDs within each tenant; verify valid aliases keep resolving and rejected aliases stay rejected Pin the old cut/profile, candidate revision and evidence scope; use an authorized separate witness, not only the target importer's assertion. Compare the state owners' observations after privately staging the candidate.

## Stop or rollback

Any ambiguous identity leaves source authoritative; no merging by display name. Switch at most one qualified writer per scope. An old projection, backup or reader is not proof that rollback is safe after new writes. Preserve every admitted post-cut effect and current privacy/policy fence; prefer forward repair or pause if a lossless reverse mapping cannot be demonstrated.

## Readiness gate

Record original and destination identity/revision, manifest or reference proof, classification of unmatched items, reviewer, affected scope and either an eligible rollback cut or a specific forward-repair plan. This design makes no claim of repository deployment or production readiness. Safe Rust only for later implementation.
