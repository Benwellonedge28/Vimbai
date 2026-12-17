# Verify independent B inspector

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-049-PURCHASE-MATCH-HANDOFF.md) · [Source trace](../../BATCH-049-SOURCE-TRACE.md).

**Scope and design owners:** [INVENTORY-DESIGN.md](../../../rust/crates/domains/inventory/INVENTORY-DESIGN.md) · [COSTING-DESIGN.md](../../../rust/crates/domains/costing/COSTING-DESIGN.md) · [DATABASE-DESIGN.md](../../../rust/crates/adapters/database/DATABASE-DESIGN.md)

**Typed input / prestate:** B four pass, exact custody and evidence

**Decision / exact output:** Four accepted under B

**Qualification and no-effect condition:** A cannot qualify B

**Legacy compatibility:** Independent source lineage

## Acceptance cases

### B049-liab-verify-independent-b-inspector-01: operation-control

Apply the exact contract input and compare its independently qualified effect or refusal to the specified control.

### B049-liab-verify-independent-b-inspector-02: delivery-not-acceptance

Substitute physical delivery or packing evidence for the operation’s prerequisite inspection/acceptance or applicable owner proof. Preserve observed custody but do not promote an unrelated stage.

### B049-liab-verify-independent-b-inspector-03: duplicate-consumption

Pre-consume the decisive quantified source slice or hold it at a newer owner revision. Do not double count, permit overmatching or alter the frozen historical read.

### B049-liab-verify-independent-b-inspector-04: split-cut

Separate qualifying receipt, document or decision from the cut by moving only its membership. Verify pre/post split measures, preserving the original snapshot and explicit gaps.

### B049-liab-verify-independent-b-inspector-05: terms-revision

Change the current unit, catalogue or price revision without changing approved historical source terms. Reproduce old basis or qualify a new approved successor; no backdating.

### B049-liab-verify-independent-b-inspector-06: bill-role-or-currency

Substitute a nominally equal wrong count, amount, scope, denomination or wrong role. Exact values cannot bridge incompatible evidence roles or missing conversions.

### B049-liab-verify-independent-b-inspector-07: partial-policy

Switch exact applicable match/acceptance policy or withhold its authority, keeping business facts invariant. No silent fallback to partial/full match or confirmation of the held amount.

### B049-liab-verify-independent-b-inspector-08: uncertain-result

Interrupt before publication and separately after a possible owner commit but before its response. Reconcile original identity or leave unresolved; no duplicate stock, bill, allocation or posting.

### B049-liab-verify-independent-b-inspector-09: legacy-and-independent-owner-proof

Exercise compatible legacy response shape, then separately inspect required owner quantities, bill or accounting states. Keep unrelated legacy totals/readbacks unqualified for the proposed operation.
