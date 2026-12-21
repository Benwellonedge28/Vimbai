# Ownership

This file owns the proposed test-only contract for synthetic migration artifact publication scope report case at `rust/apps/store-move/tests/artifacts/protected_publication.rs` (companion design only). Exact [master](../../STORE-MOVE-DESIGN.md) line 3075, SHA-256 `dc4e104a75baee27b2a3e7db4b280379df0270c168b008f1d85b00106cd24cb6`; reviewed main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 and previous documentary overlays.



# Does not own

This file does not own publishing actual migration artifacts or granting permissions. It does not change repository source, create active test code, process private records or execute commands. Authoritative data and application behavior remain with their owners.

# Invariants

Proposed fixture record: `FixturePublication{artifact_ref,scope_ref,owner_decision_ref_or_absent,publication_report_ref_or_absent}`. Fixture identity is explicit and immutable within a version. Expected results must be declared independently of observations; missing observations never imply successful behavior. Specific assertion: fixture artifact reports publication but lacks authoritative owner decision citation; expected: mark published status reported but governance evidence unverified.

# Integration

```text
synthetic fixture catalogue and owner test contract
    ↓
rust/apps/store-move/tests/artifacts/protected_publication.rs fixture description
    ↓
independent proposed acceptance case and evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of unrelated fixture identities or declared test cases. Fixtures are isolated per scope and batch limits are resource governance only; incomplete fixture coverage remains explicit.

# Determinism

Using identical synthetic fixture version, inputs and expected observation fields produces a stable expected result: mark published status reported but governance evidence unverified. A newer source revision requires a separate declared input identity rather than reusing a former result.

# Resource safety

Only fake artifact descriptors, no real contents or publication. Cleanup report must identify same fake artifact. The design permits only inert fixture metadata in this archive; any future fixture implementation requires independently verified cleanup and resource containment. Unproven cleanup is a separate explicit status.

# Errors

Fixture validation must distinguish missing, stale and contradictory metadata from an observed failed case. In particular, fixture artifact reports publication but lacks authoritative owner decision citation, must not be classified as success or silently repaired.

# Serialization

Use a versioned synthetic test envelope containing `FixturePublication{artifact_ref,scope_ref,owner_decision_ref_or_absent,publication_report_ref_or_absent}`, fixture_revision and expected/observed result roles. Opaque fake identifiers have no operational meaning; retain absence distinct from empty, and record provenance plus explicit NotRun.

# Testing

- `APPEVIDENCE143-RUST-APPS-STORE-MOVE-TESTS-ARTIFACTS-PROTECTED-PUBLICATION-RS` — **NotRun (proposed synthetic test)**: fixture artifact reports publication but lacks authoritative owner decision citation; expected: mark published status reported but governance evidence unverified.
- Proposed fixture envelope round-trip keeps exact scope IDs, original references, cleanup status and the expected versus observed distinction.

No test implementation or execution has occurred. A concrete test target and independently executed acceptance evidence must be qualified before runtime readiness.
