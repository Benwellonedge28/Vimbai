# Ownership

This file owns the subscriptions / lifecycle module surface contract for Monetization `subscriptions/lifecycle`. The planned target `src/subscriptions/lifecycle/mod.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1170.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Only the selected eligible Book and plan get trial access. Essential Personal USD3 has no trial; eligible seven-day trials use 168 elapsed hours from verified activation. Expiry cannot revoke authorized local record access or imply consent to charge. Expose the mapped local interfaces: `activation.rs`, `cancellation.rs`, `creation.rs`, `expiration.rs`, `reactivation.rs`, `renewal.rs`, `suspension.rs`, `termination.rs`. Importing has no payment, authority, activation or execution side effects.

Lifecycle projections keep activation, renewal, cancellation and expiration observations distinct from proposals.

# Integration

```text
explicit user choice and verified commercial events
   ↓
subscriptions / lifecycle module surface
   ↓
scoped commercial entitlement projection
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible subscriptions / lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TrialIneligible`, `ActivationUnverified`, `EntitlementExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subscription_id`, `book_id`, `plan_edition`, `trial_activation`, `entitlement_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A renewal notice and expiration observation coexist; report each source and do not infer renewed status from the notice.

Apply [M03](../../../MONETIZATION-ACCEPTANCE-168.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
