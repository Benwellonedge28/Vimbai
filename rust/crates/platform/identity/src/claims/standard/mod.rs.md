# Ownership

This file owns documentary façade coverage for `src/claims/standard`; exact source `rust/crates/platform/identity/src/claims/standard/mod.rs` appears in `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 1173. Every direct child from the pinned master tree has a design companion:

- [audience.rs](audience.rs.md)
- [authentication_context.rs](authentication_context.rs.md)
- [authentication_methods.rs](authentication_methods.rs.md)
- [authentication_time.rs](authentication_time.rs.md)
- [issuer.rs](issuer.rs.md)
- [subject.rs](subject.rs.md)

# Does not own

No Rust declarations, authentication/credential algorithms, protocol operations, actual authority or permissions are implemented. Child contracts retain their separate reference-only responsibilities.

# Invariants

Every listed canonical direct child is covered by a design; absence of any companion makes façade design coverage incomplete. Status references, original request identities and independent owner evidence remain distinct. No source activation or auth/security qualification is inferred.

# Integration

```text
Platform Identity documentary child interfaces
    ↓
src/claims/standard
    ↓
opaque identity-record reference consumers
```

# Scalability

No semantic limit is imposed on legitimate scoped documentary references. Bounded work preserves explicit incomplete coverage.

# Determinism

Use exact canonical child identities and recorded editions; child order does not change source-specific result meanings.

# Resource safety

Use safe Rust and bounded, synthetic opaque references only. No personal data, live authentication, credential values or secret material.

# Errors

Missing child, contradictory source revision and unknown owner evidence remain distinct; no qualification inferred.

# Serialization

No independent format; approved child record contracts retain ownership of typed IDs, editions, opaque evidence and statuses.

# Testing

Proposed EXT143-10411 (NotRun). Synthetic documentary fixture: remove companion audience.rs. Expected: identify the exact missing direct child, façade coverage remains incomplete, other children preserved. No runtime or authentication acceptance performed.
