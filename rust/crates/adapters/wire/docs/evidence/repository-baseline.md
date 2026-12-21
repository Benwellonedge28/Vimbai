# Ownership

This file owns the baseline qualification evidence procedure. The approved master lists this exact document at [WIRE-DESIGN.md, line 3782](../../WIRE-DESIGN.md#L3782). Existing implementation-facing design: [`rust/crates/adapters/wire/src/foundation/mod.rs.md`](../../src/foundation/mod.rs.md). This is a qualification workflow contract, not implementation or execution evidence.

Canonical placement: rust/crates/adapters/wire/docs/evidence/repository-baseline.md. Original candidate alias rust/crates/adapters/wire/docs/verification/repository-baseline.md reconciled to the exact master tree root.

# Does not own

This file does not own authoritative domain calculations, data mutation, execution, policy decisions or durable posting. Preserve the boundary to [`rust/crates/adapters/wire/WIRE-DESIGN.md`](../../WIRE-DESIGN.md). Wire represents owner evidence as scoped opaque references and cannot independently qualify that evidence.

# Invariants

Baseline records exact tracked path and pin, not a future master tree. Retain actual flat source even when master prints a nested path. The wire validation result is separate from any authoritative owner outcome, including an unknown outcome.

# Integration

```text
Wire producer under declared owner schema
   ↓
Wire repository baseline qualification workflow
   ↓
owner-qualified consumer of the converted record
```

Validate the declared representation, then pass only the typed result and original scope to the consumer; unresolved owner outcomes remain unresolved. The implementation contract remains in [`rust/crates/adapters/wire/src/foundation/mod.rs.md`](../../src/foundation/mod.rs.md).

# Scalability

No semantic limit is imposed on records conforming to the repository baseline profile. Process bounded work according to caller configuration and report incomplete or rejected work rather than substitute a smaller valid record. Preserve the original operation reference on continuation.

# Determinism

For a fixed declared schema and profile revision, equivalent typed input, owner references and explicit presence produce the same representation decision. Do not substitute a current owner revision, implicit defaults or a different operation identity when resolving a replay.

# Resource safety

Use safe Rust in implementation. Validate the declared profile and record shape before allocating or materializing data beyond configured limits. Release temporary representation state on cancellation; retain previously qualified records and return a scoped incomplete result. Do not include payload contents in failure diagnostics.

# Errors

The proposed descriptive classification `BaselinePathConflict` identifies the specific invalid or unresolved condition above; reconcile it with [`rust/crates/adapters/wire/src/errors/wire_error.rs.md`](../../src/errors/wire_error.rs.md) before implementation rather than mint an incompatible public code. Distinguish malformed input, unsupported profile, unavailable owner evidence and exhausted resources; never relabel them as success.

# Serialization

Keep the representation schema identifier and revision with tree revision, exact file path, file digest. These are logical fields, not unilateral public wire key names; use the authoritative schema contract. Distinguish omitted, explicit null, invalid and exact zero when applicable; preserve units, exact precision, and opaque reference scope. Unknown fields follow the declared compatibility profile.

# Testing

**Proposed; NotRun.** Compare existing src/http.rs and invalid printed src/http.rs/mod.rs; mark second as blocked. Compare the resulting representation, qualified owner outcome and error classification where applicable. Repetition under the same profile must reproduce the result; no runtime acceptance or feature execution is claimed.
