# Ownership

This file owns the security decision binding contract for Reporting `security`. The planned target `src/security/security_decision_binding.rs` appears in the [pinned master](../../REPORTING-DESIGN.md) at source line 2537.

Exact owning design pin: [rust/crates/domains/reporting/REPORTING-DESIGN.md:2537](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/reporting/REPORTING-DESIGN.md#L2537).

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

# Invariants

Reconcile each qualified owner identity and coverage; valid format or byte integrity is not assurance of correctness or authority. Apply current audience rules, protective minimization and opaque denial for sensitive scope. Carry security decision binding with the exact qualified security record. Do not infer another scope, source revision or owner outcome.

**File-specific invariant:** External decision references remain independently identified records for an ordinary report edition; no decision is recreated from a status flag. This owner-local record surface preserves opaque supplied decision-reference and exact report operation revision as distinct supplied metadata. A reference, label or review-record presence cannot issue authority, reveal underlying data or establish a financial or publication effect; independently supplied outcome remains separate.

# Integration

```text
qualified source-owner decisions and protected evidence
   ↓
security decision binding
   ↓
independent verifier and authorized output readers
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible security decision binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageMissing`, `VerifiedOwnerMissing`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OwnerRef`, `Revision`, `Scope`, `PolicyEdition`, `GrantedPurpose`, `EvidenceCoverage`, `VerificationOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [J](../../REPORTING-ACCEPTANCE-155.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Report R has historical review-reference A and current unresolved reference B. Reader retains both statuses, no grant or publication inferred. Additional proposed observation: Two hypothetical decision descriptors share action name but differ report edition and review pointer. Keep independent recorded statuses without deciding access.

Original acceptance trace: `rust/crates/domains/reporting/REPORTING-ACCEPTANCE-155.md#j`. This is design qualification only; execution and owner acceptance remain NotRun.
