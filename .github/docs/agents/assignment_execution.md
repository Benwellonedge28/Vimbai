# Ownership

This file owns assigned work result evidence view for owner-local documentary architecture and evidence. Assignment identity, requested paths, candidate revision, reviewed result and actual verification evidence independent; no new agent policy or authority.
Exact master `.github/GITHUB-DESIGN.md:2240`; owner-local planned document `.github/docs/agents/assignment_execution.md`. Design only.

# Does not own

This file does not own actual infrastructure actions, external decisions, runtime algorithms, credential handling, legal interpretation, financial recognition, storage mutation or owner effects. The named authoritative owners retain their responsibilities.

# Invariants

- Assignment identity, requested paths, candidate revision, reviewed result and actual verification evidence independent; no new agent policy or authority.
- Preserve original record/request identity, source scope, version and status evidence. Missing or unknown result is neither success nor confirmed failure.
- No unrelated private payload or real operational configuration is required.

# Integration

```text
synthetic records and supplied owner references
    ↓
assigned work result evidence view
    ↓
documentary acceptance register
```

Accept scoped typed metadata, source revision and supplied result evidence; return referenced disposition with completeness preserved.

# Scalability

No semantic limit is imposed on scoped assigned work result evidence view evidence records. Review in bounded batches with explicit continuation and partial disposition; no silent truncation.

# Determinism

Pin record identity, scope, source version, methodology or candidate edition and evidence time. Order by stable identities, not arrival. Equivalent pinned inputs yield equivalent findings; observations such as time/resource usage are not reproducible constants.

# Resource safety

Future code uses Safe Rust where applicable. Only scoped, non-sensitive documentary records and synthetic fixtures are required. Bound work, release fixture resources and mark interrupted review incomplete. No actual credentials, commands, infrastructure or external actions.

# Errors

Report incompatible scope/version, unavailable source, unknown owner result, conflicting evidence and incomplete work distinctly. Do not infer actual authority, completion or financial effects from metadata.

# Serialization

Use versioned typed evidence with original identities, source revision, scope, status and completeness. Preserve exact quantity/unit, opaque owner references, missing/null/unknown distinctions and result identity. NotRun is not executed evidence.

# Testing

Proposed fixture META142-142 (NotRun): Assigned design with no verification result remains incomplete. Verify expected disposition under the specified invariant and compare replay with original record identity. Missing evidence remains incomplete. No runtime execution or actual qualification is represented.
