# Ownership

This file owns the proposed test-only contract for isolated synthetic store fixture descriptor and cleanup ownership at `rust/apps/store-move/tests/support/temporary_store.rs` (companion design only). Exact [master](../../STORE-MOVE-DESIGN.md) line 2964, SHA-256 `4201802cb1ccda8718bef866f898b71d12aad6ae4af51579b2923fe7753587ef`; reviewed main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 and previous documentary overlays.



# Does not own

This file does not own opening actual stores or migrating real records. It does not change repository source, create active test code, process private records or execute commands. Authoritative data and application behavior remain with their owners.

# Invariants

Proposed fixture record: `TemporaryStoreSpec{fixture_id,backend_profile_ref,fake_root_ref,scope_ref,cleanup_report_ref_or_absent}`. Fixture identity is explicit and immutable within a version. Expected results must be declared independently of observations; missing observations never imply successful behavior. Specific assertion: fixture cleanup report cites another fake root; expected: reject cleanup attribution; leave prior fixture state unresolved.

# Integration

```text
synthetic fixture catalogue and owner test contract
    ↓
rust/apps/store-move/tests/support/temporary_store.rs fixture description
    ↓
independent proposed acceptance case and evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of unrelated fixture identities or declared test cases. Fixtures are isolated per scope and batch limits are resource governance only; incomplete fixture coverage remains explicit.

# Determinism

Using identical synthetic fixture version, inputs and expected observation fields produces a stable expected result: reject cleanup attribution; leave prior fixture state unresolved. A newer source revision requires a separate declared input identity rather than reusing a former result.

# Resource safety

Synthetic migration file fixtures only; fake root is uniquely owned by fixture and may never refer to production path. Proposed cleanup report explicitly records leftover synthetic artifacts. The design permits only inert fixture metadata in this archive; any future fixture implementation requires independently verified cleanup and resource containment. Unproven cleanup is a separate explicit status.

# Errors

Fixture validation must distinguish missing, stale and contradictory metadata from an observed failed case. In particular, fixture cleanup report cites another fake root, must not be classified as success or silently repaired.

# Serialization

Use a versioned synthetic test envelope containing `TemporaryStoreSpec{fixture_id,backend_profile_ref,fake_root_ref,scope_ref,cleanup_report_ref_or_absent}`, fixture_revision and expected/observed result roles. Opaque fake identifiers have no operational meaning; retain absence distinct from empty, and record provenance plus explicit NotRun.

# Testing

- `APPSUPPORT143-RUST-APPS-STORE-MOVE-TESTS-SUPPORT-TEMPORARY-STORE-RS` — **NotRun (proposed synthetic test)**: fixture cleanup report cites another fake root; expected: reject cleanup attribution; leave prior fixture state unresolved.
- Proposed fixture envelope round-trip keeps exact scope IDs, original references, cleanup status and the expected versus observed distinction.

No test implementation or execution has occurred. A concrete test target and independently executed acceptance evidence must be qualified before runtime readiness.
