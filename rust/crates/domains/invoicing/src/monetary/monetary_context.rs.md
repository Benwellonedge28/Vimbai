# Ownership

This file owns the monetary context contract for Invoicing `monetary`. The planned target `src/monetary/monetary_context.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at pinned source line 871.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Pin approved price, discount order, tax policy and rounding basis per edition. Preserve exact arithmetic via owners and explicit residuals. Missing tax or currency evidence blocks qualified issuance rather than falling back to a rate. Carry monetary context with the exact named monetary record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Pin declared currency, units and rounding stage to edition and preserve original values across contexts.

# Integration

```text
approved price, discount, terms and Taxation evidence
   ↓
monetary context
   ↓
exact invoice pricing and corrections
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible monetary context work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PriceUnavailable`, `TaxBasisUnknown`, `PrecisionUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PriceEdition`, `RuleOrder`, `LineId`, `Unit`, `Currency`, `ExactAmount`, `TaxBasis`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Given USD and authorized final-sum rounding, preserve original line precision before summing. Set mixed FX without supplied basis and reject rather than changing the display total.

Shared acceptance context: Apply [L](../../INVOICING-ACCEPTANCE-159.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
