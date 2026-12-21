# Ownership

This file owns the publication authority binding contract for Reporting `security`. The planned target `src/security/publication_authority_binding.rs` appears in the [pinned master](../../REPORTING-DESIGN.md) at source line 2532.

Exact owning design pin: [rust/crates/domains/reporting/REPORTING-DESIGN.md:2532](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/reporting/REPORTING-DESIGN.md#L2532).

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

# Invariants

Reconcile each qualified owner identity and coverage; valid format or byte integrity is not assurance of correctness or authority. Apply current audience rules, protective minimization and opaque denial for sensitive scope. Qualify publication authority binding against current authority for the exact audience and artifact edition. A stale grant or review cannot authorize a new effect.

**File-specific invariant:** A reviewed ordinary report edition and independently supplied publication record are distinct evidence statuses, and the reader does not publish. This owner-local record surface preserves opaque supplied publication-review reference and exact report/audience edition as distinct supplied metadata. A reference, label or review-record presence cannot issue authority, reveal underlying data or establish a financial or publication effect; independently supplied outcome remains separate.

# Integration

```text
qualified source-owner decisions and protected evidence
   ↓
publication authority binding
   ↓
independent verifier and authorized output readers
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible publication authority binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Report R@1 has reviewed publication proposal, R@2 changed and no publication record. Reader shows both editions and no published result. Additional proposed observation: Two mock publication records share title, review pointer applies to one edition and not the other. Read metadata only, no publication.

Original acceptance trace: `rust/crates/domains/reporting/REPORTING-ACCEPTANCE-155.md#j`. This is design qualification only; execution and owner acceptance remain NotRun.
