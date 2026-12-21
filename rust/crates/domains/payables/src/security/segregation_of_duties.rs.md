# Ownership

This file owns the segregation of duties contract for Payables `security`. The planned target `src/security/segregation_of_duties.rs` appears in the [pinned master](../../PAYABLES-DESIGN.md) at source line 2082.

Exact owning design pin: [rust/crates/domains/payables/PAYABLES-DESIGN.md:2082](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/payables/PAYABLES-DESIGN.md#L2082).

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants.

# Invariants

Current authorization and approved revision govern scoped effect. Risk signals and arithmetic results are not accusations, permission or evidence of controlled obligations; unauthorized outputs reveal neither amount nor existence. Carry segregation of duties with the exact named security record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

**File-specific invariant:** Segregation review descriptor carries supplied distinct role/context references and protected decision pointer, never issuing roles or confirming authorization.

# Integration

```text
current scoped policy editions and qualified owner evidence
   ↓
segregation of duties
   ↓
approved decision and secure disclosure
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible segregation of duties work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeRevoked`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AuthorityRef`, `PolicyEdition`, `SubjectScope`, `ExactAmount`, `Currency`, `Purpose`, `DecisionRevision`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [H](../../PAYABLES-ACCEPTANCE-159.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mock reviews have same label and separate role references; one review pointer missing. Display evidence coverage without approving or settling bills.

Original acceptance trace: `rust/crates/domains/payables/PAYABLES-ACCEPTANCE-159.md#h`. This is design qualification only; execution and owner acceptance remain NotRun.
