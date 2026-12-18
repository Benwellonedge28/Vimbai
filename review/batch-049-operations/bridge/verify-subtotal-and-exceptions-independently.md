# Verify subtotal and exceptions independently

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-049-PURCHASE-MATCH-HANDOFF.md) · [Source trace](../../BATCH-049-SOURCE-TRACE.md).

**Scope and design owners:** [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** C1 with independent warehouse and supplier owner readbacks

**Decision / exact output:** 9 eligible USD22.50 and one held USD2.50 where partial allowed

**Qualification and no-effect condition:** Same displayed amounts cannot replace source proof

**Legacy compatibility:** No change to pinned API output

## Acceptance cases

### B049-bridge-verify-subtotal-and-exceptions-independently-01: operation-control

Apply the exact contract input and compare its independently qualified effect or refusal to the specified control.

### B049-bridge-verify-subtotal-and-exceptions-independently-02: delivery-not-acceptance

Substitute physical delivery or packing evidence for the operation’s prerequisite inspection/acceptance or applicable owner proof. Preserve observed custody but do not promote an unrelated stage.

### B049-bridge-verify-subtotal-and-exceptions-independently-03: duplicate-consumption

Pre-consume the decisive quantified source slice or hold it at a newer owner revision. Do not double count, permit overmatching or alter the frozen historical read.

### B049-bridge-verify-subtotal-and-exceptions-independently-04: split-cut

Separate qualifying receipt, document or decision from the cut by moving only its membership. Verify pre/post split measures, preserving the original snapshot and explicit gaps.

### B049-bridge-verify-subtotal-and-exceptions-independently-05: terms-revision

Change the current unit, catalogue or price revision without changing approved historical source terms. Reproduce old basis or qualify a new approved successor; no backdating.

### B049-bridge-verify-subtotal-and-exceptions-independently-06: bill-role-or-currency

Substitute a nominally equal wrong count, amount, scope, denomination or wrong role. Exact values cannot bridge incompatible evidence roles or missing conversions.

### B049-bridge-verify-subtotal-and-exceptions-independently-07: partial-policy

Switch exact applicable match/acceptance policy or withhold its authority, keeping business facts invariant. No silent fallback to partial/full match or confirmation of the held amount.

### B049-bridge-verify-subtotal-and-exceptions-independently-08: uncertain-result

Interrupt before publication and separately after a possible owner commit but before its response. Reconcile original identity or leave unresolved; no duplicate stock, bill, allocation or posting.

### B049-bridge-verify-subtotal-and-exceptions-independently-09: legacy-and-independent-owner-proof

Exercise compatible legacy response shape, then separately inspect required owner quantities, bill or accounting states. Keep unrelated legacy totals/readbacks unqualified for the proposed operation.
