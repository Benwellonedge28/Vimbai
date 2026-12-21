# Ownership

This file owns the threat model contract for Capabilities `security`. The planned target `src/security/threat_model.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 2079.

Exact owning design pin: [rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md:2079](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md#L2079).

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Entitlement, visibility, technical availability and current authority are separately evaluated. Denial, stale evidence or outstanding approval cannot be elevated by a paid plan. For threat model, pin the security record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

**File-specific invariant:** Threat-model documentation records bounded data and authority assumptions, unresolved qualification and accountable owners. A missing threat review must not be labelled evidence of safe operation.

# Integration

```text
separate Monetization facts, access policy and scoped context
   ↓
threat model
   ↓
owning operation's authority check
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible threat model work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Synthetic component review lists one evaluated control and one outstanding owner review. Threat summary marks incomplete; no safe-operation status is claimed.

Original acceptance trace: `rust/crates/platform/capabilities/CAPABILITIES-ACCEPTANCE-168.md#c05`. This is design qualification only; execution and owner acceptance remain NotRun.
