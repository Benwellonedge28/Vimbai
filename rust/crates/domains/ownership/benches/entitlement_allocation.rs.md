# Ownership

This file owns the entitlement allocation contract in Ownership `benches`. Planned Rust target: `benches/entitlement_allocation.rs`. See pinned [Ownership design](../OWNERSHIP-DESIGN.md) at source line 893. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a scoped ownership boundary, not another Equity or Assets engine.

# Invariants

Measure compatible exact allocations with varying record-size and residual outcomes. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another.

# Integration

```text
Record-pinned ownership fixtures
   ↓
entitlement allocation
   ↓
Correctness-checked performance measurements
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible benches records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned source edition, stable mapping key and deterministic fixture sequence. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Stage upgrades in isolation and keep original source intact. Use safe Rust, bounded fixtures and reproducible running budgets.

# Errors

Use typed MappingAmbiguous / ReceiptMismatch / ActivationBlocked / NotRun outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `fixture_ref`, `pin`, `scale`, `phase`, `observation`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D138-H](../OWNERSHIP-ACCEPTANCE-138.md#d138-h) (NotRun). Keep row counts and totals constant while corrupting one stable mapping; detect it before activation. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/ownership/OWNERSHIP-DESIGN.md#L893) declares this planned module, not an active implementation. Extend [D138-H](../OWNERSHIP-ACCEPTANCE-138.md#d138-h) using isolated synthetic fixtures only.

Compare exact units allocated and unresolved by scoped recipient and class before timing. Wrong issuer despite same totals fails the fixture.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
