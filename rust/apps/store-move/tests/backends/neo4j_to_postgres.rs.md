# Ownership

This file owns the proposed test-only contract for synthetic legacy graph-to-PostgreSQL identity and relationship mapping fixture at `rust/apps/store-move/tests/backends/neo4j_to_postgres.rs` (companion design only). Exact [master](../../STORE-MOVE-DESIGN.md) line 3006, SHA-256 `4201802cb1ccda8718bef866f898b71d12aad6ae4af51579b2923fe7753587ef`; reviewed main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 and previous documentary overlays.



# Does not own

This file does not own extracting live graph data or connecting database. It does not change repository source, create active test code, process private records or execute commands. Authoritative data and application behavior remain with their owners.

# Invariants

Proposed fixture record: `GraphRelFixture{legacy_node_refs,legacy_relationship_refs,target_record_refs,target_relation_refs,expected_mapping_refs}`. Fixture identity is explicit and immutable within a version. Expected results must be declared independently of observations; missing observations never imply successful behavior. Specific assertion: fixture two legacy nodes share display label but map to same target identity contrary to fixture distinct IDs; expected: expected identity-collision finding.

# Integration

```text
synthetic fixture catalogue and owner test contract
    ↓
rust/apps/store-move/tests/backends/neo4j_to_postgres.rs fixture description
    ↓
independent proposed acceptance case and evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of unrelated fixture identities or declared test cases. Fixtures are isolated per scope and batch limits are resource governance only; incomplete fixture coverage remains explicit.

# Determinism

Using identical synthetic fixture version, inputs and expected observation fields produces a stable expected result: expected identity-collision finding. A newer source revision requires a separate declared input identity rather than reusing a former result.

# Resource safety

Fake graph IDs and target references only; no live databases nor driver use. The design permits only inert fixture metadata in this archive; any future fixture implementation requires independently verified cleanup and resource containment. Unproven cleanup is a separate explicit status.

# Errors

Fixture validation must distinguish missing, stale and contradictory metadata from an observed failed case. In particular, fixture two legacy nodes share display label but map to same target identity contrary to fixture distinct IDs, must not be classified as success or silently repaired.

# Serialization

Use a versioned synthetic test envelope containing `GraphRelFixture{legacy_node_refs,legacy_relationship_refs,target_record_refs,target_relation_refs,expected_mapping_refs}`, fixture_revision and expected/observed result roles. Opaque fake identifiers have no operational meaning; retain absence distinct from empty, and record provenance plus explicit NotRun.

# Testing

- `APPEVIDENCE143-RUST-APPS-STORE-MOVE-TESTS-BACKENDS-NEO4J-TO-POSTGRES-RS` — **NotRun (proposed synthetic test)**: fixture two legacy nodes share display label but map to same target identity contrary to fixture distinct IDs; expected: expected identity-collision finding.
- Proposed fixture envelope round-trip keeps exact scope IDs, original references, cleanup status and the expected versus observed distinction.

No test implementation or execution has occurred. A concrete test target and independently executed acceptance evidence must be qualified before runtime readiness.
