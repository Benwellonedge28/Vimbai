## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Checking revisions follow one another.

# Ownership

This file owns the amendments module surface contract in Common Contracts `amendments`. Planned Rust target: `src/amendments/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at source line 1071. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `amendment_precedence`, `amendment_reason`, `amendment_scope`, `amendment_validation`, `clause_amendment`, `consideration_amendment`, `contract_amendment`, `effective_amendment`, `obligation_amendment`, `prospective_amendment`, `retrospective_amendment`, `supplemental_agreement`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

```text
Authorized proposed and effective revisions
   ↓
amendments module surface
   ↓
Clause and contract revision views
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid amendments records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by effective time, recorded edition and stable supersession or dispute ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage scoped dated changes without mutating historical reference or automatically carrying out remedies.

# Errors

Use typed StaleRevision / PrecedenceConflict / Disputed / ScopeMismatch outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `amendment_ref`, `old_rev`, `new_rev`, `scope`, `effective_at`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D145-D](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-d) (NotRun). Reproduce old reports after an approved proposal and preserve unaffected obligations. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/contracts/CONTRACTS-DESIGN.md#L1071) declares this planned path. Nothing here asserts implemented behavior. Extend [D145-D](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-d) using only scoped synthetic fixtures:

An authorized future amendment changes terms only from its approved effective boundary. Reads before it return the original edition; a disputed separate obligation is not silently amended.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
