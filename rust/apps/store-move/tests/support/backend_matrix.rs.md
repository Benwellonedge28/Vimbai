# Ownership

This file owns the proposed test-only contract for backend profile pair test inventory fixture at `rust/apps/store-move/tests/support/backend_matrix.rs` (companion design only). Exact [master](../../STORE-MOVE-DESIGN.md) line 2966, SHA-256 `dc4e104a75baee27b2a3e7db4b280379df0270c168b008f1d85b00106cd24cb6`; reviewed main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 and previous documentary overlays.



# Does not own

This file does not own connecting to or provisioning databases. It does not change repository source, create active test code, process private records or execute commands. Authoritative data and application behavior remain with their owners.

# Invariants

Proposed fixture record: `BackendCase{case_id,source_profile_ref,target_profile_ref,fixture_revision,required_evidence_refs}`. Fixture identity is explicit and immutable within a version. Expected results must be declared independently of observations; missing observations never imply successful behavior. Specific assertion: file→file fixture report substituted for SQLite→PostgreSQL; expected: mark backend pair mismatch and expected NotRun.

# Integration

```text
synthetic fixture catalogue and owner test contract
    ↓
rust/apps/store-move/tests/support/backend_matrix.rs fixture description
    ↓
independent proposed acceptance case and evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of unrelated fixture identities or declared test cases. Fixtures are isolated per scope and batch limits are resource governance only; incomplete fixture coverage remains explicit.

# Determinism

Using identical synthetic fixture version, inputs and expected observation fields produces a stable expected result: mark backend pair mismatch and expected NotRun. A newer source revision requires a separate declared input identity rather than reusing a former result.

# Resource safety

Profiles are declared descriptors; no credentials, connection strings, or live backend discovery. The design permits only inert fixture metadata in this archive; any future fixture implementation requires independently verified cleanup and resource containment. Unproven cleanup is a separate explicit status.

# Errors

Fixture validation must distinguish missing, stale and contradictory metadata from an observed failed case. In particular, file→file fixture report substituted for SQLite→PostgreSQL, must not be classified as success or silently repaired.

# Serialization

Use a versioned synthetic test envelope containing `BackendCase{case_id,source_profile_ref,target_profile_ref,fixture_revision,required_evidence_refs}`, fixture_revision and expected/observed result roles. Opaque fake identifiers have no operational meaning; retain absence distinct from empty, and record provenance plus explicit NotRun.

# Testing

- `APPSUPPORT143-RUST-APPS-STORE-MOVE-TESTS-SUPPORT-BACKEND-MATRIX-RS` — **NotRun (proposed synthetic test)**: file→file fixture report substituted for SQLite→PostgreSQL; expected: mark backend pair mismatch and expected NotRun.
- Proposed fixture envelope round-trip keeps exact scope IDs, original references, cleanup status and the expected versus observed distinction.

No test implementation or execution has occurred. A concrete test target and independently executed acceptance evidence must be qualified before runtime readiness.
