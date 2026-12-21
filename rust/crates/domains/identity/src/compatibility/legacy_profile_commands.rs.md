# Ownership

This file owns the proposed typed domain identity reference interface for legacy_profile_commands at src/compatibility/legacy_profile_commands.rs. Exact revised architecture: rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 1942, pinned bytes checked f92f21c. LegacyProfileCommandDescription {legacy_contract_ref, command_kind_ref, target_descriptor_ref, compatibility_edition, owner_result_state}

# Does not own

This file does not own actual identity data, credentials, protected evidence content, legal or access decisions, authorization, financial effects, active code/configuration, data disclosure, provider operations or live workload execution. Domain Identity owns economic identity descriptor meaning; relevant authoritative owners retain their actual decisions and behavior.

# Invariants

- Legacy interface description does not execute creation/update or change record identity. Compatibility must preserve approved semantics and not insecure authority behavior.
- Scope, reference kind, edition and owner attribution remain explicit.
- Documentary qualification is not implementation, successful test execution or authority.

# Integration

```text
synthetic owner-attributed reference description
    ↓
legacy_profile_commands abstract domain-specific interface
    ↓
design review/evidence consumer
```

No actual operation or real data processing is specified.

# Scalability

No semantic limit is imposed on the number of typed scope-specific legacy_profile_commands descriptions. Existing resource governance belongs to Runtime/Database and actual owning components.

# Determinism

Equal synthetic reference metadata and owner-observation states retain meaning. Missing, Unknown, NotRun and reported outcomes stay distinct; unlike scope or edition may not merge merely because a label matches.

# Resource safety

Only invented descriptor labels, no personal records, real identifiers, credential material, actual evidence, authority operations, private information, network endpoints, live queries or external communication.

# Errors

Missing owner attribution, mismatched scope/edition, absent or unsupported observation is a separate unresolved descriptor state. Retain an upstream negative result as an observation, not a new governance decision.

# Serialization

Illustrative typed fields in Ownership are metadata-reference, scope, edition and reported-state descriptions. Preserve absent versus explicit Unknown. No credential, actual record, wire or persistence format defined.

# Testing

Proposed synthetic case ID144-7338 — NotRun: Mock command L1 at legacy edition v1 targets K1, target edition v2 unverified. No successful operation. No actual identity, protected operation or runtime behavior tested.
