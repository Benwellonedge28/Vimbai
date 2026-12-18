# Preserve final meter reading

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-059-FIXED-ASSET-DISPOSAL-HANDOFF.md) · [Source trace](../../BATCH-059-SOURCE-TRACE.md).

**Scope and design owners:** [MAINTENANCE-DESIGN.md](../../../rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md) · [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) · [WORKFLOW-DESIGN.md](../../../rust/crates/domains/workflow/WORKFLOW-DESIGN.md)

**Typed input / prestate:** AssetId, MeterUnit, ExactReading, ObservationEvidence

**Decision / exact output:** Final recorded measurement at named cut

**Qualification and no-effect condition:** Reject unit mismatch or unsupported reset inference

**Legacy compatibility:** Retain old units and readings

## Acceptance cases

### B059-custody-preserve-final-meter-reading-01: control

Run the typed scenario and confirm its exact output and absence of inferred owner effects.

### B059-custody-preserve-final-meter-reading-02: scope

Substitute a different asset, component, Book, buyer, currency or period with similar displayed values; verify no unintended match or disclosure.

### B059-custody-preserve-final-meter-reading-03: weak-proof

Use estimate, approval, labels, attachment, provider notice or journal-shaped data for the required owner proof; keep pending or refuse.

### B059-custody-preserve-final-meter-reading-04: cut-and-amount

Use a stale basis, closed cut, missing amount, equality or one minor-unit variance as applicable; never silently allocate or backdate.

### B059-custody-preserve-final-meter-reading-05: identity

Replay a scoped command then change its digest; no duplicate retirement, allocation, document or posting.

### B059-custody-preserve-final-meter-reading-06: race

Execute conflicting amendments, dispositions or allocations in both orders and compare actual durable revisions.

### B059-custody-preserve-final-meter-reading-07: interrupted

Separate interruption before durable mutation from after possible commit; use same scoped operation identity for recovery.

### B059-custody-preserve-final-meter-reading-08: legacy

Reproduce pinned legacy shapes and labels; do not silently adopt their evidence as stronger proof.

### B059-custody-preserve-final-meter-reading-09: owner-isolation

Prove custody, Ledger posting, buyer balance, payment, fees and tax classification do not change absent their own qualified facts.
