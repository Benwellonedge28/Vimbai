# Ownership

This file owns the trials module surface contract for Monetization `trials`. The planned target `src/trials/mod.rs` appears in the [pinned master](../../MONETIZATION-DESIGN.md) at source line 1231.

Exact owning design pin: [rust/crates/platform/monetization/MONETIZATION-DESIGN.md:1231](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/monetization/MONETIZATION-DESIGN.md#L1231).

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Only the selected eligible Book and plan get trial access. Essential Personal USD3 has no trial; eligible seven-day trials use 168 elapsed hours from verified activation. Expiry cannot revoke authorized local record access or imply consent to charge. Expose the mapped local interfaces: `eligibility/`, `events.rs`, `lifecycle/`, `policy.rs`, `repository.rs`, `resources/`, `timing/`, `trial.rs`. Importing has no payment, authority, activation or execution side effects.

**File-specific invariant:** Inert owner-local facade exposes current Book/plan and trial policy, eligibility, timing, resources and lifecycle metadata separate from actual activation, expiration or charge. No effect on import. Exact direct immutable child contract paths: trial.rs, policy.rs, repository.rs, eligibility/mod.rs, lifecycle/mod.rs, resources/mod.rs, timing/mod.rs, events.rs. Direct owner-local child contracts: `eligibility/mod.rs.md`, `events.rs.md`, `lifecycle/mod.rs.md`, `policy.rs.md`, `repository.rs.md`, `resources/mod.rs.md`, `timing/mod.rs.md`, `trial.rs.md`.

# Integration

```text
explicit user choice and verified commercial events
   ↓
trials module surface
   ↓
scoped commercial entitlement projection
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible trials module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TrialIneligible`, `ActivationUnverified`, `EntitlementExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subscription_id`, `book_id`, `plan_edition`, `trial_activation`, `entitlement_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M03](../../MONETIZATION-ACCEPTANCE-168.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two synthetic trial records have matching nickname but one is Personal Essential no-trial recorded configuration and other a hypothetical eligible seven-day plan. Reader preserves supplied plan/window statuses without activation or payment.

Original acceptance trace: `rust/crates/platform/monetization/MONETIZATION-ACCEPTANCE-168.md#m03`. This is design qualification only; execution and owner acceptance remain NotRun.
