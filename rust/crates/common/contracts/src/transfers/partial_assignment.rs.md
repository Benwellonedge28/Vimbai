## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the partial assignment contract in Common Contracts `transfers`. Planned Rust target: `src/transfers/partial_assignment.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at source line 1093. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Preserve original id and exact eligible residual. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

```text
Qualified contract and recipient authority
   ↓
partial assignment
   ↓
Contract transfer descriptions
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid transfers records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by effective time, recorded edition and stable supersession or dispute ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage scoped dated changes without mutating historical reference or automatically carrying out remedies.

# Errors

Use typed StaleRevision / PrecedenceConflict / Disputed / ScopeMismatch outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `transfer_ref`, `source_ref`, `target_ref`, `units`, `scope`, `receipt`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D145-D](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-d) (NotRun). Reproduce old reports after an approved proposal and preserve unaffected obligations. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/contracts/CONTRACTS-DESIGN.md#L1093) declares this planned module, not an active implementation. Extend [D145-D](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-d) using isolated synthetic fixtures only.

At approved future cut move only listed subset identifiers in the projected contract relationship. Duplicate subset entry fails and the residual retains its original association.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
