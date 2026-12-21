# Ownership

This file owns the proposed test-only contract for synthetic tree and test case descriptor revision assembly contract at `rust/xtask/tests/support/fixture_builder.rs` (companion design only). Exact [master](../../XTASK-DESIGN.md) line 3346, SHA-256 `7a2870f3b2e23f48c62a4a9b7b19aa5e76964db722a7abc84d8d3a853e428bea`; reviewed main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 and previous documentary overlays.



# Does not own

This file does not own generating executable code or writing repos. It does not change repository source, create active test code, process private records or execute commands. Authoritative data and application behavior remain with their owners.

# Invariants

Proposed fixture record: `FixtureBuilderSpec{fixture_id,revision,component_refs,expected_case_refs,expected_digest_ref_or_absent}`. Fixture identity is explicit and immutable within a version. Expected results must be declared independently of observations; missing observations never imply successful behavior. Specific assertion: same fixture revision claims incompatible component sets; expected: expected fixture identity conflict.

# Integration

```text
synthetic fixture catalogue and owner test contract
    ↓
rust/xtask/tests/support/fixture_builder.rs fixture description
    ↓
independent proposed acceptance case and evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of unrelated fixture identities or declared test cases. Fixtures are isolated per scope and batch limits are resource governance only; incomplete fixture coverage remains explicit.

# Determinism

Using identical synthetic fixture version, inputs and expected observation fields produces a stable expected result: expected fixture identity conflict. A newer source revision requires a separate declared input identity rather than reusing a former result.

# Resource safety

Declared metadata only; consumers cannot access external files or paths. The design permits only inert fixture metadata in this archive; any future fixture implementation requires independently verified cleanup and resource containment. Unproven cleanup is a separate explicit status.

# Errors

Fixture validation must distinguish missing, stale and contradictory metadata from an observed failed case. In particular, same fixture revision claims incompatible component sets, must not be classified as success or silently repaired.

# Serialization

Use a versioned synthetic test envelope containing `FixtureBuilderSpec{fixture_id,revision,component_refs,expected_case_refs,expected_digest_ref_or_absent}`, fixture_revision and expected/observed result roles. Opaque fake identifiers have no operational meaning; retain absence distinct from empty, and record provenance plus explicit NotRun.

# Testing

- `APPSUPPORT143-RUST-XTASK-TESTS-SUPPORT-FIXTURE-BUILDER-RS` — **NotRun (proposed synthetic test)**: same fixture revision claims incompatible component sets; expected: expected fixture identity conflict.
- Proposed fixture envelope round-trip keeps exact scope IDs, original references, cleanup status and the expected versus observed distinction.

No test implementation or execution has occurred. A concrete test target and independently executed acceptance evidence must be qualified before runtime readiness.
