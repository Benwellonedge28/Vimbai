# Ownership

This file owns the dependency confusion contract for Capabilities `security`. The planned target `src/security/dependency_confusion.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 2087.

Exact owning design pin: [rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md:2087](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md#L2087).

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Entitlement, visibility, technical availability and current authority are separately evaluated. Denial, stale evidence or outstanding approval cannot be elevated by a paid plan. For dependency confusion, pin provider, applicable version and dependency evidence. Report unsupported, unknown and degraded separately; acknowledgement or registration is not readiness.

**File-specific invariant:** An extension dependency reference must identify exact registered owner namespace and required edition; an ambiguous or mismatched candidate stays unresolved, without fallback substitution.

# Integration

```text
separate Monetization facts, access policy and scoped context
   ↓
dependency confusion
   ↓
owning operation's authority check
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible dependency confusion work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityDenied`, `EntitlementMissing`, `ApprovalOutstanding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `subject_ref`, `entitlement_ref`, `authority_ref`, `decision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C05](../../CAPABILITIES-ACCEPTANCE-168.md#c05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mock dependency descriptors share name and have distinct namespace IDs. Required namespace N1 has no matching qualified candidate. Refuse unresolved dependency instead of selecting N2, no installation.

Original acceptance trace: `rust/crates/platform/capabilities/CAPABILITIES-ACCEPTANCE-168.md#c05`. This is design qualification only; execution and owner acceptance remain NotRun.
