# Ownership

This file owns the debtor limit contract for Receivables `credit_management/limits`. The planned target `src/credit_management/limits/debtor_limit.rs` appears in the [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 718.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

A charge, penalty, terms change or reference rate requires scoped reviewed authorization and version. Quote direction and exact basis are separate. An exposure score or history does not approve decisions, grant rights or execute payment. Carry debtor limit with the exact named credit management / limits record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

A limit record preserves owner supplied debtor identity and edition without granting authority.

# Integration

```text
qualified contract terms and reviewed source observations
   ↓
debtor limit
   ↓
bounded exposure and terms review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible debtor limit work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TermsUnqualified`, `QuoteMissing`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TermsId`, `Edition`, `DebtorRef`, `EffectivePeriod`, `Currency`, `RateBasis`, `ApprovalRef`, `QuoteRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A revised limit for debtor A cannot alter same-labelled debtor B's recorded limit.

Apply [D](../../../RECEIVABLES-ACCEPTANCE-158.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
