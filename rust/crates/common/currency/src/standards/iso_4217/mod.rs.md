# standards/iso_4217/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Brings together the currencies in use, the ones that ended and the codes set aside. **It is not a copy of the official lists.** Their terms of use are not clear, so they were not copied.

# Ownership

This file owns the standards / iso 4217 module surface contract for Currency `standards/iso_4217`. The planned target `src/standards/iso_4217/mod.rs` appears in the [pinned master](../../../CURRENCY-DESIGN.md) at pinned source line 273.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. Expose only the applicable mapped interfaces: `active.rs`, `alphabetic.rs`, `amendment.rs`, `conformance.rs`, `minor_units.rs`, `numeric.rs`, `parser.rs`, `source.rs`, `special_codes.rs`, `withdrawn.rs`. Importing a module does not adopt a rule or change canonical records.

Recorded ISO issue/version metadata governs interpretation; ISO-like lettering does not certify actual catalogue entry.

# Integration

```text
reviewed monetary identity and source edition
   ↓
standards / iso 4217 module surface
   ↓
Common currency qualification and reference lookup
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible standards / iso 4217 module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Provide one versioned code and identically displayed non-ISO unit. Exact registered ISO ID resolves the first without treating the other as fiat or issuing a conversion.

Shared acceptance context: Apply [C01](../../../CURRENCY-ACCEPTANCE-172.md#c01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
