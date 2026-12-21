# Ownership

This file owns the legal authority binding contract for Receivables `legal`. The planned target `src/legal/legal_authority_binding.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 1815.

Exact owning design pin: [rust/crates/domains/receivables/RECEIVABLES-DESIGN.md:1815](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L1815).

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Promises and draft arrangements do not equal receipt or recognition. Disputed and protected balances are visible only in authorized scope, never silently re-aged. This boundary records case evidence only, with no automated outreach, collection enforcement or legal determination. Qualify legal authority binding against current grant and approved purpose. Denied scopes expose no credentials, protected merchant/party information or existence signals.

**File-specific invariant:** Legal authority reference descriptor preserves externally supplied review/case reference and exact source edition, no independent legal finding or enforcement.

# Integration

```text
qualified due dates, resolved disputes and human-approved case evidence
   ↓
legal authority binding
   ↓
account ageing and supervised collection review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible legal authority binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CaseRestricted`, `UnderDispute`, `ArrangementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OpenItemId`, `DatedTerms`, `CaseRef`, `AsOf`, `DisputeStatus`, `PromiseRef`, `ReviewReceipt`, `Amount`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [E](../../RECEIVABLES-ACCEPTANCE-158.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two synthetic claim descriptors share docket label but distinct case IDs and supplied authority-reference coverage; reader preserves separate metadata without legal action.

Original acceptance trace: `rust/crates/domains/receivables/RECEIVABLES-ACCEPTANCE-158.md#e`. This is design qualification only; execution and owner acceptance remain NotRun.
