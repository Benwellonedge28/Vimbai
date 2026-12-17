# CONCURRENCY MODEL

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md), §58. No replacement, code or runtime claim.

## Design boundary

Require expected document revision and authority generation at a publishing owner. Same scoped operation ID and digest resolves one disposition; changed digest conflicts. Recheck live output rights after pinning.

## Acceptance and refusal

Only one edit/issue wins from a shared stale base. Revoked permission stops later output; prior exact receipt needs separately authorized lookup.
