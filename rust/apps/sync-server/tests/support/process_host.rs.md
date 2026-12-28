# Ownership

This file owns the proposed test-only contract for synthetic Sync Server host descriptor and lifecycle observation fixture at `rust/apps/sync-server/tests/support/process_host.rs` (companion design only). Exact [master](../../SYNC-SERVER-DESIGN.md) line 3310, SHA-256 `0d2a4250fbf62b83d992094edfe148887c6567a091652facdd700a7b94d87014`; reviewed main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 and previous documentary overlays.



# Does not own

This file does not own starting/stopping live server or opening connections. It does not change repository source, create active test code, process private records or execute commands. Authoritative data and application behavior remain with their owners.

# Invariants

Proposed fixture record: `SyncHostFixture{fixture_id,host_instance_ref,listener_profile_ref,start_report_ref_or_absent,stop_report_ref_or_absent}`. Fixture identity is explicit and immutable within a version. Expected results must be declared independently of observations; missing observations never imply successful behavior. Specific assertion: startup report exists but final shutdown report absent; expected: preserve startup and unknown shutdown states separately.

# Integration

```text
synthetic fixture catalogue and owner test contract
    ↓
rust/apps/sync-server/tests/support/process_host.rs fixture description
    ↓
independent proposed acceptance case and evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of unrelated fixture identities or declared test cases. Fixtures are isolated per scope and batch limits are resource governance only; incomplete fixture coverage remains explicit.

# Determinism

Using identical synthetic fixture version, inputs and expected observation fields produces a stable expected result: preserve startup and unknown shutdown states separately. A newer source revision requires a separate declared input identity rather than reusing a former result.

# Resource safety

Host IDs are fake; no subprocess or listener is created; cleanup evidence is a synthetic fixture report. The design permits only inert fixture metadata in this archive; any future fixture implementation requires independently verified cleanup and resource containment. Unproven cleanup is a separate explicit status.

# Errors

Fixture validation must distinguish missing, stale and contradictory metadata from an observed failed case. In particular, startup report exists but final shutdown report absent, must not be classified as success or silently repaired.

# Serialization

Use a versioned synthetic test envelope containing `SyncHostFixture{fixture_id,host_instance_ref,listener_profile_ref,start_report_ref_or_absent,stop_report_ref_or_absent}`, fixture_revision and expected/observed result roles. Opaque fake identifiers have no operational meaning; retain absence distinct from empty, and record provenance plus explicit NotRun.

# Testing

- `APPSUPPORT143-RUST-APPS-SYNC-SERVER-TESTS-SUPPORT-PROCESS-HOST-RS` — **NotRun (proposed synthetic test)**: startup report exists but final shutdown report absent; expected: preserve startup and unknown shutdown states separately.
- Proposed fixture envelope round-trip keeps exact scope IDs, original references, cleanup status and the expected versus observed distinction.

No test implementation or execution has occurred. A concrete test target and independently executed acceptance evidence must be qualified before runtime readiness.
