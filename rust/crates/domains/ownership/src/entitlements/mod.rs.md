# Ownership

This file owns the entitlements module surface contract in Ownership `entitlements`. Planned Rust target: `src/entitlements/mod.rs`. See pinned [Ownership design](../../OWNERSHIP-DESIGN.md) at source line 638. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a scoped ownership boundary, not another Equity or Assets engine.

# Invariants

Compose approved scope, deterministic record-date calculation and reservation; no payment, posting or duplicate allocation. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another.

# Integration

```text
Approved corporate actions and frozen registers
   ↓
entitlements module surface
   ↓
Ownership entitlement allocator
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible entitlements records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by effective date, right and policy revision, stable exercise ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Check exact exercisable balance under current revision and use only approved owner assumptions for scenarios.

# Errors

Use typed RightNotApplicable / RestrictionActive / StaleTerms / OverExercise outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `action_ref`, `record_date`, `entitlement_id`, `unit`, `remaining`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D138-D](../../OWNERSHIP-ACCEPTANCE-138.md#d138-d) (NotRun). Distinguish confirmed rights from proposed or expired, and test exercise without granting unrelated rights. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/ownership/OWNERSHIP-DESIGN.md#L638) declares this planned path. Nothing here asserts implemented behavior. Extend [D138-D](../../OWNERSHIP-ACCEPTANCE-138.md#d138-d) using only scoped synthetic fixtures:

Lack of ordinary vote does not erase a separately qualified reserved-matter entitlement. A stale record date blocks exercise but preserves the historical view.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
