# Ownership

This file owns the exact five-child Payables action-family interface: statement, ageing report, supplier invoice observation, confirmed settlement allocation and reconciliation bindings. Exact planned location at the Automation Hands master: rust/crates/application/automation-hands/AUTOMATION-HANDS-DESIGN.md:855, composed preview based on main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87. Logical input/output contract: PayablesActionDescriptorRef, OccurrenceRef, BookScopeRef, ChildContractRef, SuppliedPayablesOwnerOutcomeRef?, Status. The work package is a design-only descriptor or interface boundary, not active source.

Exact owner-local direct child designs (5):

- `rust/crates/application/automation-hands/src/actions/payables/prepare_payable_statement.rs.md`
- `rust/crates/application/automation-hands/src/actions/payables/prepare_ageing_report.rs.md`
- `rust/crates/application/automation-hands/src/actions/payables/process_supplier_invoice.rs.md`
- `rust/crates/application/automation-hands/src/actions/payables/allocate_confirmed_settlement.rs.md`
- `rust/crates/application/automation-hands/src/actions/payables/reconcile_payables.rs.md`

# Does not own

Automation Hands owns the action-binding layer, not Automation scheduling, Runtime resources, the Application/domain business operation, Security decisions, canonical Common arithmetic, nor Ledger Core commitment. No actual financial action, access decision, money movement, posting, private data retrieval or job execution is introduced. The Payables owner, not Receivables, owns supplier-obligation meaning.

# Invariants

Only the five exact direct Payables contracts listed here are exposed. Supplier liability/ageing, invoice observation, allocation and reconciliation are Payables-owner semantics distinct from Receivables. Prepared reporting, confirmed settlement, owner allocation and commitment independently qualified.

Child and owner evidence retains exact identity, scope and version. Missing assessment is not a completed result or a grant of authority.

# Integration

```text
typed Payables action descriptor and occurrence context
    ↓
payables/mod.rs
    ↓
five owner-local Payables binding child contracts
```

The binding consumes caller-supplied declared descriptors and independently supplied owner result references, preserving the authoritative owner’s classification. A descriptor never establishes a separate domain outcome.

# Scalability

No semantic limit is imposed on the number of supported binding requests, report rows or action families. Use configured workloads and incremental coverage, with explicit incomplete status when owner evidence is partial. No fixed record cutoff.

# Determinism

Preserve exact occurrence identity, Book scope, supplied as-of/period and versioned owner result semantics. Use canonical stable identifiers and declared ordering. Do not infer time, amount, authority, scope or success from ambient state or defaults; identical inputs yield identical binding classification.

# Resource safety

Future source uses Safe Rust, bounded metadata parsing and checked resource use. Importing declarations does not start any execution, database access, communications or writes. Respect owner cancellation and resource exhaustion with explicit partial or interrupted results, not fabricated completeness.

# Errors

Distinguish missing mandatory scope or owner result, malformed or unsupported descriptor/version, incompatible currencies or scope where applicable, contradictory evidence, and incomplete/interrupted coverage. Preserve the original occurrence and source status; never manufacture posting or settlement.

# Serialization

Version the logical descriptor fields (PayablesActionDescriptorRef, OccurrenceRef, BookScopeRef, ChildContractRef, SuppliedPayablesOwnerOutcomeRef?, Status), preserving canonical opaque IDs, exact owner reference/version, stated currency/unit/time semantics, coverage and status. Distinguish absent fields, null and explicit zero. No new financial data model, protected content or execution procedure is defined.

# Testing

Proposed synthetic acceptance fixture: Toy supplier payment confirmed, ageing report draft prepared, allocation owner receipt absent: distinct states. Remove one child companion and closure incomplete; no actual payment.

Assert exact identity and qualification across repeat input, missing owner evidence, conflicting context and unsupported version. Any family facade also checks exact child closure (5 direct children) without side effects. Proposed acceptance: NotRun.
