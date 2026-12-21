# Ownership

This file owns the proposed test-only contract for synthetic same-backend schema revision preservation fixture at `rust/apps/store-move/tests/backends/postgres_to_postgres.rs` (companion design only). Exact [master](../../STORE-MOVE-DESIGN.md) line 3005, SHA-256 `dc4e104a75baee27b2a3e7db4b280379df0270c168b008f1d85b00106cd24cb6`; reviewed main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 and previous documentary overlays.



# Does not own

This file does not own connecting live PostgreSQL or executing migration. It does not change repository source, create active test code, process private records or execute commands. Authoritative data and application behavior remain with their owners.

# Invariants

Proposed fixture record: `PostgresPairFixture{source_schema_revision,target_schema_revision,source_snapshot_ref,reported_target_snapshot_ref,comparison_report_ref}`. Fixture identity is explicit and immutable within a version. Expected results must be declared independently of observations; missing observations never imply successful behavior. Specific assertion: fixture target snapshot report cites incompatible source schema revision; expected: expected stale/incompatible mapping.

# Integration

```text
synthetic fixture catalogue and owner test contract
    ↓
rust/apps/store-move/tests/backends/postgres_to_postgres.rs fixture description
    ↓
independent proposed acceptance case and evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of unrelated fixture identities or declared test cases. Fixtures are isolated per scope and batch limits are resource governance only; incomplete fixture coverage remains explicit.

# Determinism

Using identical synthetic fixture version, inputs and expected observation fields produces a stable expected result: expected stale/incompatible mapping. A newer source revision requires a separate declared input identity rather than reusing a former result.

# Resource safety

Synthetic report records only; no database connections or credentials. The design permits only inert fixture metadata in this archive; any future fixture implementation requires independently verified cleanup and resource containment. Unproven cleanup is a separate explicit status.

# Errors

Fixture validation must distinguish missing, stale and contradictory metadata from an observed failed case. In particular, fixture target snapshot report cites incompatible source schema revision, must not be classified as success or silently repaired.

# Serialization

Use a versioned synthetic test envelope containing `PostgresPairFixture{source_schema_revision,target_schema_revision,source_snapshot_ref,reported_target_snapshot_ref,comparison_report_ref}`, fixture_revision and expected/observed result roles. Opaque fake identifiers have no operational meaning; retain absence distinct from empty, and record provenance plus explicit NotRun.

# Testing

- `APPEVIDENCE143-RUST-APPS-STORE-MOVE-TESTS-BACKENDS-POSTGRES-TO-POSTGRES-RS` — **NotRun (proposed synthetic test)**: fixture target snapshot report cites incompatible source schema revision; expected: expected stale/incompatible mapping.
- Proposed fixture envelope round-trip keeps exact scope IDs, original references, cleanup status and the expected versus observed distinction.

No test implementation or execution has occurred. A concrete test target and independently executed acceptance evidence must be qualified before runtime readiness.
