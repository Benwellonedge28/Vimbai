# Ownership

This file owns the proposed test-only contract for synthetic Worker maintenance boundary evidence fixture at `rust/apps/worker/tests/maintenance/maintenance_barrier.rs` (companion design only). Exact [master](../../WORKER-DESIGN.md) line 3633, SHA-256 `5fe091c9213070eadec2968738d39f03ecca24fb6969e50a6175a7737feaf60e`; reviewed main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 and previous documentary overlays.



# Does not own

This file does not own setting execution barriers or starting maintenance. It does not change repository source, create active test code, process private records or execute commands. Authoritative data and application behavior remain with their owners.

# Invariants

Proposed fixture record: `BarrierCase{host_ref,maintenance_scope_ref,barrier_report_ref_or_absent,occurrence_refs,owner_result_refs}`. Fixture identity is explicit and immutable within a version. Expected results must be declared independently of observations; missing observations never imply successful behavior. Specific assertion: maintenance claimed while required boundary report absent; expected: expected maintenance evidence unqualified.

# Integration

```text
synthetic fixture catalogue and owner test contract
    ↓
rust/apps/worker/tests/maintenance/maintenance_barrier.rs fixture description
    ↓
independent proposed acceptance case and evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of unrelated fixture identities or declared test cases. Fixtures are isolated per scope and batch limits are resource governance only; incomplete fixture coverage remains explicit.

# Determinism

Using identical synthetic fixture version, inputs and expected observation fields produces a stable expected result: expected maintenance evidence unqualified. A newer source revision requires a separate declared input identity rather than reusing a former result.

# Resource safety

No actual workload, resource barrier or maintenance performed. The design permits only inert fixture metadata in this archive; any future fixture implementation requires independently verified cleanup and resource containment. Unproven cleanup is a separate explicit status.

# Errors

Fixture validation must distinguish missing, stale and contradictory metadata from an observed failed case. In particular, maintenance claimed while required boundary report absent, must not be classified as success or silently repaired.

# Serialization

Use a versioned synthetic test envelope containing `BarrierCase{host_ref,maintenance_scope_ref,barrier_report_ref_or_absent,occurrence_refs,owner_result_refs}`, fixture_revision and expected/observed result roles. Opaque fake identifiers have no operational meaning; retain absence distinct from empty, and record provenance plus explicit NotRun.

# Testing

- `APPEVIDENCE143-RUST-APPS-WORKER-TESTS-MAINTENANCE-MAINTENANCE-BARRIER-RS` — **NotRun (proposed synthetic test)**: maintenance claimed while required boundary report absent; expected: expected maintenance evidence unqualified.
- Proposed fixture envelope round-trip keeps exact scope IDs, original references, cleanup status and the expected versus observed distinction.

No test implementation or execution has occurred. A concrete test target and independently executed acceptance evidence must be qualified before runtime readiness.
