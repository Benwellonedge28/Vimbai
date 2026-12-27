# issuing_authorities/central_bank.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Vimbai's own table of issuers. It covers 46 of them so far, public and private. The issuers of the other currencies are not recorded.

| Rule | Where it is tested |
| --- | --- |
| Every row names a currency the register has | The register does not start otherwise; `bundled()` in `registry/registry.rs` |

# Ownership

This file owns the central bank contract for Currency `issuing_authorities`. The planned target `src/issuing_authorities/central_bank.rs` appears in the [pinned master](../../CURRENCY-DESIGN.md) at pinned source line 447.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For central bank, bound the issuing authorities record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

A central-bank identity attaches to the governing definition as authority evidence, not display text.

# Integration

```text
reviewed monetary identity and source edition
   ↓
central bank
   ↓
Common currency qualification and reference lookup
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible central bank work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Supply two synthetic Bank labels with distinct jurisdiction IDs and one issue reference. Only exact bank ID matches; display text cannot assign issuer or confer legal tender.

Shared acceptance context: Apply [C01](../../CURRENCY-ACCEPTANCE-172.md#c01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
