<!-- Src Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `discrepancy.rs`, `discrepancy_classification.rs`, `invoice_to_payable.rs`, `order_closure.rs`, `order_to_commitment.rs`, `order_to_receipt.rs`, `receipt_to_acceptance.rs`, `receipt_to_invoice.rs`, `reconciliation_case.rs`, `reconciliation_request.rs`, `reconciliation_result.rs`, `remediation_request.rs`, `requirement_to_order.rs`, `return_to_adjustment.rs`. The pinned owner design declares `src/reconciliation/mod.rs` at line 2187.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate ordered, dispatched, received, inspected, accepted and rejected quantities. Approved inspection or arrival is not acceptance; Inventory owns durable stock movements. Match exact same line, eligible acceptance, scope, currency and quantity. Returns reference original accepted records. Expose the mapped child interfaces: `discrepancy.rs`, `discrepancy_classification.rs`, `invoice_to_payable.rs`, `order_closure.rs`, `order_to_commitment.rs`, `order_to_receipt.rs`, `receipt_to_acceptance.rs`, `receipt_to_invoice.rs`, `reconciliation_case.rs`, `reconciliation_request.rs`, `reconciliation_result.rs`, `remediation_request.rs`, `requirement_to_order.rs`, `return_to_adjustment.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Expose each previously verified child interface only in its declared role: `discrepancy.rs`, `discrepancy_classification.rs`, `invoice_to_payable.rs`, `order_closure.rs`, `order_to_commitment.rs`, `order_to_receipt.rs`, `receipt_to_acceptance.rs`, `receipt_to_invoice.rs`, `reconciliation_case.rs`, `reconciliation_request.rs`, `reconciliation_result.rs`, `remediation_request.rs`, `requirement_to_order.rs`, `return_to_adjustment.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped order, actual receipts and verified inspection evidence
   ↓
Src Reconciliation module boundary
   ↓
acceptance reconciliation and payable candidate
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QuantityExceeded`, `AcceptanceMissing`, `MatchAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OrderId`, `LineId`, `ShipmentRef`, `ReceivedRef`, `InspectionRef`, `AcceptedQuantity`, `Unit`, `Scope`, `InvoiceRef`, `MatchStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. 12 ordered, 10 dispatched/received, 9 accepted and 1 held. Three remain unaccepted against order; at USD 2.50 each a USD 25 supplier bill has USD 22.50 acceptance evidence and USD 2.50 discrepancy. No payable or payment from dispatch alone. In a synthetic composition fixture, import each previously qualified child (`discrepancy.rs`, `discrepancy_classification.rs`, `invoice_to_payable.rs`, `order_closure.rs`, `order_to_commitment.rs`, `order_to_receipt.rs`, `receipt_to_acceptance.rs`, `receipt_to_invoice.rs`, `reconciliation_case.rs`, `reconciliation_request.rs`, `reconciliation_result.rs`, `remediation_request.rs`, `requirement_to_order.rs`, `return_to_adjustment.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
