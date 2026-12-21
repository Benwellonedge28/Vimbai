# Ownership

This file owns the covenants module surface contract in Liabilities `covenants`. Planned Rust target: `src/covenants/mod.rs`; repository [design](../../LIABILITIES-DESIGN.md) at pinned line 621. This is a design, not an implemented target.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Coordinate previously documented covenant fields with approved scope and date; breach, waiver, acceleration and classification remain distinct. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

```text
Approved covenant terms and measurement owner
   ↓
covenants module surface
   ↓
Covenant evidence read view
```

Preserve producer-supplied revision and scope; consumers must distinguish observed, authorized, applied and independently confirmed states. No cross-owner effect is inferred from a transport acknowledgement.

# Scalability

No semantic limit is imposed on valid covenants records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by owner result vintage, component and original obligation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Read independent owner receipts at fixed revisions; report limits and missing coverage rather than starting duplicate valuations.

# Errors

Use typed outcomes for MeasurementUnavailable / WrongOwner / IncompatibleBasis / StaleValuation. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `loan_ref`, `covenant_ref`, `period`, `measure_ref`, `decision`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

Retain [D137-E](../../LIABILITIES-ACCEPTANCE-137.md#d137-e) for related regression evidence. The primary module fixture is [D137-B](../../LIABILITIES-ACCEPTANCE-137.md#d137-b) (NotRun). Vary one owner receipt while matching numeric amounts; reject qualification and preserve prior edition. Include a targeted mutation of the invariant above and verify unchanged committed state for rejected effects.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/liabilities/LIABILITIES-DESIGN.md#L621) declares this planned path. Nothing here asserts implemented behavior. Extend [D137-B](../../LIABILITIES-ACCEPTANCE-137.md#d137-b) using only scoped synthetic fixtures:

Evaluate an explicitly configured synthetic maturity control against USD150, USD250 and USD600 on the approved irregular dates. A monthly schedule with equal principal fails maturity evidence and cannot certify compliance.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
