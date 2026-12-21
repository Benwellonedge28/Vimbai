# Ownership

This file owns the overarching documentary boundary for independently reported recovery case lifecycle status and current authority evidence distinction. Exact canonical master location `rust/crates/platform/identity/docs/subsystems/RECOVERY.md` at `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 2701. Existing [flat module root design](../../src/recovery.rs.md) is retained; its nested child companions are now present. Under master lines 331–335 the flat module remains the root; competing mod.rs is prohibited. This contract addresses cross-subsystem consistency rather than owning individual leaves.

# Does not own

No actual credential, account or recovery operation, secret data, authentication processing, grant of authority or private claim values. Identity owns operational records; Domain Identity economic subjects, Security protective decisions, Access Control grants and Tenancy membership remain separate. Existing source and prior design bytes are unchanged.

# Invariants

- Synthetic recovery case response absent after request acknowledgement. Expected: Original case status stays unknown and no restored account or current credential eligibility inferred.
- Original request, scoped identity, source edition, owner result and independent permission evidence remain distinct. Unknown after handoff retains original identity.
- Existing flat module source remains authoritative module root; nested companions are planned documentary references, not a compiled replacement.

# Integration

```text
recovery.rs existing owner root and nested documentary references
    ↓
recovery cross-subsystem evidence contract
    ↓
Platform Identity source and independent authority consumers
```

# Scalability

No semantic limit is imposed on scoped documentary references for independently reported recovery case lifecycle status and current authority evidence distinction. Use bounded work and explicit missing coverage.

# Determinism

Same source revisions, namespace and independent outcome citations give the same documentary state. Preserve historical evidence during migration.

# Resource safety

Safe Rust; opaque bounded synthetic records only. No secret values, live processing, bypass or credential procedures.

# Errors

Distinguish missing evidence, conflicting identity, unsupported status and unknown owner result; no inferred success, permission or validity.

# Serialization

Use existing typed identity, scope, revision and reported result representations; no raw personal data, credentials or active protocol messages.

# Testing

Proposed EXT143-10270 (NotRun). Synthetic fixture: Synthetic recovery case response absent after request acknowledgement. Expected: Original case status stays unknown and no restored account or current credential eligibility inferred. Verify exact independent source/owner evidence and no competing flat root; no runtime acceptance asserted.
