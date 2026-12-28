# Ownership

This file owns the proposed test-only contract for synthetic stale Worker owner epoch observation fixture at `rust/apps/worker/tests/distributed/stale_worker.rs` (companion design only). Exact [master](../../WORKER-DESIGN.md) line 3620, SHA-256 `07ba95d2a2b7d5d2a31626f14c08742d30716dfdede727d7539684d8c514042c`; reviewed main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 and previous documentary overlays.



# Does not own

This file does not own claiming work or overwriting execution state. It does not change repository source, create active test code, process private records or execute commands. Authoritative data and application behavior remain with their owners.

# Invariants

Proposed fixture record: `StaleCase{occurrence_ref,prior_claim_ref,reported_claim_epoch,current_owner_epoch_ref,owner_result_ref_or_absent}`. Fixture identity is explicit and immutable within a version. Expected results must be declared independently of observations; missing observations never imply successful behavior. Specific assertion: fixture claim cites older epoch than current owner report; expected: expected stale attribution finding independent of actual permissions.

# Integration

```text
synthetic fixture catalogue and owner test contract
    ↓
rust/apps/worker/tests/distributed/stale_worker.rs fixture description
    ↓
independent proposed acceptance case and evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of unrelated fixture identities or declared test cases. Fixtures are isolated per scope and batch limits are resource governance only; incomplete fixture coverage remains explicit.

# Determinism

Using identical synthetic fixture version, inputs and expected observation fields produces a stable expected result: expected stale attribution finding independent of actual permissions. A newer source revision requires a separate declared input identity rather than reusing a former result.

# Resource safety

No real work claim, only fake epoch report references. The design permits only inert fixture metadata in this archive; any future fixture implementation requires independently verified cleanup and resource containment. Unproven cleanup is a separate explicit status.

# Errors

Fixture validation must distinguish missing, stale and contradictory metadata from an observed failed case. In particular, fixture claim cites older epoch than current owner report, must not be classified as success or silently repaired.

# Serialization

Use a versioned synthetic test envelope containing `StaleCase{occurrence_ref,prior_claim_ref,reported_claim_epoch,current_owner_epoch_ref,owner_result_ref_or_absent}`, fixture_revision and expected/observed result roles. Opaque fake identifiers have no operational meaning; retain absence distinct from empty, and record provenance plus explicit NotRun.

# Testing

- `APPEVIDENCE143-RUST-APPS-WORKER-TESTS-DISTRIBUTED-STALE-WORKER-RS` — **NotRun (proposed synthetic test)**: fixture claim cites older epoch than current owner report; expected: expected stale attribution finding independent of actual permissions.
- Proposed fixture envelope round-trip keeps exact scope IDs, original references, cleanup status and the expected versus observed distinction.

No test implementation or execution has occurred. A concrete test target and independently executed acceptance evidence must be qualified before runtime readiness.
