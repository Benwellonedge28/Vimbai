# Ownership

This file owns the proposed future `validation.rs` responsibility in the coordinated `catalog` decomposition. Validate complete source snapshot and generated row references before projection; preserve caller-visible diagnostic behavior until compatibility qualified. The exact planned file appears in the [master design](../../../../catalog/CATALOG-DESIGN.md#L2422) at line 2422. The current active flat source remains [`rust/xtask/src/catalog.rs`](../catalog.rs), SHA-256 `efb774386fb615f46a3ece6017e328741ddbffb48f5d68da17c46003fdaccf55`; current observable source anchors: L120: pub fn rows(root: &Path) -> Vec<Row> {; L133: pub fn rows_without_endpoints(root: &Path) -> Vec<Row> {; L375: pub fn write(root: &Path, check: bool) -> Result<(), String> {. This companion is design-only; there is no sibling Rust source or active module declaration in this package.

# Does not own

This file does not own the publicly exposed compatibility interface of the existing module, actual filesystem publication, actual migration execution or activation, deployment or owner authorization. Existing callers and source tests remain authoritative until coordinated implementation and compatibility testing pass. Do not introduce parallel implementations of discovery, ownership, route analysis or storage authority.

# Invariants

Preserve original public behavior and exact input/evidence identities until migration acceptance. Fixture rows A/B share route reference but conflict in recorded owner. Report precise conflict rather than silently choosing a valid-looking output. The proposed target interface is not yet implemented; existing flat root stays active and the modularisation requires coordinated future change, never simultaneous duplicate module roots.

# Integration

```text
pinned current catalog flat source and isolated synthetic fixture
    ↓
proposed validation leaf contract
    ↓
existing catalog interface / future coordinated module or test harness
```

Preserve source revision and caller-owned fixture identity; produce proposed comparison/diagnostic evidence, not actual writes or activation.

# Scalability

No semantic limit is imposed on eligible validation fixture or observation records. Use explicit resource budgets, stable continuation or incomplete status. Never drop records silently to claim complete generation, comparison or migration.

# Determinism

Pin exact source, fixture and expected output references and interpretation edition. Equivalent complete input yields equivalent proposed results; stable ordering preserves the underlying semantic ordering. A different source revision requires requalification, not reuse of prior outcomes.

# Resource safety

Future Safe Rust and isolated synthetic fixtures only; no actual repository publication, provider contact, destination store change, or permission effect. Use bounded work, cancellation and cleanup; previous complete state remains separately recorded if the observation is interrupted.

# Errors

Distinguish incompatible source revision, malformed fixture, absent required evidence, conflicting observations, incomplete work and failed comparison. Return affected scoped identifiers; do not treat an unknown outcome as success or enable an alternative action.

# Serialization

Persist only versioned input/reference identities, source digest, capability/fixture edition, typed observed and expected facts, completeness and proposed test outcome. Exact bytes, original references and absence semantics remain distinguishable; no credentials, live state or unknown owner outcomes are synthesized.

# Testing

**Proposed; NotRun.** MIG145-catalog-validation: Fixture rows A/B share route reference but conflict in recorded owner. Report precise conflict rather than silently choosing a valid-looking output. In a future isolated compatibility run, compare the original flat module interface and candidate leaf evidence from identical fixture inputs, including interrupted observation and repeat. The source and all its current consumers remain unchanged in this documentary ZIP. No runtime qualification or operational authorization is claimed.
