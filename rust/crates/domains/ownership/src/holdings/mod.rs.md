# Ownership

This file owns the holdings module surface contract in Ownership `holdings`. Planned Rust target: `src/holdings/mod.rs`. See pinned [Ownership design](../../OWNERSHIP-DESIGN.md) at source line 345. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a scoped ownership boundary, not another Equity or Assets engine.

# Invariants

Provide exact scoped effective holdings, independently distinguishing legal, economic and treasury views. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another.

# Integration

```text
Committed register changes
   ↓
holdings module surface
   ↓
Ownership holding snapshots
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible holdings records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by object identity, qualified class, effective start and scoped ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Reserve effect under expected revision, release locks before remote checks, and require canonical exact arithmetic.

# Errors

Use typed InvalidScope / StaleRevision / MissingAuthority / InvalidQuantity outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `interest_ref`, `quantity`, `unit`, `scope`, `revision`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D138-A](../../OWNERSHIP-ACCEPTANCE-138.md#d138-a) (NotRun). Change exactly one subject, issuer or effect edition despite matching labels; assert no applied mutation. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/ownership/OWNERSHIP-DESIGN.md#L345) declares this planned path. Nothing here asserts implemented behavior. Extend [D138-A](../../OWNERSHIP-ACCEPTANCE-138.md#d138-a) using only scoped synthetic fixtures:

Two unrelated issuers each own a distinct 100-unit holding under the same class label. Keep both scoped identities and retain the historical view through a same-owner profile change.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
