# Allocate against disposal receivable

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-059-FIXED-ASSET-DISPOSAL-HANDOFF.md) · [Source trace](../../BATCH-059-SOURCE-TRACE.md).

**Scope and design owners:** [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md) · [RECEIVABLES-DESIGN.md](../../../rust/crates/domains/receivables/RECEIVABLES-DESIGN.md) · [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md)

**Typed input / prestate:** AllocationOp, BankCreditRevision, ReceivableRevision, USD380

**Decision / exact output:** Candidate applied once; remaining USD0 only upon AR owner admission

**Qualification and no-effect condition:** Atomic capacity and balance checks; no ledger inference

**Legacy compatibility:** Maintain separate disposal and AR IDs

## Acceptance cases

### B059-proceeds-allocate-against-disposal-receivable-01: control

Run the typed scenario and confirm its exact output and absence of inferred owner effects.

### B059-proceeds-allocate-against-disposal-receivable-02: scope

Substitute a different asset, component, Book, buyer, currency or period with similar displayed values; verify no unintended match or disclosure.

### B059-proceeds-allocate-against-disposal-receivable-03: weak-proof

Use estimate, approval, labels, attachment, provider notice or journal-shaped data for the required owner proof; keep pending or refuse.

### B059-proceeds-allocate-against-disposal-receivable-04: cut-and-amount

Use a stale basis, closed cut, missing amount, equality or one minor-unit variance as applicable; never silently allocate or backdate.

### B059-proceeds-allocate-against-disposal-receivable-05: identity

Replay a scoped command then change its digest; no duplicate retirement, allocation, document or posting.

### B059-proceeds-allocate-against-disposal-receivable-06: race

Execute conflicting amendments, dispositions or allocations in both orders and compare actual durable revisions.

### B059-proceeds-allocate-against-disposal-receivable-07: interrupted

Separate interruption before durable mutation from after possible commit; use same scoped operation identity for recovery.

### B059-proceeds-allocate-against-disposal-receivable-08: legacy

Reproduce pinned legacy shapes and labels; do not silently adopt their evidence as stronger proof.

### B059-proceeds-allocate-against-disposal-receivable-09: owner-isolation

Prove custody, Ledger posting, buyer balance, payment, fees and tax classification do not change absent their own qualified facts.
