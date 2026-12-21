# Ownership

This file owns documentary façade coverage for `src/recovery/assisted`; exact source `rust/crates/platform/identity/src/recovery/assisted/mod.rs` appears in `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 1680. Every direct child from the pinned master tree has a design companion:

- [approval_binding.rs](approval_binding.rs.md)
- [assisted_recovery_request.rs](assisted_recovery_request.rs.md)
- [assisted_recovery_result.rs](assisted_recovery_result.rs.md)
- [recovery_evidence_binding.rs](recovery_evidence_binding.rs.md)

# Does not own

No Rust declarations, authentication/credential algorithms, protocol operations, actual authority or permissions are implemented. Child contracts retain their separate reference-only responsibilities.

# Invariants

Every listed canonical direct child is covered by a design; absence of any companion makes façade design coverage incomplete. Status references, original request identities and independent owner evidence remain distinct. No source activation or auth/security qualification is inferred.

# Integration

```text
Platform Identity documentary child interfaces
    ↓
src/recovery/assisted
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

Proposed EXT143-10835 (NotRun). Synthetic documentary fixture: remove companion approval_binding.rs. Expected: identify the exact missing direct child, façade coverage remains incomplete, other children preserved. No runtime or authentication acceptance performed.
