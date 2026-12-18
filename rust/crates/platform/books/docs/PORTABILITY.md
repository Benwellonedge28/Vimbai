# PORTABILITY

**Batch 076 implementation handoff reconciliation.** Separate scoped export/read-only open from full Book portability, device enrollment and ownership transfer; per-request output needs explicit authority. See [operation contracts](../../../../../review/BATCH-076-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-076-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md), §57. Does not replace the master or qualify runtime behavior.

## Ownership and behavior

Carry exact Book identity, history references, admitted format and encrypted custody under separate release and import authorization. Treat export, verified restore and writable promotion as different milestones.

## Acceptance and stop condition

An imported copy with valid bytes but missing current authority remains staged or read-only where separately allowed. No silent ownership transfer or split-brain writer.
