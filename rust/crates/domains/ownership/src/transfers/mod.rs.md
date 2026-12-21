# Ownership

This file owns the transfers module surface contract in Ownership `transfers`. Planned Rust target: `src/transfers/mod.rs`. See pinned [Ownership design](../../OWNERSHIP-DESIGN.md) at source line 558. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a scoped ownership boundary, not another Equity or Assets engine.

# Invariants

Conserve eligible source/target quantities and preserve immutable history through retry. External close can remain unknown. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another.

# Integration

```text
Authorized transfer and owner outcome references
   ↓
transfers module surface
   ↓
Scoped transfer coordination
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible transfers records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by effective record date, action edition and original scoped movement ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Stage authorized quantities under atomic claim checks; publish only accepted state and release unused reservations on definite rejection.

# Errors

Use typed InsufficientEligibleUnits / ChangedIntent / AuthorityDenied / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `operation_id`, `source_interest`, `target_ref`, `exact_units`, `receipt_ref`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D138-B](../../OWNERSHIP-ACCEPTANCE-138.md#d138-b) (NotRun). Replay and race qualified requests against one bounded eligible quantity, preserving exact conservation. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/ownership/OWNERSHIP-DESIGN.md#L558) declares this planned module, not an active implementation. Extend [D138-B](../../OWNERSHIP-ACCEPTANCE-138.md#d138-b) using isolated synthetic fixtures only.

Seven units requested with six remaining refuses before mutation. Qualified six applies once, independently from subsequent approved issue or split.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
