<!-- Performance requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the performance requirements contract for Procurement `agreements`. The pinned owner design declares `src/agreements/performance_requirements.rs` at line 1154.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Approved award is not acceptance or purchase order. Defer commercial record ownership to qualified Purchases/Contracts ports after award, and Budgeting owns reservations. Maintain exact allowed quantities, stable line refs and original approval. A cancellation cannot undo accepted goods by erasing history. Attach performance requirements to the exact named agreements boundary, keeping claimed, accepted and independently verified status separate.

# Integration

~~~text
approved award, agreement terms and Budgeting evidence
   ↓
Performance requirements
   ↓
qualified order and fulfillment authorization
~~~

# Scalability

No semantic limit is imposed on eligible performance requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AwardUnaccepted`, `ReservationMissing`, `LimitExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AwardRef`, `AgreementEdition`, `OrderId`, `LineId`, `Unit`, `Amount`, `Currency`, `QuantityAuthorized`, `ReservationReceipt`, `DecisionRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Original named scenario: A framework ceiling permits 12 units and two authorized calloffs race for 8 each. At most one 8-unit calloff can reserve capacity at the original revision; an awarded amount alone creates no payable. Module-only assertion: An agreement ceiling of 12 units and eight confirmed in-scope against a particular edition does not authorize or establish a second eight-unit calloff; record the original requirement version independent of accepted quantities.
