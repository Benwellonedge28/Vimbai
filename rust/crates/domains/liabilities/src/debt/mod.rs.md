# Ownership

This file owns the debt module surface contract in Liabilities `debt`. Planned Rust target: `src/debt/mod.rs`; repository [design](../../LIABILITIES-DESIGN.md) at pinned line 337. This is a design, not an implemented target.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Dispatch from qualified obligation/facility type to term, revolving or securities metadata without implementing Treasury or Cash movement. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

```text
Authorized facilities and instrument terms
   ↓
debt module surface
   ↓
Liability debt aggregate
```

Preserve producer-supplied revision and scope; consumers must distinguish observed, authorized, applied and independently confirmed states. No cross-owner effect is inferred from a transport acknowledgement.

# Scalability

No semantic limit is imposed on valid debt records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by terms revision, contractual due date, then stable component/line ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Stream by bounded schedule windows and persist versioned cursor without locking external Calculations or FX calls.

# Errors

Use typed outcomes for UnsupportedConvention / MissingRate / IncompleteSchedule / BasisMismatch. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `facility_ref`, `drawdown_ref`, `currency`, `terms_rev`, `source_receipt`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

See [D137-B](../../LIABILITIES-ACCEPTANCE-137.md#d137-b) (NotRun). Compare original and revised schedules with nonmonthly terms and verify each currency separately. Include a targeted mutation of the invariant above and verify unchanged committed state for rejected effects.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/liabilities/LIABILITIES-DESIGN.md#L337) declares this planned path. Nothing here asserts implemented behavior. Extend [D137-B](../../LIABILITIES-ACCEPTANCE-137.md#d137-b) using only scoped synthetic fixtures:

USD150 plus USD250 plus USD600 sums to USD1,000, preserving every approved date and historic terms. Report ZWG500 separately without an approved conversion; no borrowing.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
