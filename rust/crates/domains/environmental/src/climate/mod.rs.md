# Ownership

This file owns climate facade boundary for Environmental owner-local child composition. Facade owns only named direct child contract references: `adaptation/mod.rs`, `climate_baseline.rs`, `climate_indicator.rs`, `climate_model_reference.rs`, `climate_observation.rs`, `climate_projection_reference.rs`, `climate_scenario_reference.rs`, `hazards/mod.rs`, `mitigation/mod.rs`, `transition/mod.rs`. Observed climate, projection, scenario assumptions, hazard exposure and mitigation activity remain distinct; scenario is not measured outcome
Exact master `rust/crates/domains/environmental/ENVIRONMENTAL-DESIGN.md:2020`; owner-local planned document `rust/crates/domains/environmental/src/climate/mod.rs.md`. Design only.

# Does not own

This file does not own actual infrastructure actions, external decisions, runtime algorithms, credential handling, legal interpretation, financial recognition, storage mutation or owner effects. The named authoritative owners retain their responsibilities.

# Invariants

- Facade owns only named direct child contract references: `adaptation/mod.rs`, `climate_baseline.rs`, `climate_indicator.rs`, `climate_model_reference.rs`, `climate_observation.rs`, `climate_projection_reference.rs`, `climate_scenario_reference.rs`, `hazards/mod.rs`, `mitigation/mod.rs`, `transition/mod.rs`. Observed climate, projection, scenario assumptions, hazard exposure and mitigation activity remain distinct; scenario is not measured outcome
- Preserve original record/request identity, source scope, version and status evidence. Missing or unknown result is neither success nor confirmed failure.
- No unrelated private payload or real operational configuration is required.

# Integration

```text
synthetic records and supplied owner references
    ↓
climate facade boundary
    ↓
documentary acceptance register
```

Accept scoped typed metadata, source revision and supplied result evidence; return referenced disposition with completeness preserved.

# Scalability

No semantic limit is imposed on scoped climate facade boundary evidence records. Review in bounded batches with explicit continuation and partial disposition; no silent truncation.

# Determinism

Pin record identity, scope, source version, methodology or candidate edition and evidence time. Order by stable identities, not arrival. Equivalent pinned inputs yield equivalent findings; observations such as time/resource usage are not reproducible constants.

# Resource safety

Future code uses Safe Rust where applicable. Only scoped, non-sensitive documentary records and synthetic fixtures are required. Bound work, release fixture resources and mark interrupted review incomplete. No actual credentials, commands, infrastructure or external actions.

# Errors

Report incompatible scope/version, unavailable source, unknown owner result, conflicting evidence and incomplete work distinctly. Do not infer actual authority, completion or financial effects from metadata.

# Serialization

Use versioned typed evidence with original identities, source revision, scope, status and completeness. Preserve exact quantity/unit, opaque owner references, missing/null/unknown distinctions and result identity. NotRun is not executed evidence.

# Testing

Proposed fixture E140-5691 (NotRun): Confirm every exact named child is present, with no duplicate flat module, and different scenario versions with same headline estimate cannot share evidence identity. Verify expected disposition under the specified invariant and compare replay with original record identity. Missing evidence remains incomplete. No runtime execution or actual qualification is represented.
