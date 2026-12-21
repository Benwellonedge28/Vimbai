# Ownership

This file owns incidents facade contract for Environmental facade closure. Owns only direct child documentary interfaces: `src/incidents/affected_population_reference.rs`, `src/incidents/affected_resource.rs`, `src/incidents/environmental_damage.rs`, `src/incidents/incident.rs`, `src/incidents/incident_classification.rs`, `src/incidents/incident_evidence.rs`, `src/incidents/incident_location.rs`, `src/incidents/incident_severity.rs`, `src/incidents/incident_source.rs`, `src/incidents/incident_time.rs`, `src/incidents/response/mod.rs`, `src/incidents/types/mod.rs`. No action mechanism, legal conclusion, permission or actual access; each child preserves source owner reference and unresolved status.
Exact master `rust/crates/domains/environmental/ENVIRONMENTAL-DESIGN.md:1877`; owner-local planned document `rust/crates/domains/environmental/src/incidents/mod.rs.md`. Design only.

# Does not own

This file does not own actual infrastructure actions, external decisions, runtime algorithms, credential handling, legal interpretation, financial recognition, storage mutation or owner effects. The named authoritative owners retain their responsibilities.

# Invariants

- Owns only direct child documentary interfaces: `src/incidents/affected_population_reference.rs`, `src/incidents/affected_resource.rs`, `src/incidents/environmental_damage.rs`, `src/incidents/incident.rs`, `src/incidents/incident_classification.rs`, `src/incidents/incident_evidence.rs`, `src/incidents/incident_location.rs`, `src/incidents/incident_severity.rs`, `src/incidents/incident_source.rs`, `src/incidents/incident_time.rs`, `src/incidents/response/mod.rs`, `src/incidents/types/mod.rs`. No action mechanism, legal conclusion, permission or actual access; each child preserves source owner reference and unresolved status.
- Preserve original record/request identity, source scope, version and status evidence. Missing or unknown result is neither success nor confirmed failure.
- No unrelated private payload or real operational configuration is required.

# Integration

```text
synthetic records and supplied owner references
    ↓
incidents facade contract
    ↓
documentary acceptance register
```

Accept scoped typed metadata, source revision and supplied result evidence; return referenced disposition with completeness preserved.

# Scalability

No semantic limit is imposed on scoped incidents facade contract evidence records. Review in bounded batches with explicit continuation and partial disposition; no silent truncation.

# Determinism

Pin record identity, scope, source version, methodology or candidate edition and evidence time. Order by stable identities, not arrival. Equivalent pinned inputs yield equivalent findings; observations such as time/resource usage are not reproducible constants.

# Resource safety

Future code uses Safe Rust where applicable. Only scoped, non-sensitive documentary records and synthetic fixtures are required. Bound work, release fixture resources and mark interrupted review incomplete. No actual credentials, commands, infrastructure or external actions.

# Errors

Report incompatible scope/version, unavailable source, unknown owner result, conflicting evidence and incomplete work distinctly. Do not infer actual authority, completion or financial effects from metadata.

# Serialization

Use versioned typed evidence with original identities, source revision, scope, status and completeness. Preserve exact quantity/unit, opaque owner references, missing/null/unknown distinctions and result identity. NotRun is not executed evidence.

# Testing

Proposed fixture E141B-6140 (NotRun): All exact direct child contracts are present, owner identities and scoped evidence preserved, and absent external result remains incomplete. Verify expected disposition under the specified invariant and compare replay with original record identity. Missing evidence remains incomplete. No runtime execution or actual qualification is represented.
