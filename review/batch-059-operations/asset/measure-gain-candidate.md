# Measure gain candidate

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-059-FIXED-ASSET-DISPOSAL-HANDOFF.md) · [Source trace](../../BATCH-059-SOURCE-TRACE.md).

**Scope and design owners:** [ASSETS-DESIGN.md](../../../rust/crates/domains/assets/ASSETS-DESIGN.md) · [disposal_groups.rs.md](../../../rust/crates/domains/assets/src/disposal_groups.rs.md) · [fixed_assets_register.rs.md](../../../rust/crates/domains/assets/src/fixed_assets_register.rs.md)

**Typed input / prestate:** RecognizedConsideration USD380, Carrying USD300, no qualified costs

**Decision / exact output:** USD80 pre-cost candidate

**Qualification and no-effect condition:** Agreement alone insufficient; no Ledger effect

**Legacy compatibility:** Keep proceeds and difference separate

## Acceptance cases

### B059-asset-measure-gain-candidate-01: control

Run the typed scenario and confirm its exact output and absence of inferred owner effects.

### B059-asset-measure-gain-candidate-02: scope

Substitute a different asset, component, Book, buyer, currency or period with similar displayed values; verify no unintended match or disclosure.

### B059-asset-measure-gain-candidate-03: weak-proof

Use estimate, approval, labels, attachment, provider notice or journal-shaped data for the required owner proof; keep pending or refuse.

### B059-asset-measure-gain-candidate-04: cut-and-amount

Use a stale basis, closed cut, missing amount, equality or one minor-unit variance as applicable; never silently allocate or backdate.

### B059-asset-measure-gain-candidate-05: identity

Replay a scoped command then change its digest; no duplicate retirement, allocation, document or posting.

### B059-asset-measure-gain-candidate-06: race

Execute conflicting amendments, dispositions or allocations in both orders and compare actual durable revisions.

### B059-asset-measure-gain-candidate-07: interrupted

Separate interruption before durable mutation from after possible commit; use same scoped operation identity for recovery.

### B059-asset-measure-gain-candidate-08: legacy

Reproduce pinned legacy shapes and labels; do not silently adopt their evidence as stronger proof.

### B059-asset-measure-gain-candidate-09: owner-isolation

Prove custody, Ledger posting, buyer balance, payment, fees and tax classification do not change absent their own qualified facts.
