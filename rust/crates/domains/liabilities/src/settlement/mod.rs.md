# Ownership

This file owns the settlement module surface contract in Liabilities `settlement`. Planned Rust target: `src/settlement/mod.rs`; repository [design](../../LIABILITIES-DESIGN.md) at pinned line 668. This is a design, not an implemented target.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Confirm externally evidenced events, allocate once and isolate unresolved outcome by original identity. No payment initiation or authority over final accounting posting. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

```text
Payment and non-cash owner evidence
   ↓
settlement module surface
   ↓
Liability allocations and reconciliation
```

Preserve producer-supplied revision and scope; consumers must distinguish observed, authorized, applied and independently confirmed states. No cross-owner effect is inferred from a transport acknowledgement.

# Scalability

No semantic limit is imposed on valid settlement records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by original scoped operation, effective component date and approved allocation line. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Persist local intent and result independently from owners. Resume interrupted work by original scoped operation, with no external call while holding a write lock.

# Errors

Use typed outcomes for PartialAllocation / OutcomeUnknown / ScopeMismatch / UnsupportedSettlement. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `obligation_id`, `operation_id`, `component`, `exact_amount`, `receipt_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

See [D137-F](../../LIABILITIES-ACCEPTANCE-137.md#d137-f) (NotRun). Inject a lost reply and resolve original identity; one qualified allocation and independent Ledger confirmation only. Include a targeted mutation of the invariant above and verify unchanged committed state for rejected effects.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/liabilities/LIABILITIES-DESIGN.md#L668) declares this planned path. Nothing here asserts implemented behavior. Extend [D137-F](../../LIABILITIES-ACCEPTANCE-137.md#d137-f) using only scoped synthetic fixtures:

Recover original USD240 receipt after lost reply, applying its principal and charge allocation once. Changed recipient or currency conflicts and original posting remains unconfirmed without receipt.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
