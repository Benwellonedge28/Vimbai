# Ownership

This file owns the proposed test-only contract for synthetic Sync Server storage profile and cleanup scope fixture at `rust/apps/sync-server/tests/support/temporary_storage.rs` (companion design only). Exact [master](../../SYNC-SERVER-DESIGN.md) line 3315, SHA-256 `a0be27eba5e98fe3b6de1d64d289cdbf4a1f0999ecb3e1c344f79d9e08027156`; reviewed main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 and previous documentary overlays.



# Does not own

This file does not own opening storage or reading real replica data. It does not change repository source, create active test code, process private records or execute commands. Authoritative data and application behavior remain with their owners.

# Invariants

Proposed fixture record: `SyncStorageFixture{fixture_id,fake_store_ref,replica_scope_ref,profile_revision,cleanup_report_ref_or_absent}`. Fixture identity is explicit and immutable within a version. Expected results must be declared independently of observations; missing observations never imply successful behavior. Specific assertion: cleanup report cites wrong fake store ID; expected: reject cleanup attribution.

# Integration

```text
synthetic fixture catalogue and owner test contract
    ↓
rust/apps/sync-server/tests/support/temporary_storage.rs fixture description
    ↓
independent proposed acceptance case and evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of unrelated fixture identities or declared test cases. Fixtures are isolated per scope and batch limits are resource governance only; incomplete fixture coverage remains explicit.

# Determinism

Using identical synthetic fixture version, inputs and expected observation fields produces a stable expected result: reject cleanup attribution. A newer source revision requires a separate declared input identity rather than reusing a former result.

# Resource safety

No filesystem or database is opened; record fixture-owned cleanup and preserve unknown outcomes. The design permits only inert fixture metadata in this archive; any future fixture implementation requires independently verified cleanup and resource containment. Unproven cleanup is a separate explicit status.

# Errors

Fixture validation must distinguish missing, stale and contradictory metadata from an observed failed case. In particular, cleanup report cites wrong fake store ID, must not be classified as success or silently repaired.

# Serialization

Use a versioned synthetic test envelope containing `SyncStorageFixture{fixture_id,fake_store_ref,replica_scope_ref,profile_revision,cleanup_report_ref_or_absent}`, fixture_revision and expected/observed result roles. Opaque fake identifiers have no operational meaning; retain absence distinct from empty, and record provenance plus explicit NotRun.

# Testing

- `APPSUPPORT143-RUST-APPS-SYNC-SERVER-TESTS-SUPPORT-TEMPORARY-STORAGE-RS` — **NotRun (proposed synthetic test)**: cleanup report cites wrong fake store ID; expected: reject cleanup attribution.
- Proposed fixture envelope round-trip keeps exact scope IDs, original references, cleanup status and the expected versus observed distinction.

No test implementation or execution has occurred. A concrete test target and independently executed acceptance evidence must be qualified before runtime readiness.
