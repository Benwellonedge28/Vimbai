# Ownership

This file owns the source trust binding contract for Payments `policies/evidence`. The planned target `src/policies/evidence/source_trust_binding.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 2218.

Exact owning design pin: [rust/crates/domains/payments/PAYMENTS-DESIGN.md:2218](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/payments/PAYMENTS-DESIGN.md#L2218).

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Qualify Accounting recognition separately from recorded payment. Ledger Services confirms durable posting; checksum, totals and route status are not authentic owner effects. Review exceptions with scope and independent receipt. Source trust binding carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence.

**File-specific invariant:** Source trust descriptor retains original observation source ID and supplied review metadata, not an inferred trust score or eligibility decision.

# Integration

```text
source event receipts and current Accounting approval
   ↓
source trust binding
   ↓
qualified fact and ledger reconciliation
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible source trust binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `ReceiptMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SourceReceipt`, `AccountingFactRef`, `JournalIntentRef`, `LedgerReceipt`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [S](../../../PAYMENTS-ACCEPTANCE-158.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two hypothetical source references share title with distinct opaque IDs, one has missing review pointer; reader preserves unknown and recorded coverage without vetting source.

Original acceptance trace: `rust/crates/domains/payments/PAYMENTS-ACCEPTANCE-158.md#s`. This is design qualification only; execution and owner acceptance remain NotRun.
