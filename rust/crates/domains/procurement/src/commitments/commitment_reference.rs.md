<!-- Procurement commitment reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the commitment reference contract for Procurement `commitments`. The planned target `src/commitments/commitment_reference.rs` appears in the pinned master at source line 1278.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Approved award is not acceptance or purchase order. Defer commercial record ownership to qualified Purchases/Contracts ports after award, and Budgeting owns reservations. Maintain exact allowed quantities, stable line refs and original approval. A cancellation cannot undo accepted goods by erasing history. Keep commitment reference scoped to its issuer, original recorded purpose and revision. Scope or authority cannot be inferred from a label, vendor submission or document existence

# Integration

~~~text
approved award, agreement terms and Budgeting evidence
   ↓
Procurement commitment reference contract
   ↓
qualified order and fulfillment authorization
~~~

# Scalability

No semantic limit is imposed on eligible commitment reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `AwardUnaccepted`, `ReservationMissing`, `LimitExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `AwardRef`, `AgreementEdition`, `OrderId`, `LineId`, `Unit`, `Amount`, `Currency`, `QuantityAuthorized`, `ReservationReceipt`, `DecisionRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): A framework ceiling permits 12 units and two authorized calloffs race for 8 each. At most one 8-unit calloff can reserve capacity at the original revision; an awarded amount alone creates no payable. Check the archived commitment reference invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
