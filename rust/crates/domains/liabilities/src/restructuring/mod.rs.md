# Ownership

This file owns the restructuring module surface contract in Liabilities `restructuring`. Planned Rust target: `src/restructuring/mod.rs`; repository [design](../../LIABILITIES-DESIGN.md) at pinned line 642. This is a design, not an implemented target.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Orchestrate existing restructuring subtasks; retain original position and reconcile accepted replacement rather than silently closing both. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

```text
Authorized replacement terms and ownership decisions
   ↓
restructuring module surface
   ↓
Liability restructuring coordinator
```

Preserve producer-supplied revision and scope; consumers must distinguish observed, authorized, applied and independently confirmed states. No cross-owner effect is inferred from a transport acknowledgement.

# Scalability

No semantic limit is imposed on valid restructuring records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by original scoped operation, effective component date and approved allocation line. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Persist local intent and result independently from owners. Resume interrupted work by original scoped operation, with no external call while holding a write lock.

# Errors

Use typed outcomes for PartialAllocation / OutcomeUnknown / ScopeMismatch / UnsupportedSettlement. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `original_id`, `replacement_ref`, `effective_at`, `owner_outcome`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

Retain [D137-F](../../LIABILITIES-ACCEPTANCE-137.md#d137-f) for related regression evidence. The primary module fixture is [D137-B](../../LIABILITIES-ACCEPTANCE-137.md#d137-b) (NotRun). Inject a lost reply and resolve original identity; one qualified allocation and independent Ledger confirmation only. Include a targeted mutation of the invariant above and verify unchanged committed state for rejected effects.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/liabilities/LIABILITIES-DESIGN.md#L642) declares this planned path. Nothing here asserts implemented behavior. Extend [D137-B](../../LIABILITIES-ACCEPTANCE-137.md#d137-b) using only scoped synthetic fixtures:

Keep a successor approved irregular principal schedule distinct from its predecessor. Equal totals do not let the new edition overwrite historical terms or authorize a transaction.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
