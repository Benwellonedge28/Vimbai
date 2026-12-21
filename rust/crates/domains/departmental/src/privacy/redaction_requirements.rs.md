# Ownership

This file owns the redaction requirements contract in Departmental `privacy`. Planned Rust target: `src/privacy/redaction_requirements.rs`; repository [design](../../DEPARTMENTAL-DESIGN.md) at pinned line 3242. This is a design, not an implemented target.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Distinguish absent and intentionally suppressed without disclosing protected underlying value or existence. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

```text
Owner classification and disclosure policy
   ↓
redaction requirements
   ↓
Scoped Departmental export and view
```

Preserve producer-supplied revision and scope; consumers must distinguish observed, authorized, applied and independently confirmed states. No cross-owner effect is inferred from a transport acknowledgement.

# Scalability

No semantic limit is imposed on valid privacy records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by effective authority edition and operation identity. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Validate scoped authorization before acquiring a mutation claim and at its conditional commit; do not persist credentials.

# Errors

Use typed outcomes for MissingAuthority / AuthorityExpired / StaleIntent / ScopeDenied. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `purpose`, `scope`, `fields`, `policy_revision`, `disclosure_receipt`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

See [D136-A](../../DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-a) (NotRun). Assert decision is rejected when the authority edition or approved payload revision changes. Include a targeted mutation of the invariant above and verify unchanged committed state for rejected effects.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md#L3242) declares this planned path. Nothing here asserts implemented behavior. Extend [D136-A](../../DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-a) using only scoped synthetic fixtures:

An authorized projection removes a protected field but preserves a separate observed zero. Redaction is not zero. After revocation an old cached export remains unavailable and creates no fresh approval.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
