# Ownership

This file owns the proposed test-only contract for sync-server test-support facade over the exact named independent fixture modules at `rust/apps/sync-server/tests/support/mod.rs` (companion design only). Exact [master](../../SYNC-SERVER-DESIGN.md) line 3309, SHA-256 `a0be27eba5e98fe3b6de1d64d289cdbf4a1f0999ecb3e1c344f79d9e08027156`; reviewed main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 and previous documentary overlays.

Exact direct child design closure: every named master companion is present in the composed preview or in this package. Retain these links as target-specific prerequisites:

- [process_host.rs.md](process_host.rs.md)
- [test_client.rs.md](test_client.rs.md)
- [test_identity.rs.md](test_identity.rs.md)
- [test_book.rs.md](test_book.rs.md)
- [test_device.rs.md](test_device.rs.md)
- [temporary_storage.rs.md](temporary_storage.rs.md)
- [failure_injection.rs.md](failure_injection.rs.md)

# Does not own

This file does not own running aggregate tests, instantiating fake or real hosts, launching subprocesses or owning child fixture assertions. It does not change repository source, create active test code, process private records or execute commands. Authoritative data and application behavior remain with their owners.

# Invariants

Proposed fixture record: `sync-serverFixtureCatalogue{fixture_revision,child_fixture_refs,declared_target_refs,missing_fixture_refs,cleanup_report_refs}`. Fixture identity is explicit and immutable within a version. Expected results must be declared independently of observations; missing observations never imply successful behavior. Specific assertion: one declared sync-server child fixture is omitted from the proposed test catalogue; expected: retain incomplete sync-server fixture coverage rather than mark the aggregate ready.

# Integration

```text
synthetic fixture catalogue and owner test contract
    ↓
rust/apps/sync-server/tests/support/mod.rs fixture description
    ↓
independent proposed acceptance case and evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of unrelated fixture identities or declared test cases. Fixtures are isolated per scope and batch limits are resource governance only; incomplete fixture coverage remains explicit.

# Determinism

Using identical synthetic fixture version, inputs and expected observation fields produces a stable expected result: retain incomplete sync-server fixture coverage rather than mark the aggregate ready. A newer source revision requires a separate declared input identity rather than reusing a former result.

# Resource safety

No actual fixture is instantiated; aggregate cleanup reports remain child-attributed and never imply effects. The facade owns only declared composition. The design permits only inert fixture metadata in this archive; any future fixture implementation requires independently verified cleanup and resource containment. Unproven cleanup is a separate explicit status.

# Errors

Fixture validation must distinguish missing, stale and contradictory metadata from an observed failed case. In particular, one declared sync-server child fixture is omitted from the proposed test catalogue, must not be classified as success or silently repaired.

# Serialization

Use a versioned synthetic test envelope containing `sync-serverFixtureCatalogue{fixture_revision,child_fixture_refs,declared_target_refs,missing_fixture_refs,cleanup_report_refs}`, fixture_revision and expected/observed result roles. Opaque fake identifiers have no operational meaning; retain absence distinct from empty, and record provenance plus explicit NotRun.

# Testing

- `APPSUPPORT143-RUST-APPS-SYNC-SERVER-TESTS-SUPPORT-MOD-RS` — **NotRun (proposed synthetic test)**: one declared sync-server child fixture is omitted from the proposed test catalogue; expected: retain incomplete sync-server fixture coverage rather than mark the aggregate ready.
- Proposed fixture envelope round-trip keeps exact scope IDs, original references, cleanup status and the expected versus observed distinction.

No test implementation or execution has occurred. A concrete test target and independently executed acceptance evidence must be qualified before runtime readiness.
