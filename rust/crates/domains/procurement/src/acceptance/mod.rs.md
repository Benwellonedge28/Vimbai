<!-- Src Acceptance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acceptance.rs`, `acceptance_criteria.rs`, `acceptance_evidence.rs`, `acceptance_line.rs`, `conditional_acceptance.rs`, `correction.rs`, `full_acceptance.rs`, `milestone_acceptance.rs`, `partial_acceptance.rs`, `rejection.rs`, `service_acceptance.rs`, `works_acceptance.rs`. The pinned owner design declares `src/acceptance/mod.rs` at line 1464.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate ordered, dispatched, received, inspected, accepted and rejected quantities. Approved inspection or arrival is not acceptance; Inventory owns durable stock movements. Match exact same line, eligible acceptance, scope, currency and quantity. Returns reference original accepted records. Expose the mapped child interfaces: `acceptance.rs`, `acceptance_criteria.rs`, `acceptance_evidence.rs`, `acceptance_line.rs`, `conditional_acceptance.rs`, `correction.rs`, `full_acceptance.rs`, `milestone_acceptance.rs`, `partial_acceptance.rs`, `rejection.rs`, `service_acceptance.rs`, `works_acceptance.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `acceptance.rs`, `acceptance_criteria.rs`, `acceptance_evidence.rs`, `acceptance_line.rs`, `conditional_acceptance.rs`, `correction.rs`, `full_acceptance.rs`, `milestone_acceptance.rs`, `partial_acceptance.rs`, `rejection.rs`, `service_acceptance.rs`, `works_acceptance.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped order, actual receipts and verified inspection evidence
   ↓
Src Acceptance interface composition
   ↓
acceptance reconciliation and payable candidate
~~~

# Scalability

No semantic limit is imposed on eligible acceptance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QuantityExceeded`, `AcceptanceMissing`, `MatchAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OrderId`, `LineId`, `ShipmentRef`, `ReceivedRef`, `InspectionRef`, `AcceptedQuantity`, `Unit`, `Scope`, `InvoiceRef`, `MatchStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. 12 ordered, 10 dispatched/received, 9 accepted and 1 held. Three remain unaccepted against order; at USD 2.50 each a USD 25 supplier bill has USD 22.50 acceptance evidence and USD 2.50 discrepancy. No payable or payment from dispatch alone. For this module, compare closure over `acceptance.rs`, `acceptance_criteria.rs`, `acceptance_evidence.rs`, `acceptance_line.rs`, `conditional_acceptance.rs`, `correction.rs`, `full_acceptance.rs`, `milestone_acceptance.rs`, `partial_acceptance.rs`, `rejection.rs`, `service_acceptance.rs`, `works_acceptance.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
