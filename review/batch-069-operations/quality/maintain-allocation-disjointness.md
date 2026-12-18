# Maintain allocation disjointness

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-069-MANUFACTURING-JOB-COSTING-HANDOFF.md) · [Source trace](../../BATCH-069-SOURCE-TRACE.md).

**Scope and design owners:** [MAINTENANCE-DESIGN.md](../../../rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md) · [STOCK_QUALITY_DOCUMENTS.md](../../../rust/apps/api-server/docs/documents/operational/STOCK_QUALITY_DOCUMENTS.md) · [QUALITY-MANAGEMENT.md](../../../rust/crates/domains/audit/docs/QUALITY-MANAGEMENT.md)

**Typed input / prestate:** JobCut, FinishedSet, ScrapEquivalentProof, WIPEquivalentProof

**Decision / exact output:** Independent qualified sets with nonoverlap

**Qualification and no-effect condition:** Equivalent total cannot substitute for provenance

**Legacy compatibility:** Keep earlier independent counts

## Acceptance cases

### B069-quality-maintain-allocation-disjointness-01: control

Run exact scoped job and evidence cut; verify physical, allocation-equivalent and money outcomes independently.

### B069-quality-maintain-allocation-disjointness-02: scope

Swap work order, Book, location, product, lot, UOM, quality revision or currency while retaining similar labels. No unsafe join or mutation.

### B069-quality-maintain-allocation-disjointness-03: weak-proof

Substitute reservation, production observation, inspection draft, standard estimate or projected total for required authority. Keep stages separate.

### B069-quality-maintain-allocation-disjointness-04: boundary

Exercise zero or missing quantities, one-unit/one-minor-unit mismatch, or incomplete completion basis as applicable. No inferred yield or plug.

### B069-quality-maintain-allocation-disjointness-05: replay

Replay original operation then change its digest. Verify no duplicate physical movement, cost charge, quality acceptance or posting.

### B069-quality-maintain-allocation-disjointness-06: interleaving

Reorder issue, labor qualification, output, rework, or approved allocation; verify durable revisions, exact cuts and no double use.

### B069-quality-maintain-allocation-disjointness-07: interruption

Interrupt before and after possible commit; recover through the same owner and original scoped operation, never a successor ID to guess.

### B069-quality-maintain-allocation-disjointness-08: legacy

Preserve existing job/projection/detail routes, fields, owner cuts and arithmetic; old completion-like labels do not confer new authority.

### B069-quality-maintain-allocation-disjointness-09: no-external-effect

Verify no assumption of inventory arrival from cost, no wage payment, supplier action, automatic sale or posted journal.
