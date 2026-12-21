# Ownership

This file owns the invoice money contract for Invoicing `monetary`. The planned target `src/monetary/invoice_money.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at pinned source line 870.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Pin approved price, discount order, tax policy and rounding basis per edition. Preserve exact arithmetic via owners and explicit residuals. Missing tax or currency evidence blocks qualified issuance rather than falling back to a rate. Carry invoice money with the exact named monetary record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Use exact Common Money and original currency for line and aggregate values; round only under declared owner precision rules.

# Integration

```text
approved price, discount, terms and Taxation evidence
   ↓
invoice money
   ↓
exact invoice pricing and corrections
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible invoice money work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PriceUnavailable`, `TaxBasisUnknown`, `PrecisionUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PriceEdition`, `RuleOrder`, `LineId`, `Unit`, `Currency`, `ExactAmount`, `TaxBasis`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Preserve USD123456789012345678901.550001 in an exact fixture and distinguish EUR same digits from USD. Unknown precision yields unqualified amount, not floating conversion.

Shared acceptance context: Apply [L](../../INVOICING-ACCEPTANCE-159.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
