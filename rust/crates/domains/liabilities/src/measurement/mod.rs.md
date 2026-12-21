# Ownership

This file owns the measurement module surface contract in Liabilities `measurement`. Planned Rust target: `src/measurement/mod.rs`; repository [design](../../LIABILITIES-DESIGN.md) at pinned line 320. This is a design, not an implemented target.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Select explicitly approved basis, call matched owner result provider and track exact proposed measurement separately from posted effects. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

```text
Recognized lifecycle and qualified calculation owners
   ↓
measurement module surface
   ↓
Liability measurement orchestration
```

Preserve producer-supplied revision and scope; consumers must distinguish observed, authorized, applied and independently confirmed states. No cross-owner effect is inferred from a transport acknowledgement.

# Scalability

No semantic limit is imposed on valid measurement records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by terms revision, contractual due date, then stable component/line ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Stream by bounded schedule windows and persist versioned cursor without locking external Calculations or FX calls.

# Errors

Use typed outcomes for UnsupportedConvention / MissingRate / IncompleteSchedule / BasisMismatch. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `liability_id`, `basis`, `input_versions`, `valuation_date`, `result_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

Retain [D137-B](../../LIABILITIES-ACCEPTANCE-137.md#d137-b) for related regression evidence. The primary module fixture is [D137-E](../../LIABILITIES-ACCEPTANCE-137.md#d137-e) (NotRun). Compare original and revised schedules with nonmonthly terms and verify each currency separately. Include a targeted mutation of the invariant above and verify unchanged committed state for rejected effects.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/liabilities/LIABILITIES-DESIGN.md#L320) declares this planned path. Nothing here asserts implemented behavior. Extend [D137-E](../../LIABILITIES-ACCEPTANCE-137.md#d137-e) using only scoped synthetic fixtures:

Partial termination USD300 against historical USD1,000 yields a proposed USD700 at the approved basis. Missing required valuation blocks the new result while the prior measurement stays readable.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
