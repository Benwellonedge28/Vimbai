# Ownership

This file owns the penalty due date contract for Compliance `penalties`. The planned target `src/penalties/penalty_due_date.rs` appears in the [pinned master](../../COMPLIANCE-DESIGN.md) at source line 1987.

Exact owning design pin: [rust/crates/domains/compliance/COMPLIANCE-DESIGN.md:1987](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/compliance/COMPLIANCE-DESIGN.md#L1987).

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

An allegation, recommendation, assigned correction, control implementation and independent verification are different. No autonomous punitive action, contact or change in user's financial/legal/employee status. Report protected case metadata only within scope. Record original case and qualified reviewer for penalty due date; pending, proposed and independently resolved remain distinct without automatic punitive or external effect.

**File-specific invariant:** A due-date metadata record comes from the original qualified external notice edition, separate from estimated or disputed dates; no payment action follows.

# Integration

```text
qualified raised issues and supervised reviewed actions
   ↓
penalty due date
   ↓
case history, independent retest and governance
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible penalty due date work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewRequired`, `RemediationUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CaseId`, `FindingRef`, `Scope`, `OwnerRef`, `ActionRevision`, `RetestRef`, `ReviewEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M](../../COMPLIANCE-ACCEPTANCE-162.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fictional notice N@1 has recorded date label D1; N@2 carries changed date D2 pending review. Preserve both dated references and no due-date mutation of N@1.

Original acceptance trace: `rust/crates/domains/compliance/COMPLIANCE-ACCEPTANCE-162.md#m`. This is design qualification only; execution and owner acceptance remain NotRun.
