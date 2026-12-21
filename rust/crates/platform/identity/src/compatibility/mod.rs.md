# Ownership

This file owns documentary façade coverage for `src/compatibility`; exact source `rust/crates/platform/identity/src/compatibility/mod.rs` appears in `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 2275. Every direct child from the pinned master tree has a design companion:

- [compatibility_validation.rs](compatibility_validation.rs.md)
- [contract_version.rs](contract_version.rs.md)
- [deprecation.rs](deprecation.rs.md)
- [legacy_account_exports.rs](legacy_account_exports.rs.md)
- [legacy_authentication_commands.rs](legacy_authentication_commands.rs.md)
- [legacy_authentication_responses.rs](legacy_authentication_responses.rs.md)
- [legacy_error_codes.rs](legacy_error_codes.rs.md)
- [legacy_provider_mapping.rs](legacy_provider_mapping.rs.md)
- [legacy_service_routes.rs](legacy_service_routes.rs.md)
- [legacy_session_responses.rs](legacy_session_responses.rs.md)
- [legacy_token_claims.rs](legacy_token_claims.rs.md)

# Does not own

No Rust declarations, authentication/credential algorithms, protocol operations, actual authority or permissions are implemented. Child contracts retain their separate reference-only responsibilities.

# Invariants

Every listed canonical direct child is covered by a design; absence of any companion makes façade design coverage incomplete. Status references, original request identities and independent owner evidence remain distinct. No source activation or auth/security qualification is inferred.

# Integration

```text
Platform Identity documentary child interfaces
    ↓
src/compatibility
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

Proposed EXT142-10431 (NotRun). Synthetic documentary fixture: remove companion compatibility_validation.rs. Expected: identify the exact missing direct child, façade coverage remains incomplete, other children preserved. No runtime or authentication acceptance performed.
