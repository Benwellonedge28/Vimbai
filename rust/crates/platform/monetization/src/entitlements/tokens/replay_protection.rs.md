# Ownership

This file owns the replay protection contract for Monetization `entitlements/tokens`. The planned target `src/entitlements/tokens/replay_protection.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1309.

Exact owning design pin: [rust/crates/platform/monetization/MONETIZATION-DESIGN.md:1309](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/monetization/MONETIZATION-DESIGN.md#L1309).

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Only the selected eligible Book and plan get trial access. Essential Personal USD3 has no trial; eligible seven-day trials use 168 elapsed hours from verified activation. Expiry cannot revoke authorized local record access or imply consent to charge. For replay protection, pin the entitlements / tokens record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

**File-specific invariant:** Record-only boundary preserves supplied observation references for original operation and immutable evidence record edition, not an actual replay or detection technique. A catalogue or observation reference cannot grant rights, perform payment, authorize an operation or change recorded outcome; keep exact source identity, edition and supplied evidence coverage.

# Integration

```text
explicit user choice and verified commercial events
   ↓
replay protection
   ↓
scoped commercial entitlement projection
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible replay protection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two dummy review descriptors share operation nickname but distinct original IDs and edition pointers. Show separate review records without resubmission or token.

Original acceptance trace: `rust/crates/platform/monetization/MONETIZATION-ACCEPTANCE-168.md#m03`. This is design qualification only; execution and owner acceptance remain NotRun.
