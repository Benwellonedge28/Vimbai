## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`Obligation` and `owed`: owed, not yet due, waiting on conditions, released by a condition shown not met, or disputed. A dispute holds back its own obligation and no other.

| Rule | Where it is tested |
| --- | --- |
| A disputed obligation holds back only itself | `a_disputed_obligation_holds_back_only_itself` in `obligations/contractual_obligation.rs` |

# Ownership

This file owns the contractual obligation contract in Common Contracts `obligations`. Planned Rust target: `src/obligations/contractual_obligation.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at pinned source line 622. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Represent approved term and distinct fulfilment reference. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Bind the declared obligation and each independent acceptance reference to the exact agreement revision and subject ID. No financial effect is inferred.

# Integration

```text
Qualified contract clauses and owner statements
   ↓
contractual obligation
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

File-specific proposed acceptance (NotRun): Term r3 requires ten accepted units; evidence for r3 accepts six and leaves four outstanding. Substitute evidence for r2 with the same quantity; r3 remains unfulfilled and the mismatched reference is identified.

Shared acceptance context: See [D145-B](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-b) (NotRun). Separate signing, eligible condition and approved effective state, including mismatched offer edition. Include one explicit violation of the file-level invariant and compare scoped outcomes.
