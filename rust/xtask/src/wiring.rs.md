# Duplicate registration and wiring

Pinned source: [rust/xtask/src/wiring.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/wiring.rs). Git blob `a007ce34f8f4b8b5c28e61af45222975dd86452d`.

**Observed at the pin.** duplicate_calculator_registrations, duplicate_gateway_paths, duplicate_service_names, identical_source_files and resurrected_duplicates report distinct collisions.

**Implementation and preservation contract.** Keep read-only scan and original collision keys; no runtime routing or compilation claims.

**Acceptance and floor.** Duplicate calculator and route report independently; identical files and resurrected services are not independent owners.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
