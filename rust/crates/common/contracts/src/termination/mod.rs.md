## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the termination module surface contract in Common Contracts `termination`. Planned Rust target: `src/termination/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at source line 1113. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `discharge_reference`, `mutual_termination`, `partial_termination`, `rescission_reference`, `surviving_obligation`, `termination_effects`, `termination_for_cause`, `termination_for_convenience`, `termination_notice`, `termination_terms`, `termination_validation`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

```text
Qualified notices and resolution records
   ↓
termination module surface
   ↓
Contract termination roles
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid termination records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by effective time, recorded edition and stable supersession or dispute ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage scoped dated changes without mutating historical reference or automatically carrying out remedies.

# Errors

Use typed StaleRevision / PrecedenceConflict / Disputed / ScopeMismatch outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `termination_ref`, `scope`, `effective_at`, `surviving`, `decision`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D145-D](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-d) (NotRun). Reproduce old reports after an approved proposal and preserve unaffected obligations. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/contracts/CONTRACTS-DESIGN.md#L1113) declares this planned path. Nothing here asserts implemented behavior. Extend [D145-D](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-d) using only scoped synthetic fixtures:

An independently evidenced limited termination names one obligation. Its update leaves surviving obligations and their history unchanged; full termination and automatic refund are not inferred.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
