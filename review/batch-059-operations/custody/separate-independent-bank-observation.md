# Separate independent bank observation

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-059-FIXED-ASSET-DISPOSAL-HANDOFF.md) · [Source trace](../../BATCH-059-SOURCE-TRACE.md).

**Scope and design owners:** [MAINTENANCE-DESIGN.md](../../../rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md) · [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) · [WORKFLOW-DESIGN.md](../../../rust/crates/domains/workflow/WORKFLOW-DESIGN.md)

**Typed input / prestate:** CaseId, Agreement USD380, BankObservationRef

**Decision / exact output:** Separate cash-observed and handover indicators

**Qualification and no-effect condition:** USD380 agreement alone cannot prove credit or payment

**Legacy compatibility:** Keep bank record and sale reference distinct

## Acceptance cases

### B059-custody-separate-independent-bank-observation-01: control

Run the typed scenario and confirm its exact output and absence of inferred owner effects.

### B059-custody-separate-independent-bank-observation-02: scope

Substitute a different asset, component, Book, buyer, currency or period with similar displayed values; verify no unintended match or disclosure.

### B059-custody-separate-independent-bank-observation-03: weak-proof

Use estimate, approval, labels, attachment, provider notice or journal-shaped data for the required owner proof; keep pending or refuse.

### B059-custody-separate-independent-bank-observation-04: cut-and-amount

Use a stale basis, closed cut, missing amount, equality or one minor-unit variance as applicable; never silently allocate or backdate.

### B059-custody-separate-independent-bank-observation-05: identity

Replay a scoped command then change its digest; no duplicate retirement, allocation, document or posting.

### B059-custody-separate-independent-bank-observation-06: race

Execute conflicting amendments, dispositions or allocations in both orders and compare actual durable revisions.

### B059-custody-separate-independent-bank-observation-07: interrupted

Separate interruption before durable mutation from after possible commit; use same scoped operation identity for recovery.

### B059-custody-separate-independent-bank-observation-08: legacy

Reproduce pinned legacy shapes and labels; do not silently adopt their evidence as stronger proof.

### B059-custody-separate-independent-bank-observation-09: owner-isolation

Prove custody, Ledger posting, buyer balance, payment, fees and tax classification do not change absent their own qualified facts.
