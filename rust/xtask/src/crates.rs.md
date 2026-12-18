# Service placement and Safe Rust structure

Pinned source: [rust/xtask/src/crates.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/crates.rs). Git blob `42445495db104f2b152b2feab81a519b7ad07392`.

**Observed at the pin.** store_service_modules, store_declared_domains and services_without_a_crate reconcile adapter/service placement; separate helpers check unsafe, test roots and split domains.

**Implementation and preservation contract.** Preserve private adapter module exceptions and prevent duplication of domain authority. Text scans do not prove runtime registration or compiled feature coverage.

**Acceptance and floor.** Fixtures for stray adapter domain, unnamed costing service, new unsafe first-party unit and allowed private primitive must remain distinguishable.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
