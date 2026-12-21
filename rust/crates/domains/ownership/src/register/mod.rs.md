# Ownership

This file owns the register module surface contract in Ownership `register`. Planned Rust target: `src/register/mod.rs`. See pinned [Ownership design](../../OWNERSHIP-DESIGN.md) at source line 274. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a scoped ownership boundary, not another Equity or Assets engine.

# Invariants

Allow atomic version-auditable mutations and history; cached register and external title stay distinguishable. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another.

# Integration

```text
Approved changes and owner evidence
   ↓
register module surface
   ↓
Ownership durable register
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible register records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by object identity, qualified class, effective start and scoped ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Reserve effect under expected revision, release locks before remote checks, and require canonical exact arithmetic.

# Errors

Use typed InvalidScope / StaleRevision / MissingAuthority / InvalidQuantity outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `interest_ref`, `owner_ref`, `edition`, `operation_ref`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

Retain [D138-A](../../OWNERSHIP-ACCEPTANCE-138.md#d138-a) for related regression evidence. The primary module fixture is [D138-G](../../OWNERSHIP-ACCEPTANCE-138.md#d138-g) (NotRun). Change exactly one subject, issuer or effect edition despite matching labels; assert no applied mutation. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/ownership/OWNERSHIP-DESIGN.md#L274) declares this planned path. Nothing here asserts implemented behavior. Extend [D138-G](../../OWNERSHIP-ACCEPTANCE-138.md#d138-g) using only scoped synthetic fixtures:

Ten shares at USD2 subscribe USD20; a qualified application of USD12 leaves USD8 unpaid. Equal receipts from another issuer do not count, and register does not post or pay.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
