# Resume after restart

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-059-FIXED-ASSET-DISPOSAL-HANDOFF.md) · [Source trace](../../BATCH-059-SOURCE-TRACE.md).

**Scope and design owners:** [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) · [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md) · [RUNTIME-DESIGN.md](../../../rust/crates/platform/runtime/RUNTIME-DESIGN.md)

**Typed input / prestate:** SealedDraftRef, DeviceGeneration, LocalSchema

**Decision / exact output:** Original draft payload and revision

**Qualification and no-effect condition:** Corrupt payload quarantines instead of creating ID

**Legacy compatibility:** Retain older drafts through explicit adapter

## Acceptance cases

### B059-qual-resume-after-restart-01: control

Run the typed scenario and confirm its exact output and absence of inferred owner effects.

### B059-qual-resume-after-restart-02: scope

Substitute a different asset, component, Book, buyer, currency or period with similar displayed values; verify no unintended match or disclosure.

### B059-qual-resume-after-restart-03: weak-proof

Use estimate, approval, labels, attachment, provider notice or journal-shaped data for the required owner proof; keep pending or refuse.

### B059-qual-resume-after-restart-04: cut-and-amount

Use a stale basis, closed cut, missing amount, equality or one minor-unit variance as applicable; never silently allocate or backdate.

### B059-qual-resume-after-restart-05: identity

Replay a scoped command then change its digest; no duplicate retirement, allocation, document or posting.

### B059-qual-resume-after-restart-06: race

Execute conflicting amendments, dispositions or allocations in both orders and compare actual durable revisions.

### B059-qual-resume-after-restart-07: interrupted

Separate interruption before durable mutation from after possible commit; use same scoped operation identity for recovery.

### B059-qual-resume-after-restart-08: legacy

Reproduce pinned legacy shapes and labels; do not silently adopt their evidence as stronger proof.

### B059-qual-resume-after-restart-09: owner-isolation

Prove custody, Ledger posting, buyer balance, payment, fees and tax classification do not change absent their own qualified facts.
