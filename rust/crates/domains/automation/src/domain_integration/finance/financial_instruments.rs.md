# Ownership

This file owns the financial instruments contract for Automation `domain_integration/finance`. The planned target `src/domain_integration/finance/financial_instruments.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 2195.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:2195](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L2195).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Admit only qualified internal business actions with allowed typed parameters and current reviewed authority. No arbitrary remote endpoints, command execution, ledger posting or transfers by Automation, live external communications or offensive actions. Runtime completion cannot mint domain effect receipt. Carry financial instruments as an explicit domain integration / finance record within approved scope, keeping planned, acknowledged and independently applied states separate.

**File-specific invariant:** Instrument capability metadata records original domain catalogue reference and edition independently of valuation, transfer or trade. This contract confines the proposed fixture to inert record metadata, with no actions or source migration.

# Integration

```text
explicitly approved scoped dispatch and qualified internal adapter
   ↓
financial instruments
   ↓
observed step execution and independent owner outcome
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible financial instruments work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActionUnqualified`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `TaskId`, `Scope`, `RunId`, `CapabilityEdition`, `ExpectedRevision`, `OwnerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [N](../../../AUTOMATION-ACCEPTANCE-163.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Instrument catalogue IDs I1 and I2 share a label but remain distinct; no position or settlement result.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#n`. This is design qualification only; execution and owner acceptance remain NotRun.
