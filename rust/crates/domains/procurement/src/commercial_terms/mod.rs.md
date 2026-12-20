<!-- Commercial terms interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped commercial terms public surface, including currency_terms.rs, delivery_terms.rs, discount_terms.rs, escalation_terms.rs, insurance_terms_reference.rs, performance_security_reference.rs, pricing_terms.rs, quantity_terms.rs, retention_terms.rs, risk_transfer_reference.rs. The pinned owner design declares `src/commercial_terms/mod.rs` at line 1674.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Approved award is not acceptance or purchase order. Defer commercial record ownership to qualified Purchases/Contracts ports after award, and Budgeting owns reservations. Maintain exact allowed quantities, stable line refs and original approval. A cancellation cannot undo accepted goods by erasing history. Expose the mapped child interfaces: `currency_terms.rs`, `delivery_terms.rs`, `discount_terms.rs`, `escalation_terms.rs`, `insurance_terms_reference.rs`, `performance_security_reference.rs`, `pricing_terms.rs`, `quantity_terms.rs`, `retention_terms.rs`, `risk_transfer_reference.rs`, `settlement_terms.rs`, `tax_terms_reference.rs`, `termination_terms.rs`, `terms.rs`, `terms_version.rs`, `title_transfer_reference.rs`, `validation.rs`, `warranty_terms.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
approved award, agreement terms and Budgeting evidence
   ↓
Commercial terms interface boundary
   ↓
qualified order and fulfillment authorization
~~~

# Scalability

No semantic limit is imposed on eligible commercial terms module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AwardUnaccepted`, `ReservationMissing`, `LimitExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AwardRef`, `AgreementEdition`, `OrderId`, `LineId`, `Unit`, `Amount`, `Currency`, `QuantityAuthorized`, `ReservationReceipt`, `DecisionRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A framework ceiling permits 12 units and two authorized calloffs race for 8 each. At most one 8-unit calloff can reserve capacity at the original revision; an awarded amount alone creates no payable. For commercial terms, use the following isolated fixture assertion: Import the named documented public surface for currency_terms.rs, delivery_terms.rs, discount_terms.rs, escalation_terms.rs, insurance_terms_reference.rs, performance_security_reference.rs, pricing_terms.rs, quantity_terms.rs, retention_terms.rs, risk_transfer_reference.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
