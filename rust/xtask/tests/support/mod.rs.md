# Ownership

This file owns the proposed test-only contract for xtask test-support facade over the exact named independent fixture modules at `rust/xtask/tests/support/mod.rs` (companion design only). Exact [master](../../XTASK-DESIGN.md) line 3343, SHA-256 `7a2870f3b2e23f48c62a4a9b7b19aa5e76964db722a7abc84d8d3a853e428bea`; reviewed main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 and previous documentary overlays.

Exact direct child design closure: every named master companion is present in the composed preview or in this package. Retain these links as target-specific prerequisites:

- [temporary_repository.rs.md](temporary_repository.rs.md)
- [synthetic_workspace.rs.md](synthetic_workspace.rs.md)
- [fixture_builder.rs.md](fixture_builder.rs.md)
- [subprocess_fixture.rs.md](subprocess_fixture.rs.md)
- [failure_injection.rs.md](failure_injection.rs.md)

# Does not own

This file does not own running aggregate tests, instantiating fake or real hosts, launching subprocesses or owning child fixture assertions. It does not change repository source, create active test code, process private records or execute commands. Authoritative data and application behavior remain with their owners.

# Invariants

Proposed fixture record: `xtaskFixtureCatalogue{fixture_revision,child_fixture_refs,declared_target_refs,missing_fixture_refs,cleanup_report_refs}`. Fixture identity is explicit and immutable within a version. Expected results must be declared independently of observations; missing observations never imply successful behavior. Specific assertion: one declared xtask child fixture is omitted from the proposed test catalogue; expected: retain incomplete xtask fixture coverage rather than mark the aggregate ready.

# Integration

```text
synthetic fixture catalogue and owner test contract
    ↓
rust/xtask/tests/support/mod.rs fixture description
    ↓
independent proposed acceptance case and evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of unrelated fixture identities or declared test cases. Fixtures are isolated per scope and batch limits are resource governance only; incomplete fixture coverage remains explicit.

# Determinism

Using identical synthetic fixture version, inputs and expected observation fields produces a stable expected result: retain incomplete xtask fixture coverage rather than mark the aggregate ready. A newer source revision requires a separate declared input identity rather than reusing a former result.

# Resource safety

No actual fixture is instantiated; aggregate cleanup reports remain child-attributed and never imply effects. The facade owns only declared composition. The design permits only inert fixture metadata in this archive; any future fixture implementation requires independently verified cleanup and resource containment. Unproven cleanup is a separate explicit status.

# Errors

Fixture validation must distinguish missing, stale and contradictory metadata from an observed failed case. In particular, one declared xtask child fixture is omitted from the proposed test catalogue, must not be classified as success or silently repaired.

# Serialization

Use a versioned synthetic test envelope containing `xtaskFixtureCatalogue{fixture_revision,child_fixture_refs,declared_target_refs,missing_fixture_refs,cleanup_report_refs}`, fixture_revision and expected/observed result roles. Opaque fake identifiers have no operational meaning; retain absence distinct from empty, and record provenance plus explicit NotRun.

# Testing

- `APPSUPPORT143-RUST-XTASK-TESTS-SUPPORT-MOD-RS` — **NotRun (proposed synthetic test)**: one declared xtask child fixture is omitted from the proposed test catalogue; expected: retain incomplete xtask fixture coverage rather than mark the aggregate ready.
- Proposed fixture envelope round-trip keeps exact scope IDs, original references, cleanup status and the expected versus observed distinction.

No test implementation or execution has occurred. A concrete test target and independently executed acceptance evidence must be qualified before runtime readiness.
