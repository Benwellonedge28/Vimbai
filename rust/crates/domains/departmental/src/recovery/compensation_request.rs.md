# Ownership

This file owns the compensation request contract in Departmental `recovery`. Planned Rust target: `src/recovery/compensation_request.rs`; repository [design](../../DEPARTMENTAL-DESIGN.md) at pinned line 3170. This is a design, not an implemented target.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Propose new owner-authorized corrective action tied to original operation; never erase committed history. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

```text
Durable operation log and owner receipts
   ↓
compensation request
   ↓
Recovery coordinator
```

Preserve producer-supplied revision and scope; consumers must distinguish observed, authorized, applied and independently confirmed states. No cross-owner effect is inferred from a transport acknowledgement.

# Scalability

No semantic limit is imposed on valid recovery records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by causal prerequisites followed by stable owner operation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Persist outbox and eligible local transition together; release locks before remote queries and use bounded resumable queues.

# Errors

Use typed outcomes for DependencyMissing / RevisionConflict / AuthorityRevoked / OutcomeUnknown. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `operation_id`, `original_intent_ref`, `last_durable_state`, `owner_receipt_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

See [D136-B](../../DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-b) (NotRun). Inject lost responses and restart; the original ID resolves without duplicate effect. Include a targeted mutation of the invariant above and verify unchanged committed state for rejected effects.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md#L3170) declares this planned path. Nothing here asserts implemented behavior. Extend [D136-B](../../DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-b) using only scoped synthetic fixtures:

Unresolved original outcome cannot create a dispatch. Once independently recovered, a proposed compensation refers to the original effect and separate approval; it neither rewrites history nor proves reversal.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
