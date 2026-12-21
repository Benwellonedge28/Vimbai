# Ownership

This file owns the lib contract in Liabilities `src`. Planned Rust target: `src/lib.rs`; repository [design](../LIABILITIES-DESIGN.md) at pinned line 254. This is a design, not an implemented target.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Compose safe Rust ports and aggregate families with no side effects at initialization; prevent duplicated calculation, posting and owner logic. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

```text
Liability commands and authoritative adapters
   ↓
lib
   ↓
Scoped service API
```

Preserve producer-supplied revision and scope; consumers must distinguish observed, authorized, applied and independently confirmed states. No cross-owner effect is inferred from a transport acknowledgement.

# Scalability

No semantic limit is imposed on valid src records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by scope, obligation effective instant and scoped revision. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Admit writes using expected version and owner authorization; release locks before evidence-provider I/O.

# Errors

Use typed outcomes for InvalidScope / StaleRevision / MissingAuthority / UnsupportedBasis. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `scope`, `contract_version`, `operation_id`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

See [D137-A](../LIABILITIES-ACCEPTANCE-137.md#d137-a) (NotRun). Mutate one owner identity or effective rule revision; no new recognition or classified effect. Include a targeted mutation of the invariant above and verify unchanged committed state for rejected effects.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/liabilities/LIABILITIES-DESIGN.md#L254) declares this planned module, not an active implementation. Extend [D137-A](../LIABILITIES-ACCEPTANCE-137.md#d137-a) using isolated synthetic fixtures only.

Facade composes distinct classification and recognition ports. Foreign-Book confirmed amount does not satisfy local obligation and import makes zero owner writes.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
