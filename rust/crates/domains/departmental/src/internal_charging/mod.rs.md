# Ownership

This file owns the internal charging module surface contract in Departmental `internal_charging`. Planned Rust target: `src/internal_charging/mod.rs`; repository [design](../../DEPARTMENTAL-DESIGN.md) at pinned line 1595. This is a design, not an implemented target.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Compose eligibility, draft basis and qualified status via existing financial boundaries. Receipt and approval versions may invalidate a draft; only the Ledger Services receipt establishes commitment. No local posting, transfer or duplicated pricing algorithm. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

```text
Accepted service evidence and approved pricing
   ↓
internal charging module surface
   ↓
Accounting and Ledger Services
```

Preserve producer-supplied revision and scope; consumers must distinguish observed, authorized, applied and independently confirmed states. No cross-owner effect is inferred from a transport acknowledgement.

# Scalability

No semantic limit is imposed on valid internal charging records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by owning record revision and independently confirmed operation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Use safe ports and bounded owner waits; never hold a lock while waiting for authority. Recover by original command identity.

# Errors

Use typed outcomes for OwnerUnavailable / EvidenceMissing / ScopeMismatch / OutcomeUnknown. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `service_acceptance_ref`, `rate_rev`, `exact_amount`, `currency`, `operation_id`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

See [D136-G](../../DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-g) (NotRun). Substitute a plausible but wrong-kind or wrong-owner receipt; no protected effect qualifies. Include a targeted mutation of the invariant above and verify unchanged committed state for rejected effects.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md#L1595) declares this planned path. Nothing here asserts implemented behavior. Extend [D136-G](../../DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-g) using only scoped synthetic fixtures:

Six eligible units at USD2.50 produce an eligible USD15 draft only. Equal acceptance under another Book remains unqualified; facade imports cause no posting or owner writes.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
