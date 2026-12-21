# Ownership

This file owns the verification contract in Departmental `actuarial_integration`. Planned Rust target: `src/actuarial_integration/verification.rs`; repository [design](../../DEPARTMENTAL-DESIGN.md) at pinned line 2213. This is a design, not an implemented target.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Withhold qualified conclusions for unsupported population, vintage or absent denominator. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

```text
Qualified actuarial and HR evidence
   ↓
verification
   ↓
Departmental planning references
```

Preserve producer-supplied revision and scope; consumers must distinguish observed, authorized, applied and independently confirmed states. No cross-owner effect is inferred from a transport acknowledgement.

# Scalability

No semantic limit is imposed on valid actuarial integration records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by input definition revision, period and stable input identity. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Keep approved source references rather than unnecessary raw datasets; bound computation and separate cancelled from partial qualified output.

# Errors

Use typed outcomes for Incomparable / InsufficientCoverage / Undefined / UnsupportedBasis. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `model_ref`, `edition`, `measure`, `unit`, `population_ref`, `period`, `confidence`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

See [D136-E](../../DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-e) (NotRun). Change period, units or missingness without changing displayed numeric values; no unsupported qualification. Include a targeted mutation of the invariant above and verify unchanged committed state for rejected effects.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md#L2213) declares this planned path. Nothing here asserts implemented behavior. Extend [D136-E](../../DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-e) using only scoped synthetic fixtures:

Numerically equal 12 units per month and 12 units per year are incomparable. Three independently evidenced records out of six leave coverage incomplete; no Pension estimate or posting follows.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
