# Derive carrying value

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-059-FIXED-ASSET-DISPOSAL-HANDOFF.md) · [Source trace](../../BATCH-059-SOURCE-TRACE.md).

**Scope and design owners:** [disposal_account.rs.md](../../../rust/crates/domains/assets/src/disposal_account.rs.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** Qualified cost USD1000, depreciation USD700, impairment proof

**Decision / exact output:** USD300 when qualifying impairment is zero

**Qualification and no-effect condition:** Missing impairment evidence differs from authoritative zero

**Legacy compatibility:** Historic register display remains unchanged

## Acceptance cases

### B059-basis-derive-carrying-value-01: control

Run the typed scenario and confirm its exact output and absence of inferred owner effects.

### B059-basis-derive-carrying-value-02: scope

Substitute a different asset, component, Book, buyer, currency or period with similar displayed values; verify no unintended match or disclosure.

### B059-basis-derive-carrying-value-03: weak-proof

Use estimate, approval, labels, attachment, provider notice or journal-shaped data for the required owner proof; keep pending or refuse.

### B059-basis-derive-carrying-value-04: cut-and-amount

Use a stale basis, closed cut, missing amount, equality or one minor-unit variance as applicable; never silently allocate or backdate.

### B059-basis-derive-carrying-value-05: identity

Replay a scoped command then change its digest; no duplicate retirement, allocation, document or posting.

### B059-basis-derive-carrying-value-06: race

Execute conflicting amendments, dispositions or allocations in both orders and compare actual durable revisions.

### B059-basis-derive-carrying-value-07: interrupted

Separate interruption before durable mutation from after possible commit; use same scoped operation identity for recovery.

### B059-basis-derive-carrying-value-08: legacy

Reproduce pinned legacy shapes and labels; do not silently adopt their evidence as stronger proof.

### B059-basis-derive-carrying-value-09: owner-isolation

Prove custody, Ledger posting, buyer balance, payment, fees and tax classification do not change absent their own qualified facts.
