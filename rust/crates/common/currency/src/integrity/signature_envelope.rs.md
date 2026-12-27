# integrity/signature_envelope.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. A file is trusted because whoever runs the engine put it there. It is not signed. Who would sign lists of currencies for everybody is an open question for the owner.

# Ownership

This file owns the signature envelope contract for Currency `integrity`. The planned target `src/integrity/signature_envelope.rs` appears in the [pinned master](../../CURRENCY-DESIGN.md) at source line 544.

Exact planned placement: [pinned master](../../CURRENCY-DESIGN.md) at source line 544; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions.

# Invariants

Verify semantic identity and numeric kind as well as syntax. Treat missing quote, explicitly zero input and unsupported code separately without claiming a new result. For signature envelope, bound the integrity record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

Reconciliation rule: Currency reference-envelope metadata retains source-issued opaque evidence ID and catalogue edition independently of observed verification grade.

# Integration

```text
direct source observations and isolated fixtures
   ↓
signature envelope
   ↓
scoped verification and reconciliation
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible signature envelope work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownCurrency`, `EvidenceIncomplete`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_code`, `canonical_id`, `evidence_ref`, `verification_kind`, `source_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic currency records display same symbol but different editions and evidence refs; view preserves both, including missing observed grade.

Apply [C04](../../CURRENCY-ACCEPTANCE-172.md#c04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
