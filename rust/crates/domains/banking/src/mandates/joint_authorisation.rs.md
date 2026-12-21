# Ownership

This file owns the joint authorisation contract for Banking `mandates`. The planned target `src/mandates/joint_authorisation.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 739.

Exact owning design pin: [rust/crates/domains/banking/BANKING-DESIGN.md:739](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L739).

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Bank account identity is scoped to provider, institution, instrument and Book. Keep aliases, historic account revisions and authorized roles separately; matching labels never join accounts. A relationship, identifier or bank connection does not grant permission to move funds or establish compliance. Carry joint authorisation with the exact named mandates record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

**File-specific invariant:** A recorded ordinary business account joint-review document reference is independent of owner identity and actual authorization, not permission to operate accounts.

# Integration

```text
qualified institution and account evidence
   ↓
joint authorisation
   ↓
authorized bank account registry and mapping
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible joint authorisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccountAmbiguous`, `ScopeMismatch`, `MappingUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BankId`, `AccountId`, `BookScope`, `ExternalId`, `Revision`, `AccountClass`, `Currency`, `MandateRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A](../../BANKING-ACCEPTANCE-157.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fictional joint account record J has one externally supplied review reference and missing second-party review. Reader reports partial administrative evidence, no authorization or transfer.

Original acceptance trace: `rust/crates/domains/banking/BANKING-ACCEPTANCE-157.md#a`. This is design qualification only; execution and owner acceptance remain NotRun.
