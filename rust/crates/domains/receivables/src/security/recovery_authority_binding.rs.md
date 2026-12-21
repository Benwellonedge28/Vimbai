# Ownership

This file owns the recovery authority binding contract for Receivables `security`. The planned target `src/security/recovery_authority_binding.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 2394.

Exact owning design pin: [rust/crates/domains/receivables/RECEIVABLES-DESIGN.md:2394](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L2394).

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Revalidate authorization and accessible fields at effect and disclosure. A flag, approval, receipt or mandate is scoped to one decision and does not prove fraud, grant access or initiate collection. Retain minimal protected evidence. For recovery authority binding, compare original scoped operation and immutable payload, then reconcile actual persisted effects before retry. Timeout and request acceptance cannot certify completion.

**File-specific invariant:** This owner-local record surface preserves opaque supplied recovery-review reference and original recovery observation edition as distinct supplied metadata. A reference, label or review-record presence cannot issue authority, reveal underlying data or establish a financial or publication effect; independently supplied outcome remains separate.

# Integration

```text
authorized policy and qualified source evidence
   ↓
recovery authority binding
   ↓
least-privilege controls and independent review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible recovery authority binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeDenied`, `EvidenceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `GrantRef`, `PolicyEdition`, `Purpose`, `CounterpartyScope`, `ApprovalRef`, `SourceEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [H](../../RECEIVABLES-ACCEPTANCE-158.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mock recovery descriptions share amount, one has review pointer for another source ID. Distinguish linked versus unmatched without collection.

Original acceptance trace: `rust/crates/domains/receivables/RECEIVABLES-ACCEPTANCE-158.md#h`. This is design qualification only; execution and owner acceptance remain NotRun.
