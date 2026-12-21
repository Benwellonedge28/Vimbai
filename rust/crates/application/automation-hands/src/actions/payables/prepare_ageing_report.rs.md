# Ownership

This file owns the Payables-owned report preparation binding, for a supplier-obligation ageing report request/result supplied by Payables. Exact planned location at the Automation Hands master: rust/crates/application/automation-hands/AUTOMATION-HANDS-DESIGN.md:857, composed preview based on main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87. Logical input/output contract: OccurrenceRef, BookScopeRef, SupplierObligationSnapshotRef, AsOfInstantRef, PayablesAgeingPolicyRef, OwnerReportIntentRef; output PayablesPreparedReportRef? with OwnerReportRevisionRef, CoveredScopeRef, CompletenessStatus, LimitationRefs and supplied canonical totals by currency. The work package is a design-only descriptor or interface boundary, not active source.

# Does not own

Automation Hands owns the action-binding layer, not Automation scheduling, Runtime resources, the Application/domain business operation, Security decisions, canonical Common arithmetic, nor Ledger Core commitment. No actual financial action, access decision, money movement, posting, private data retrieval or job execution is introduced. The Payables owner, not Receivables, owns supplier-obligation meaning.

# Invariants

Ageing is determined by Payables on supplier obligations and owner-defined due/bucket semantics at supplied as-of; Hands does not compute balances, buckets, currency conversion or allocation, and cannot substitute customer-receivable ageing logic. Draft/prepared report not approved report, payment, settlement, liability mutation or posting. Incomplete snapshot or missing due-date evidence remains explicitly incomplete.

Child and owner evidence retains exact identity, scope and version. Missing assessment is not a completed result or a grant of authority.

# Integration

```text
owner-supplied Payables snapshot / as-of / policy / report intent
    ↓
prepare_ageing_report.rs
    ↓
Payables prepared-report reference / qualified outcome to requesting binder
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

Version the logical descriptor fields (OccurrenceRef, BookScopeRef, SupplierObligationSnapshotRef, AsOfInstantRef, PayablesAgeingPolicyRef, OwnerReportIntentRef; output PayablesPreparedReportRef? with OwnerReportRevisionRef, CoveredScopeRef, CompletenessStatus, LimitationRefs and supplied canonical totals by currency), preserving canonical opaque IDs, exact owner reference/version, stated currency/unit/time semantics, coverage and status. Distinguish absent fields, null and explicit zero. No new financial data model, protected content or execution procedure is defined.

# Testing

Proposed synthetic acceptance fixture: Toy Book B1 supplier bill S1 USD10 due Jan10, S2 EUR5 missing due date, as-of Jan20; supplied Payables report classifies S1 in owner-declared overdue bucket and leaves S2 unclassified/incomplete. Binding preserves USD and EUR separate, reports draft with incomplete coverage; no Receivables calculation, aggregate cross-currency amount, payable allocation, payment or posting. A report ref for different Book B2 cannot qualify B1.

Assert exact identity and qualification across repeat input, missing owner evidence, conflicting context and unsupported version. Any family facade also checks exact child closure (0 direct children) without side effects. Proposed acceptance: NotRun.
