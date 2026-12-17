# Stage balanced disposal intent

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-059-FIXED-ASSET-DISPOSAL-HANDOFF.md) · [Source trace](../../BATCH-059-SOURCE-TRACE.md).

**Scope and design owners:** [disposal_account.rs.md](../../../rust/crates/domains/assets/src/disposal_account.rs.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** Receivable380, accumulation700, cost1000, gain80, AccountingPolicyRev

**Decision / exact output:** Exact debit receivable380 and accumulation700, credit asset1000 and gain80

**Qualification and no-effect condition:** Require qualified disposal, approved account mapping and authorized cut

**Legacy compatibility:** No direct mutation of Ledger Core

## Acceptance cases

### B059-basis-stage-balanced-disposal-intent-01: control

Run the typed scenario and confirm its exact output and absence of inferred owner effects.

### B059-basis-stage-balanced-disposal-intent-02: scope

Substitute a different asset, component, Book, buyer, currency or period with similar displayed values; verify no unintended match or disclosure.

### B059-basis-stage-balanced-disposal-intent-03: weak-proof

Use estimate, approval, labels, attachment, provider notice or journal-shaped data for the required owner proof; keep pending or refuse.

### B059-basis-stage-balanced-disposal-intent-04: cut-and-amount

Use a stale basis, closed cut, missing amount, equality or one minor-unit variance as applicable; never silently allocate or backdate.

### B059-basis-stage-balanced-disposal-intent-05: identity

Replay a scoped command then change its digest; no duplicate retirement, allocation, document or posting.

### B059-basis-stage-balanced-disposal-intent-06: race

Execute conflicting amendments, dispositions or allocations in both orders and compare actual durable revisions.

### B059-basis-stage-balanced-disposal-intent-07: interrupted

Separate interruption before durable mutation from after possible commit; use same scoped operation identity for recovery.

### B059-basis-stage-balanced-disposal-intent-08: legacy

Reproduce pinned legacy shapes and labels; do not silently adopt their evidence as stronger proof.

### B059-basis-stage-balanced-disposal-intent-09: owner-isolation

Prove custody, Ledger posting, buyer balance, payment, fees and tax classification do not change absent their own qualified facts.
