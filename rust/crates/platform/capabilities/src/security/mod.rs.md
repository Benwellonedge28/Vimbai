# Ownership

This file owns the security module surface contract for Capabilities `security`. The planned target `src/security/mod.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 2078.

Exact owning design pin: [rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md:2078](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md#L2078).

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Entitlement, visibility, technical availability and current authority are separately evaluated. Denial, stale evidence or outstanding approval cannot be elevated by a paid plan. Expose the mapped local interfaces: `dependency_confusion.rs`, `descriptor_trust.rs`, `disclosure_constraints.rs`, `downgrade_protection.rs`, `evidence_binding.rs`, `namespace_protection.rs`, `pack_trust.rs`, `provider_trust.rs`, `quarantine_contract.rs`, `replay_protection_contract.rs`, `resource_protection.rs`, `scope_isolation.rs`, `threat_model.rs`, `validation.rs`. Importing has no payment, authority, activation or execution side effects.

**File-specific invariant:** Capabilities security facade declares mapped scope, evidence, trust and protection descriptor interfaces; fail closed on missing owner result, and importing neither grants authority nor runs a capability. Direct owner-local child contracts: `dependency_confusion.rs.md`, `descriptor_trust.rs.md`, `disclosure_constraints.rs.md`, `downgrade_protection.rs.md`, `evidence_binding.rs.md`, `namespace_protection.rs.md`, `pack_trust.rs.md`, `provider_trust.rs.md`, `quarantine_contract.rs.md`, `replay_protection_contract.rs.md`, `resource_protection.rs.md`, `scope_isolation.rs.md`, `threat_model.rs.md`, `validation.rs.md`.

# Integration

```text
separate Monetization facts, access policy and scoped context
   ↓
security module surface
   ↓
owning operation's authority check
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible security module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Toy capability has valid catalogue descriptor and absent matching scope qualification. Facade displays unavailable/unknown and no protected details or execution result.

Original acceptance trace: `rust/crates/platform/capabilities/CAPABILITIES-ACCEPTANCE-168.md#c05`. This is design qualification only; execution and owner acceptance remain NotRun.
