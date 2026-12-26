# Ownership

This file owns the proposed test-only contract for synthetic stale ownership evidence attribution fixture at `rust/apps/worker/tests/ownership/fencing.rs` (companion design only). Exact [master](../../WORKER-DESIGN.md) line 3568, SHA-256 `07ba95d2a2b7d5d2a31626f14c08742d30716dfdede727d7539684d8c514042c`; reviewed main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 and previous documentary overlays.



# Does not own

This file does not own enforcing fences or executing live operations. It does not change repository source, create active test code, process private records or execute commands. Authoritative data and application behavior remain with their owners.

# Invariants

Proposed fixture record: `FenceEvidenceCase{occurrence_ref,prior_owner_epoch_ref,current_owner_epoch_ref,reported_effect_ref}`. Fixture identity is explicit and immutable within a version. Expected results must be declared independently of observations; missing observations never imply successful behavior. Specific assertion: effect report cites older epoch than current owner observation; expected: expected stale evidence flag, not effect decision.

# Integration

```text
synthetic fixture catalogue and owner test contract
    ↓
rust/apps/worker/tests/ownership/fencing.rs fixture description
    ↓
independent proposed acceptance case and evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of unrelated fixture identities or declared test cases. Fixtures are isolated per scope and batch limits are resource governance only; incomplete fixture coverage remains explicit.

# Determinism

Using identical synthetic fixture version, inputs and expected observation fields produces a stable expected result: expected stale evidence flag, not effect decision. A newer source revision requires a separate declared input identity rather than reusing a former result.

# Resource safety

All epoch and effect refs fake; no authority changes. The design permits only inert fixture metadata in this archive; any future fixture implementation requires independently verified cleanup and resource containment. Unproven cleanup is a separate explicit status.

# Errors

Fixture validation must distinguish missing, stale and contradictory metadata from an observed failed case. In particular, effect report cites older epoch than current owner observation, must not be classified as success or silently repaired.

# Serialization

Use a versioned synthetic test envelope containing `FenceEvidenceCase{occurrence_ref,prior_owner_epoch_ref,current_owner_epoch_ref,reported_effect_ref}`, fixture_revision and expected/observed result roles. Opaque fake identifiers have no operational meaning; retain absence distinct from empty, and record provenance plus explicit NotRun.

# Testing

- `APPEVIDENCE143-RUST-APPS-WORKER-TESTS-OWNERSHIP-FENCING-RS` — **NotRun (proposed synthetic test)**: effect report cites older epoch than current owner observation; expected: expected stale evidence flag, not effect decision.
- Proposed fixture envelope round-trip keeps exact scope IDs, original references, cleanup status and the expected versus observed distinction.

No test implementation or execution has occurred. A concrete test target and independently executed acceptance evidence must be qualified before runtime readiness.
