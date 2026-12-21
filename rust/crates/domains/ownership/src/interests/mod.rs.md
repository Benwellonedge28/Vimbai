# Ownership

This file owns the interests module surface contract in Ownership `interests`. Planned Rust target: `src/interests/mod.rs`. See pinned [Ownership design](../../OWNERSHIP-DESIGN.md) at source line 286. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a scoped ownership boundary, not another Equity or Assets engine.

# Invariants

Compose type and lifecycle ports without conflating title, control, beneficial share or a projected interest. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another.

# Integration

```text
Approved subject, object and terms
   ↓
interests module surface
   ↓
Ownership aggregate boundaries
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible interests records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by object identity, qualified class, effective start and scoped ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Reserve effect under expected revision, release locks before remote checks, and require canonical exact arithmetic.

# Errors

Use typed InvalidScope / StaleRevision / MissingAuthority / InvalidQuantity outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `interest_ref`, `units`, `capacity`, `class_ref`, `revision`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

Retain [D138-A](../../OWNERSHIP-ACCEPTANCE-138.md#d138-a) for related regression evidence. The primary module fixture is [D138-C](../../OWNERSHIP-ACCEPTANCE-138.md#d138-c) (NotRun). Change exactly one subject, issuer or effect edition despite matching labels; assert no applied mutation. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/ownership/OWNERSHIP-DESIGN.md#L286) declares this planned path. Nothing here asserts implemented behavior. Extend [D138-C](../../OWNERSHIP-ACCEPTANCE-138.md#d138-c) using only scoped synthetic fixtures:

A qualified two-hop economic path of one half times one half yields one quarter, not control. Add an unsupported circular path and report unresolved without changing graph.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
