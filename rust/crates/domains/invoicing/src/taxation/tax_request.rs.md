# Ownership

This file owns the tax request contract for Invoicing `taxation`. The planned target `src/taxation/tax_request.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at pinned source line 1367.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Pin approved price, discount order, tax policy and rounding basis per edition. Preserve exact arithmetic via owners and explicit residuals. Missing tax or currency evidence blocks qualified issuance rather than falling back to a rate. Carry tax request with the exact named taxation record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Supply exact lines, qualified tax context and approved effective date to responsible owner, retaining requested calculation apart from acceptance or settlement.

# Integration

```text
approved price, discount, terms and Taxation evidence
   ↓
tax request
   ↓
exact invoice pricing and corrections
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible tax request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PriceUnavailable`, `TaxBasisUnknown`, `PrecisionUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PriceEdition`, `RuleOrder`, `LineId`, `Unit`, `Currency`, `ExactAmount`, `TaxBasis`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two USD10 taxable lines plus exempt line of USD5 are sent with distinct scope tags and effective date. A missing qualified tax context cannot silently yield USD0 returned tax.

Shared acceptance context: Apply [L](../../INVOICING-ACCEPTANCE-159.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
