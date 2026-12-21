# Ownership

This file owns the integration / pensions module surface contract in Departmental `integration/pensions`. Planned Rust target: `src/integration/pensions/mod.rs`; repository [design](../../../DEPARTMENTAL-DESIGN.md) at pinned line 2638. This is a design, not an implemented target.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Expose the declared sibling contracts (`obligation_reference`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

```text
Pensions owner
   ↓
integration / pensions module surface
   ↓
Departmental workforce planning
```

Preserve producer-supplied revision and scope; consumers must distinguish observed, authorized, applied and independently confirmed states. No cross-owner effect is inferred from a transport acknowledgement.

# Scalability

No semantic limit is imposed on valid integration/pensions records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by owning record revision and independently confirmed operation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Use safe ports and bounded owner waits; never hold a lock while waiting for authority. Recover by original command identity.

# Errors

Use typed outcomes for OwnerUnavailable / EvidenceMissing / ScopeMismatch / OutcomeUnknown. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `obligation_ref`, `period`, `scope`, `model_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

See [D136-G](../../../DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-g) (NotRun). Substitute a plausible but wrong-kind or wrong-owner receipt; no protected effect qualifies. Include a targeted mutation of the invariant above and verify unchanged committed state for rejected effects.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md#L2638) declares this planned path. Nothing here asserts implemented behavior. Extend [D136-G](../../../DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-g) using only scoped synthetic fixtures:

A qualified obligation reference can accompany a cost draft, but cannot amend scheme balances or prove contribution settlement. No owner calls at import.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
