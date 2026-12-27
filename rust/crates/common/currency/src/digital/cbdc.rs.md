# digital/cbdc.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Digital money of a central bank, such as the eNaira. It is the naira in another form, so it has no code, places or rate of its own.

| Rule | Where it is tested |
| --- | --- |
| Whoever looks for the eNaira finds the naira | `the_digital_form_of_the_naira_is_the_naira` |

It holds the Sand Dollar, JAM-DEX and the eNaira. Trials are left out. The days were not checked against a source.

# Ownership

This file owns the cbdc contract for Currency `digital`. The planned target `src/digital/cbdc.rs` appears in the [pinned master](../../CURRENCY-DESIGN.md) at source line 460.

Exact planned placement: [pinned master](../../CURRENCY-DESIGN.md) at source line 460; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For cbdc, bound the digital record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

Reconciliation rule: Central-bank digital currency descriptor remains a reference record independent of ownership, wallet or settlement evidence.

# Integration

```text
reviewed monetary identity and source edition
   ↓
cbdc
   ↓
Common currency qualification and reference lookup
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible cbdc work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic CBDC reference names issuer I and edition E but no position or receipt; return descriptor without inferred holding.

Apply [C01](../../CURRENCY-ACCEPTANCE-172.md#c01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
