# Ownership

This file owns the entitlements / offline module surface contract for Monetization `entitlements/offline`. The planned target `src/entitlements/offline/mod.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1311.

Exact owning design pin: [rust/crates/platform/monetization/MONETIZATION-DESIGN.md:1311](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/monetization/MONETIZATION-DESIGN.md#L1311).

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Only the selected eligible Book and plan get trial access. Essential Personal USD3 has no trial; eligible seven-day trials use 168 elapsed hours from verified activation. Expiry cannot revoke authorized local record access or imply consent to charge. Expose the mapped local interfaces: `clock_rollback.rs`, `grace_period.rs`, `local_cache.rs`, `permanent_access.rs`, `premium_lease.rs`, `reconciliation.rs`, `recovery.rs`, `refresh.rs`, `trusted_clock.rs`. Importing has no payment, authority, activation or execution side effects.

**File-specific invariant:** Inert owner-local facade exposes cached, grace-window, local time-observation, recovery and premium-lease metadata alongside separately supplied owner result references. No effect on import. Exact direct immutable child contract paths: permanent_access.rs, premium_lease.rs, local_cache.rs, trusted_clock.rs, clock_rollback.rs, grace_period.rs, refresh.rs, reconciliation.rs, recovery.rs. Direct owner-local child contracts: `clock_rollback.rs.md`, `grace_period.rs.md`, `local_cache.rs.md`, `permanent_access.rs.md`, `premium_lease.rs.md`, `reconciliation.rs.md`, `recovery.rs.md`, `refresh.rs.md`, `trusted_clock.rs.md`.

# Integration

```text
explicit user choice and verified commercial events
   ↓
entitlements / offline module surface
   ↓
scoped commercial entitlement projection
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible entitlements / offline module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TrialIneligible`, `ActivationUnverified`, `EntitlementExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subscription_id`, `book_id`, `plan_edition`, `trial_activation`, `entitlement_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M03](../../../MONETIZATION-ACCEPTANCE-168.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two fictional offline records share label but cite different source cuts; one has local pending state without receipt, other supplied result pointer. Reader preserves both without refresh, activation, or clock operation.

Original acceptance trace: `rust/crates/platform/monetization/MONETIZATION-ACCEPTANCE-168.md#m03`. This is design qualification only; execution and owner acceptance remain NotRun.
