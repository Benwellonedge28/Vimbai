# Ownership

This file owns the proposed test-only contract for synthetic sync transfer and owner-outcome fault fixture at `rust/apps/sync-server/tests/support/failure_injection.rs` (companion design only). Exact [master](../../SYNC-SERVER-DESIGN.md) line 3316, SHA-256 `a0be27eba5e98fe3b6de1d64d289cdbf4a1f0999ecb3e1c344f79d9e08027156`; reviewed main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 and previous documentary overlays.



# Does not own

This file does not own interrupting actual network or retrying real sync. It does not change repository source, create active test code, process private records or execute commands. Authoritative data and application behavior remain with their owners.

# Invariants

Proposed fixture record: `SyncFaultCase{fixture_id,sync_operation_ref,transport_stage_tag,reported_transport_state,authoritative_owner_result_ref_or_absent}`. Fixture identity is explicit and immutable within a version. Expected results must be declared independently of observations; missing observations never imply successful behavior. Specific assertion: fixture transport lost after owner result absent; expected: expected owner result unknown regardless transport failure.

# Integration

```text
synthetic fixture catalogue and owner test contract
    ↓
rust/apps/sync-server/tests/support/failure_injection.rs fixture description
    ↓
independent proposed acceptance case and evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of unrelated fixture identities or declared test cases. Fixtures are isolated per scope and batch limits are resource governance only; incomplete fixture coverage remains explicit.

# Determinism

Using identical synthetic fixture version, inputs and expected observation fields produces a stable expected result: expected owner result unknown regardless transport failure. A newer source revision requires a separate declared input identity rather than reusing a former result.

# Resource safety

Fault marker is inert; no network, processes, or real user records accessed. The design permits only inert fixture metadata in this archive; any future fixture implementation requires independently verified cleanup and resource containment. Unproven cleanup is a separate explicit status.

# Errors

Fixture validation must distinguish missing, stale and contradictory metadata from an observed failed case. In particular, fixture transport lost after owner result absent, must not be classified as success or silently repaired.

# Serialization

Use a versioned synthetic test envelope containing `SyncFaultCase{fixture_id,sync_operation_ref,transport_stage_tag,reported_transport_state,authoritative_owner_result_ref_or_absent}`, fixture_revision and expected/observed result roles. Opaque fake identifiers have no operational meaning; retain absence distinct from empty, and record provenance plus explicit NotRun.

# Testing

- `APPSUPPORT143-RUST-APPS-SYNC-SERVER-TESTS-SUPPORT-FAILURE-INJECTION-RS` — **NotRun (proposed synthetic test)**: fixture transport lost after owner result absent; expected: expected owner result unknown regardless transport failure.
- Proposed fixture envelope round-trip keeps exact scope IDs, original references, cleanup status and the expected versus observed distinction.

No test implementation or execution has occurred. A concrete test target and independently executed acceptance evidence must be qualified before runtime readiness.
