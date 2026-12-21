# Ownership

This file owns the repository contract for Monetization `entitlements`. The planned target `src/entitlements/repository.rs` appears in the [pinned master](../../MONETIZATION-DESIGN.md) at source line 1287.

Exact planned placement: [pinned master](../../MONETIZATION-DESIGN.md) at source line 1287; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Only the selected eligible Book and plan get trial access. Essential Personal USD3 has no trial; eligible seven-day trials use 168 elapsed hours from verified activation. Expiry cannot revoke authorized local record access or imply consent to charge. For repository, pin the entitlements record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

Reconciliation rule: Entitlement history records are identified by scoped Book and historical edition; report cannot conflate equal feature names in separate Books.

# Integration

```text
explicit user choice and verified commercial events
   ↓
repository
   ↓
scoped commercial entitlement projection
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible repository work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TrialIneligible`, `ActivationUnverified`, `EntitlementExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subscription_id`, `book_id`, `plan_edition`, `trial_activation`, `entitlement_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic Book A and B both have Storage history, revisions 2 and 3 respectively; fixture history returns two independently attributed records.

Apply [M03](../../MONETIZATION-ACCEPTANCE-168.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
