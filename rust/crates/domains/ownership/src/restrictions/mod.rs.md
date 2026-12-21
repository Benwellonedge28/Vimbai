# Ownership

This file owns the restrictions module surface contract in Ownership `restrictions`. Planned Rust target: `src/restrictions/mod.rs`. See pinned [Ownership design](../../OWNERSHIP-DESIGN.md) at source line 602. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a scoped ownership boundary, not another Equity or Assets engine.

# Invariants

Apply owner-qualified restrictions by exact operation and effective date; preserve denied or unresolved reason without granting rights. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another.

# Integration

```text
Approved term and jurisdiction references
   ↓
restrictions module surface
   ↓
Ownership action qualification
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible restrictions records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by effective date, right and policy revision, stable exercise ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Check exact exercisable balance under current revision and use only approved owner assumptions for scenarios.

# Errors

Use typed RightNotApplicable / RestrictionActive / StaleTerms / OverExercise outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `restriction_ref`, `scope`, `right_kind`, `term_rev`, `evidence_ref`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D138-D](../../OWNERSHIP-ACCEPTANCE-138.md#d138-d) (NotRun). Distinguish confirmed rights from proposed or expired, and test exercise without granting unrelated rights. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/ownership/OWNERSHIP-DESIGN.md#L602) declares this planned module, not an active implementation. Extend [D138-D](../../OWNERSHIP-ACCEPTANCE-138.md#d138-d) using isolated synthetic fixtures only.

Route ordinary voting restriction independently from reserved-matter consent. Missing ordinary vote does not erase a separately qualified right; expired edition cannot authorize exercise.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
