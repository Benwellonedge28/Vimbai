# Restore original relationship edges

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-069-MANUFACTURING-JOB-COSTING-HANDOFF.md) · [Source trace](../../BATCH-069-SOURCE-TRACE.md).

**Scope and design owners:** [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) · [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md) · [RUNTIME-DESIGN.md](../../../rust/crates/platform/runtime/RUNTIME-DESIGN.md)

**Typed input / prestate:** ArchiveDigest, LotEdgeSet, IssueRefs, DispositionRefs

**Decision / exact output:** Exact original production lineage reconstructed

**Qualification and no-effect condition:** No matching by SKU label or amount

**Legacy compatibility:** Preserve native IDs and past cuts

## Acceptance cases

### B069-qual-restore-original-relationship-edges-01: control

Run exact scoped job and evidence cut; verify physical, allocation-equivalent and money outcomes independently.

### B069-qual-restore-original-relationship-edges-02: scope

Swap work order, Book, location, product, lot, UOM, quality revision or currency while retaining similar labels. No unsafe join or mutation.

### B069-qual-restore-original-relationship-edges-03: weak-proof

Substitute reservation, production observation, inspection draft, standard estimate or projected total for required authority. Keep stages separate.

### B069-qual-restore-original-relationship-edges-04: boundary

Exercise zero or missing quantities, one-unit/one-minor-unit mismatch, or incomplete completion basis as applicable. No inferred yield or plug.

### B069-qual-restore-original-relationship-edges-05: replay

Replay original operation then change its digest. Verify no duplicate physical movement, cost charge, quality acceptance or posting.

### B069-qual-restore-original-relationship-edges-06: interleaving

Reorder issue, labor qualification, output, rework, or approved allocation; verify durable revisions, exact cuts and no double use.

### B069-qual-restore-original-relationship-edges-07: interruption

Interrupt before and after possible commit; recover through the same owner and original scoped operation, never a successor ID to guess.

### B069-qual-restore-original-relationship-edges-08: legacy

Preserve existing job/projection/detail routes, fields, owner cuts and arithmetic; old completion-like labels do not confer new authority.

### B069-qual-restore-original-relationship-edges-09: no-external-effect

Verify no assumption of inventory arrival from cost, no wage payment, supplier action, automatic sale or posted journal.
