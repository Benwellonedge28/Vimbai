# Ownership

This file owns acceptance for 922 new Procurement file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Procurement is design-only at this pin. Budget availability from [appropriation control](../budgeting/src/appropriation_control.rs) is not sourcing approval. Preserve Purchases order authority, Inventory acceptance, and [Payables creditor movements](../payables/src/purchases_ledger.rs) as separate source contracts. Approved award, partner order acknowledgement, accepted quantities, payable recognition and durable posting remain independently evidenced.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Procurement qualification and recovery
   ↓
qualified cash evidence and accounting owners
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use only synthetic scoped tenders and shipment records. No live external orders, store or goods movement, equipment operation, financial posting or communication.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

A: approved demand for 12 without independent purchasing authority creates no order, stock, or payable.

Pinned owner: `rust/crates/domains/procurement/PROCUREMENT-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## A

**NotRun.** An approved need for 12 items with no qualified purchase authority remains an approved demand but no order, stock or payable is created.

## B

**NotRun.** Two qualified submissions have equal score and no approved tie rule. Store both and return review required; an unauthorized or prematurely timed reader sees no bid values.

## C

**NotRun.** A framework ceiling permits 12 units and two authorized calloffs race for 8 each. At most one 8-unit calloff can reserve capacity at the original revision; an awarded amount alone creates no payable.

## D

**NotRun.** 12 ordered, 10 dispatched/received, 9 accepted and 1 held. Three remain unaccepted against order; at USD 2.50 each a USD 25 supplier bill has USD 22.50 acceptance evidence and USD 2.50 discrepancy. No payable or payment from dispatch alone.

## E

**NotRun.** Supplier performance sees 10 dispatches but only seven confirmed receipts; receipt completion uses its own denominator and evidence. A risk signal cannot suspend or award a supplier.

## F

**NotRun.** An approval for order revision R1 does not authorize different prices or quantity R2. Viewer access revoked after export prep prevents disclosure even if bytes exist.

## G

**NotRun.** An approved award and scoped reservation are present but stock receipt absent. Do not treat inventory or a payable as recognized. Verify each downstream stage from its original owner.

## H

**NotRun.** An approval result commits then reply is lost. Recover the same receipt once; competing or amended payload does not create another award. Swapped suppliers on equal totals block cutover.

## J

**NotRun.** Power loss after request approval is injected against isolated records. Reconcile original approval and no duplicate effect; remote backend or policy not exercised is explicitly NotRun.
