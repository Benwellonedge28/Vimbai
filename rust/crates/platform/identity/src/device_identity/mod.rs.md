# Ownership

This file owns documentary façade coverage for `src/device_identity`; exact source `rust/crates/platform/identity/src/device_identity/mod.rs` appears in `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 1572. Every direct child from the pinned master tree has a design companion:

- [authentication_evidence.rs](authentication_evidence.rs.md)
- [device_attestation_binding.rs](device_attestation_binding.rs.md)
- [device_authentication.rs](device_authentication.rs.md)
- [device_credential.rs](device_credential.rs.md)
- [device_key_binding.rs](device_key_binding.rs.md)
- [device_principal.rs](device_principal.rs.md)
- [device_proof.rs](device_proof.rs.md)
- [device_reference.rs](device_reference.rs.md)
- [device_registration.rs](device_registration.rs.md)
- [device_revocation.rs](device_revocation.rs.md)
- [device_status_binding.rs](device_status_binding.rs.md)

# Does not own

No Rust declarations, authentication/credential algorithms, protocol operations, actual authority or permissions are implemented. Child contracts retain their separate reference-only responsibilities.

# Invariants

Every listed canonical direct child is covered by a design; absence of any companion makes façade design coverage incomplete. Status references, original request identities and independent owner evidence remain distinct. No source activation or auth/security qualification is inferred.

# Integration

```text
Platform Identity documentary child interfaces
    ↓
src/device_identity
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

Proposed EXT142-10485 (NotRun). Synthetic documentary fixture: remove companion authentication_evidence.rs. Expected: identify the exact missing direct child, façade coverage remains incomplete, other children preserved. No runtime or authentication acceptance performed.
