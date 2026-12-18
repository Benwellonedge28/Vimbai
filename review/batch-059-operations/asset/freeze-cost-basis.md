# Freeze cost basis

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-059-FIXED-ASSET-DISPOSAL-HANDOFF.md) · [Source trace](../../BATCH-059-SOURCE-TRACE.md).

**Scope and design owners:** [ASSETS-DESIGN.md](../../../rust/crates/domains/assets/ASSETS-DESIGN.md) · [disposal_groups.rs.md](../../../rust/crates/domains/assets/src/disposal_groups.rs.md) · [fixed_assets_register.rs.md](../../../rust/crates/domains/assets/src/fixed_assets_register.rs.md)

**Typed input / prestate:** OriginalCostLotRefs, Scope, AccountingCut

**Decision / exact output:** Qualified cost USD1000

**Qualification and no-effect condition:** No carrying inference from sale estimate

**Legacy compatibility:** Retain cost and source lots

## Acceptance cases

### B059-asset-freeze-cost-basis-01: control

Run the typed scenario and confirm its exact output and absence of inferred owner effects.

### B059-asset-freeze-cost-basis-02: scope

Substitute a different asset, component, Book, buyer, currency or period with similar displayed values; verify no unintended match or disclosure.

### B059-asset-freeze-cost-basis-03: weak-proof

Use estimate, approval, labels, attachment, provider notice or journal-shaped data for the required owner proof; keep pending or refuse.

### B059-asset-freeze-cost-basis-04: cut-and-amount

Use a stale basis, closed cut, missing amount, equality or one minor-unit variance as applicable; never silently allocate or backdate.

### B059-asset-freeze-cost-basis-05: identity

Replay a scoped command then change its digest; no duplicate retirement, allocation, document or posting.

### B059-asset-freeze-cost-basis-06: race

Execute conflicting amendments, dispositions or allocations in both orders and compare actual durable revisions.

### B059-asset-freeze-cost-basis-07: interrupted

Separate interruption before durable mutation from after possible commit; use same scoped operation identity for recovery.

### B059-asset-freeze-cost-basis-08: legacy

Reproduce pinned legacy shapes and labels; do not silently adopt their evidence as stronger proof.

### B059-asset-freeze-cost-basis-09: owner-isolation

Prove custody, Ledger posting, buyer balance, payment, fees and tax classification do not change absent their own qualified facts.
