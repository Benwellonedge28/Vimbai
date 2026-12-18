# Compute pre-cost gain candidate

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-059-FIXED-ASSET-DISPOSAL-HANDOFF.md) · [Source trace](../../BATCH-059-SOURCE-TRACE.md).

**Scope and design owners:** [disposal_account.rs.md](../../../rust/crates/domains/assets/src/disposal_account.rs.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** Qualified USD380 proceeds, USD300 carrying

**Decision / exact output:** USD80 candidate gain before separate costs

**Qualification and no-effect condition:** No booking from arithmetic alone

**Legacy compatibility:** Maintain gain report category and legacy references

## Acceptance cases

### B059-basis-compute-pre-cost-gain-candidate-01: control

Run the typed scenario and confirm its exact output and absence of inferred owner effects.

### B059-basis-compute-pre-cost-gain-candidate-02: scope

Substitute a different asset, component, Book, buyer, currency or period with similar displayed values; verify no unintended match or disclosure.

### B059-basis-compute-pre-cost-gain-candidate-03: weak-proof

Use estimate, approval, labels, attachment, provider notice or journal-shaped data for the required owner proof; keep pending or refuse.

### B059-basis-compute-pre-cost-gain-candidate-04: cut-and-amount

Use a stale basis, closed cut, missing amount, equality or one minor-unit variance as applicable; never silently allocate or backdate.

### B059-basis-compute-pre-cost-gain-candidate-05: identity

Replay a scoped command then change its digest; no duplicate retirement, allocation, document or posting.

### B059-basis-compute-pre-cost-gain-candidate-06: race

Execute conflicting amendments, dispositions or allocations in both orders and compare actual durable revisions.

### B059-basis-compute-pre-cost-gain-candidate-07: interrupted

Separate interruption before durable mutation from after possible commit; use same scoped operation identity for recovery.

### B059-basis-compute-pre-cost-gain-candidate-08: legacy

Reproduce pinned legacy shapes and labels; do not silently adopt their evidence as stronger proof.

### B059-basis-compute-pre-cost-gain-candidate-09: owner-isolation

Prove custody, Ledger posting, buyer balance, payment, fees and tax classification do not change absent their own qualified facts.
