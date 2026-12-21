# Ownership

This file owns documentary façade coverage for `src/protocols/saml`; exact source `rust/crates/platform/identity/src/protocols/saml/mod.rs` appears in `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 1391. Every direct child from the pinned master tree has a design companion:

- [assertion_binding.rs](assertion_binding.rs.md)
- [audience_validation.rs](audience_validation.rs.md)
- [canonicalization_provider.rs](canonicalization_provider.rs.md)
- [metadata.rs](metadata.rs.md)
- [recipient_validation.rs](recipient_validation.rs.md)
- [replay_prevention.rs](replay_prevention.rs.md)
- [response_validation.rs](response_validation.rs.md)
- [signature_validation.rs](signature_validation.rs.md)

# Does not own

No Rust declarations, authentication/credential algorithms, protocol operations, actual authority or permissions are implemented. Child contracts retain their separate reference-only responsibilities.

# Invariants

Every listed canonical direct child is covered by a design; absence of any companion makes façade design coverage incomplete. Status references, original request identities and independent owner evidence remain distinct. No source activation or auth/security qualification is inferred.

# Integration

```text
Platform Identity documentary child interfaces
    ↓
src/protocols/saml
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

Proposed EXT142-10789 (NotRun). Synthetic documentary fixture: remove companion assertion_binding.rs. Expected: identify the exact missing direct child, façade coverage remains incomplete, other children preserved. No runtime or authentication acceptance performed.
