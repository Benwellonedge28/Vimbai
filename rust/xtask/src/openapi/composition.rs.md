# Ownership

This file owns the proposed future `composition.rs` responsibility in the coordinated `openapi` decomposition. Compose handwritten service and generated domain route coverage without duplicate claim or invented schema semantics. The exact planned file appears in the [master design](../../../../contracts/CONTRACTS-DESIGN.md#L2166) at line 2166. The current active flat source remains [`rust/xtask/src/openapi.rs`](../openapi.rs), SHA-256 `a0479a66077bd9cddf6ba166a9b40da32b48adaea8692d27cf29fa11172323c4`; current observable source anchors: L143: fn service_paths(root: &Path) -> BTreeSet<String> {; L168: fn specification(domain: &str, routes: &BTreeSet<Route>) -> String {; L317: pub fn expected(root: &Path) -> BTreeMap<String, String> {; L382: pub fn problems(root: &Path) -> Vec<String> {. This companion is design-only; there is no sibling Rust source or active module declaration in this package.

# Does not own

This file does not own the publicly exposed compatibility interface of the existing module, actual filesystem publication, actual migration execution or activation, deployment or owner authorization. Existing callers and source tests remain authoritative until coordinated implementation and compatibility testing pass. Do not introduce parallel implementations of discovery, ownership, route analysis or storage authority.

# Invariants

Preserve original public behavior and exact input/evidence identities until migration acceptance. Fixture /a documented by service and domain: report overlap, do not overwrite handwritten source; /b absent stays uncovered. The proposed target interface is not yet implemented; existing flat root stays active and the modularisation requires coordinated future change, never simultaneous duplicate module roots.

# Integration

```text
pinned current openapi flat source and isolated synthetic fixture
    ↓
proposed composition leaf contract
    ↓
existing openapi interface / future coordinated module or test harness
```

Preserve source revision and caller-owned fixture identity; produce proposed comparison/diagnostic evidence, not actual writes or activation.

# Scalability

No semantic limit is imposed on eligible composition fixture or observation records. Use explicit resource budgets, stable continuation or incomplete status. Never drop records silently to claim complete generation, comparison or migration.

# Determinism

Pin exact source, fixture and expected output references and interpretation edition. Equivalent complete input yields equivalent proposed results; stable ordering preserves the underlying semantic ordering. A different source revision requires requalification, not reuse of prior outcomes.

# Resource safety

Future Safe Rust and isolated synthetic fixtures only; no actual repository publication, provider contact, destination store change, or permission effect. Use bounded work, cancellation and cleanup; previous complete state remains separately recorded if the observation is interrupted.

# Errors

Distinguish incompatible source revision, malformed fixture, absent required evidence, conflicting observations, incomplete work and failed comparison. Return affected scoped identifiers; do not treat an unknown outcome as success or enable an alternative action.

# Serialization

Persist only versioned input/reference identities, source digest, capability/fixture edition, typed observed and expected facts, completeness and proposed test outcome. Exact bytes, original references and absence semantics remain distinguishable; no credentials, live state or unknown owner outcomes are synthesized.

# Testing

**Proposed; NotRun.** MIG145-openapi-composition: Fixture /a documented by service and domain: report overlap, do not overwrite handwritten source; /b absent stays uncovered. In a future isolated compatibility run, compare the original flat module interface and candidate leaf evidence from identical fixture inputs, including interrupted observation and repeat. The source and all its current consumers remain unchanged in this documentary ZIP. No runtime qualification or operational authorization is claimed.
