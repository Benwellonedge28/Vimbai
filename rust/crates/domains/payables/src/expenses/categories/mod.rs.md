# Ownership

This file owns the expenses / categories module surface contract for Payables `expenses/categories`. The planned target `src/expenses/categories/mod.rs` appears in the [pinned master](../../../PAYABLES-DESIGN.md) at source line 837.

Exact repository placement verified against [pinned master](../../../PAYABLES-DESIGN.md) line 837 for `rust/crates/domains/payables/src/expenses/categories/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants.

# Invariants

Claim, travel authorization, budget availability, approved reimbursement, recognized expense and verified settlement are separate. Protect employee and receipt data, and prohibit live payments or advances. Expose declared child interfaces: `accommodation_expense.rs`, `category_definition.rs`, `category_registry.rs`, `communication_expense.rs`, `custom_category.rs`, `entertainment_expense.rs`, `meal_expense.rs`, `medical_expense_binding.rs`, `office_expense.rs`, `transport_expense.rs`, `travel_expense.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: expense category registry preserves stable category IDs independently from display labels or qualification; direct owner interfaces are exactly category_registry.rs, category_definition.rs, travel_expense.rs, accommodation_expense.rs, meal_expense.rs, transport_expense.rs, communication_expense.rs, office_expense.rs, entertainment_expense.rs, medical_expense_binding.rs, custom_category.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `accommodation_expense.rs.md`, `category_definition.rs.md`, `category_registry.rs.md`, `communication_expense.rs.md`, `custom_category.rs.md`, `entertainment_expense.rs.md`, `meal_expense.rs.md`, `medical_expense_binding.rs.md`, `office_expense.rs.md`, `transport_expense.rs.md`, `travel_expense.rs.md`.

# Integration

```text
reviewed claims, reservations and authorized operational evidence
   ↓
expenses / categories module surface
   ↓
expense and reimbursement review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible expenses / categories module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ClaimUnapproved`, `AdvanceUnapplied`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ClaimId`, `EmployeeRef`, `BookScope`, `ApprovalRef`, `AdvanceRef`, `Currency`, `Amount`, `ExpenseOwnerStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two categories share label Travel; one has archived state, the other active; reader returns two descriptors and never approves reimbursement.

Case trace: [f](../../../PAYABLES-ACCEPTANCE-159.md#f).

Apply [F](../../../PAYABLES-ACCEPTANCE-159.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
