## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `obligations/contractual_obligation.rs`; the rest waits for a user that needs it.

# Ownership

This file owns the obligation dependency contract in Common Contracts `obligations`. Planned Rust target: `src/obligations/obligation_dependency.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at source line 629. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Specify ordered prerequisite edges; no guessed causal relation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

```text
Qualified contract clauses and owner statements
   ↓
obligation dependency
   ↓
Contract obligation semantics
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid obligations records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified edition, effect date and scoped participant or obligation ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use declared admissible guards and atomically qualified evidence references. No signing, dispatch or financial action.

# Errors

Use typed CapacityMissing / StaleTerms / PrerequisiteUnknown / QualificationDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `obligation_ref`, `term_rev`, `obligor_ref`, `obligee_ref`, `measure`, `scope`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

Retain [D145-B](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-b) for related regression evidence. The primary module fixture is [D145-F](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-f) (NotRun). Separate signing, eligible condition and approved effective state, including mismatched offer edition. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/contracts/CONTRACTS-DESIGN.md#L629) declares this planned path. Nothing here asserts implemented behavior. Extend [D145-F](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-f) using only scoped synthetic fixtures:

An effective dependent duty requires the exact upstream evidence revision. The same fact label in another Book does not satisfy the relationship or change the prior status.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
