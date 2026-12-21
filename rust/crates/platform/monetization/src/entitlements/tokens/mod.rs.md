# Ownership

This file owns the entitlements / tokens module surface contract for Monetization `entitlements/tokens`. The planned target `src/entitlements/tokens/mod.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1303.

Exact owning design pin: [rust/crates/platform/monetization/MONETIZATION-DESIGN.md:1303](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/monetization/MONETIZATION-DESIGN.md#L1303).

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Only the selected eligible Book and plan get trial access. Essential Personal USD3 has no trial; eligible seven-day trials use 168 elapsed hours from verified activation. Expiry cannot revoke authorized local record access or imply consent to charge. Expose the mapped local interfaces: `claims.rs`, `encoding.rs`, `key_rotation.rs`, `replay_protection.rs`, `signing.rs`, `verification.rs`. Importing has no payment, authority, activation or execution side effects.

**File-specific invariant:** Inert owner-local facade exposes opaque entitlement evidence representation and supplied signer/verifier-result reference metadata; never raw tokens or credentials. No effect on import. Exact direct immutable child contract paths: claims.rs, encoding.rs, signing.rs, verification.rs, key_rotation.rs, replay_protection.rs. Direct owner-local child contracts: `claims.rs.md`, `encoding.rs.md`, `key_rotation.rs.md`, `replay_protection.rs.md`, `signing.rs.md`, `verification.rs.md`.

# Integration

```text
explicit user choice and verified commercial events
   ↓
entitlements / tokens module surface
   ↓
scoped commercial entitlement projection
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible entitlements / tokens module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two toy token-evidence descriptors share display category and one supplies result pointer for earlier edition. Reader reports unmatched metadata without processing tokens.

Original acceptance trace: `rust/crates/platform/monetization/MONETIZATION-ACCEPTANCE-168.md#m03`. This is design qualification only; execution and owner acceptance remain NotRun.
