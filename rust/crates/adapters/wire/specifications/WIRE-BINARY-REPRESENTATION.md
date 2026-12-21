# Ownership

This file owns the normative Wire binary representation representation rules across codec profiles. The approved master lists this exact document at [WIRE-DESIGN.md, line 2961](../WIRE-DESIGN.md#L2961). Existing implementation-facing design: [`rust/crates/adapters/wire/src/formats/mod.rs.md`](../src/formats/mod.rs.md). This is a specification contract, not implementation or execution evidence.

# Does not own

This file does not own authoritative domain calculations, data mutation, execution, policy decisions or durable posting. Preserve the boundary to [`rust/crates/adapters/wire/WIRE-DESIGN.md`](../WIRE-DESIGN.md). Wire represents owner evidence as scoped opaque references and cannot independently qualify that evidence.

# Invariants

Binary codec cannot collapse unknown and omitted fields or silently truncate exact data. The wire validation result is separate from any authoritative owner outcome, including an unknown outcome.

# Integration

```text
Wire producer under declared owner schema
   ↓
Wire binary representation specification
   ↓
consumer using the declared representation profile
```

Validate the declared representation, then pass only the typed result and original scope to the consumer; unresolved owner outcomes remain unresolved. The implementation contract remains in [`rust/crates/adapters/wire/src/formats/mod.rs.md`](../src/formats/mod.rs.md).

# Scalability

No semantic limit is imposed on records conforming to the binary representation profile. Process bounded work according to caller configuration and report incomplete or rejected work rather than substitute a smaller valid record. Preserve the original operation reference on continuation.

# Determinism

For a fixed declared schema and profile revision, equivalent typed input, owner references and explicit presence produce the same representation decision. Do not substitute a current owner revision, implicit defaults or a different operation identity when resolving a replay.

# Resource safety

Use safe Rust in implementation. Validate the declared profile and record shape before allocating or materializing data beyond configured limits. Release temporary representation state on cancellation; retain previously qualified records and return a scoped incomplete result. Do not include payload contents in failure diagnostics.

# Errors

The proposed descriptive classification `TruncatedBinary` identifies the specific invalid or unresolved condition above; reconcile it with [`rust/crates/adapters/wire/src/errors/wire_error.rs.md`](../src/errors/wire_error.rs.md) before implementation rather than mint an incompatible public code. Distinguish malformed input, unsupported profile, unavailable owner evidence and exhausted resources; never relabel them as success.

# Serialization

Keep the representation schema identifier and revision with binary format identifier, profile revision, schema reference. These are logical fields, not unilateral public wire key names; use the authoritative schema contract. Distinguish omitted, explicit null, invalid and exact zero when applicable; preserve units, exact precision, and opaque reference scope. Unknown fields follow the declared compatibility profile.

# Testing

**Proposed; NotRun.** Reject a shortened binary frame even if its decoded prefix has a plausible zero value. Compare the resulting representation, qualified owner outcome and error classification where applicable. Repetition under the same profile must reproduce the result; no runtime acceptance or feature execution is claimed.
