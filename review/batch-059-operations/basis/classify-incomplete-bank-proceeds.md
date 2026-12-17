# Classify incomplete bank proceeds

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-059-FIXED-ASSET-DISPOSAL-HANDOFF.md) · [Source trace](../../BATCH-059-SOURCE-TRACE.md).

**Scope and design owners:** [disposal_account.rs.md](../../../rust/crates/domains/assets/src/disposal_account.rs.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** Expected USD380, observed USD365, no fee evidence

**Decision / exact output:** Unapplied or residual USD15 under explicit match rules

**Qualification and no-effect condition:** No automatic fee, loss or capital adjustment

**Legacy compatibility:** Prior receivable and separate bank fact readable

## Acceptance cases

### B059-basis-classify-incomplete-bank-proceeds-01: control

Run the typed scenario and confirm its exact output and absence of inferred owner effects.

### B059-basis-classify-incomplete-bank-proceeds-02: scope

Substitute a different asset, component, Book, buyer, currency or period with similar displayed values; verify no unintended match or disclosure.

### B059-basis-classify-incomplete-bank-proceeds-03: weak-proof

Use estimate, approval, labels, attachment, provider notice or journal-shaped data for the required owner proof; keep pending or refuse.

### B059-basis-classify-incomplete-bank-proceeds-04: cut-and-amount

Use a stale basis, closed cut, missing amount, equality or one minor-unit variance as applicable; never silently allocate or backdate.

### B059-basis-classify-incomplete-bank-proceeds-05: identity

Replay a scoped command then change its digest; no duplicate retirement, allocation, document or posting.

### B059-basis-classify-incomplete-bank-proceeds-06: race

Execute conflicting amendments, dispositions or allocations in both orders and compare actual durable revisions.

### B059-basis-classify-incomplete-bank-proceeds-07: interrupted

Separate interruption before durable mutation from after possible commit; use same scoped operation identity for recovery.

### B059-basis-classify-incomplete-bank-proceeds-08: legacy

Reproduce pinned legacy shapes and labels; do not silently adopt their evidence as stronger proof.

### B059-basis-classify-incomplete-bank-proceeds-09: owner-isolation

Prove custody, Ledger posting, buyer balance, payment, fees and tax classification do not change absent their own qualified facts.
