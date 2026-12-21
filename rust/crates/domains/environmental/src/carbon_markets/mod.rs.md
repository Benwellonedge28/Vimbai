# Ownership

This file owns carbon_markets facade contract for Environmental module facade. Own exact direct child contract references: `batch.rs`, `carbon_credit.rs`, `claims/mod.rs`, `compliance_unit.rs`, `emission_allowance.rs`, `instrument_reference.rs`, `integrity/mod.rs`, `lifecycle/mod.rs`, `market_reference.rs`, `programme_reference.rs`, `quantity.rs`, `registry_reference.rs`, `renewable_certificate.rs`, `serial_number.rs`, `vintage.rs`, `voluntary_unit.rs`; each child owns semantics, no duplicate implementation. Instrument identity, vintage, quantity, source registry revision and supplied status remain distinct; no issuance, trading, settlement or externally binding claim performed
Exact master `rust/crates/domains/environmental/ENVIRONMENTAL-DESIGN.md:891`; owner-local planned document `rust/crates/domains/environmental/src/carbon_markets/mod.rs.md`. Design only.

# Does not own

This file does not own actual infrastructure actions, external decisions, runtime algorithms, credential handling, legal interpretation, financial recognition, storage mutation or owner effects. The named authoritative owners retain their responsibilities.

# Invariants

- Own exact direct child contract references: `batch.rs`, `carbon_credit.rs`, `claims/mod.rs`, `compliance_unit.rs`, `emission_allowance.rs`, `instrument_reference.rs`, `integrity/mod.rs`, `lifecycle/mod.rs`, `market_reference.rs`, `programme_reference.rs`, `quantity.rs`, `registry_reference.rs`, `renewable_certificate.rs`, `serial_number.rs`, `vintage.rs`, `voluntary_unit.rs`; each child owns semantics, no duplicate implementation. Instrument identity, vintage, quantity, source registry revision and supplied status remain distinct; no issuance, trading, settlement or externally binding claim performed
- Preserve original record/request identity, source scope, version and status evidence. Missing or unknown result is neither success nor confirmed failure.
- No unrelated private payload or real operational configuration is required.

# Integration

```text
synthetic records and supplied owner references
    ↓
carbon_markets facade contract
    ↓
documentary acceptance register
```

Accept scoped typed metadata, source revision and supplied result evidence; return referenced disposition with completeness preserved.

# Scalability

No semantic limit is imposed on scoped carbon_markets facade contract evidence records. Review in bounded batches with explicit continuation and partial disposition; no silent truncation.

# Determinism

Pin record identity, scope, source version, methodology or candidate edition and evidence time. Order by stable identities, not arrival. Equivalent pinned inputs yield equivalent findings; observations such as time/resource usage are not reproducible constants.

# Resource safety

Future code uses Safe Rust where applicable. Only scoped, non-sensitive documentary records and synthetic fixtures are required. Bound work, release fixture resources and mark interrupted review incomplete. No actual credentials, commands, infrastructure or external actions.

# Errors

Report incompatible scope/version, unavailable source, unknown owner result, conflicting evidence and incomplete work distinctly. Do not infer actual authority, completion or financial effects from metadata.

# Serialization

Use versioned typed evidence with original identities, source revision, scope, status and completeness. Preserve exact quantity/unit, opaque owner references, missing/null/unknown distinctions and result identity. NotRun is not executed evidence.

# Testing

Proposed fixture E141-5639 (NotRun): Verify all direct named child references resolve and request or label without external confirmation remains unconfirmed. Verify expected disposition under the specified invariant and compare replay with original record identity. Missing evidence remains incomplete. No runtime execution or actual qualification is represented.
