## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: no published scheme is bundled, so nothing is signed or checked against a digest.

# Ownership

This file owns the verifier contract for Classification `integrity`. The planned target `src/integrity/verifier.rs` appears in the [pinned master](../../CLASSIFICATION-DESIGN.md) at source line 830.

Exact planned placement: [pinned master](../../CLASSIFICATION-DESIGN.md) at source line 830; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication.

# Invariants

Schema validity and genuine owner evidence are distinct; retain unresolved inputs and refuse false zero or pass. For verifier, bound the integrity record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

Reconciliation rule: Imported verifier-result descriptor records external owner reference and observed grade without performing verification or assigning authority.

# Integration

```text
reviewed code source evidence and isolated fixtures
   ↓
verifier
   ↓
verification and authorized diagnostics
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible verifier work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnverified`, `NotRun`, `InputMalformed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_ref`, `scope_ref`, `input_revision`, `verification_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy catalogue record has externally provided result ID R, grade unknown and edition E; return R,E,unknown without asserting pass.

Apply [L04](../../CLASSIFICATION-ACCEPTANCE-172.md#l04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
