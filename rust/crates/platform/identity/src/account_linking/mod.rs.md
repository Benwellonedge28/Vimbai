# Ownership

This file owns documentary façade coverage for `src/account_linking`; exact source `rust/crates/platform/identity/src/account_linking/mod.rs` appears in `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 1507. Every direct child from the pinned master tree has a design companion:

- [account_link.rs](account_link.rs.md)
- [duplicate_link_detection.rs](duplicate_link_detection.rs.md)
- [economic_identity_reference.rs](economic_identity_reference.rs.md)
- [external_account_link.rs](external_account_link.rs.md)
- [link_context.rs](link_context.rs.md)
- [link_evidence.rs](link_evidence.rs.md)
- [link_history.rs](link_history.rs.md)
- [link_request.rs](link_request.rs.md)
- [link_validation.rs](link_validation.rs.md)
- [local_account_link.rs](local_account_link.rs.md)
- [unlink_request.rs](unlink_request.rs.md)
- [unlink_validation.rs](unlink_validation.rs.md)

# Does not own

No Rust declarations, authentication/credential algorithms, protocol operations, actual authority or permissions are implemented. Child contracts retain their separate reference-only responsibilities.

# Invariants

Every listed canonical direct child is covered by a design; absence of any companion makes façade design coverage incomplete. Status references, original request identities and independent owner evidence remain distinct. No source activation or auth/security qualification is inferred.

# Integration

```text
Platform Identity documentary child interfaces
    ↓
src/account_linking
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

Proposed EXT142-10295 (NotRun). Synthetic documentary fixture: remove companion account_link.rs. Expected: identify the exact missing direct child, façade coverage remains incomplete, other children preserved. No runtime or authentication acceptance performed.
