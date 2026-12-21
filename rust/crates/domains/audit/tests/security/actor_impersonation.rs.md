# Ownership

This file owns the actor impersonation verification fixture within Audit `tests/security`. Planned target `tests/security/actor_impersonation.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 4018.

Exact owning design pin: [rust/crates/domains/audit/AUDIT-DESIGN.md:4018](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L4018).

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Every disclosure and export requires present permission, purpose, scoped fields and expected record version. A legal hold blocks disposal. Verify data and its access policy separately; never output hidden metadata or quietly restore revoked access. Use inert fixture identities, one entitled and one not, to assert that only the scope-bound identity is accepted. Do not use real accounts or bypass techniques.

**File-specific invariant:** Synthetic conflicting actor evidence cannot qualify an audit event.

# Integration

```text
current scoped authorization and protected evidence
   ↓
actor impersonation
   ↓
authorized evidence reader, importer or case reviewer
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible actor impersonation inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `DisclosureDenied`, `AuthorityRevoked`, `RetentionHeld`, `ManifestIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AccessDecisionRef`, `SubjectScope`, `Purpose`, `ManifestRef`, `RecipientRef`, `HoldRef`, `DispositionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

Apply [P](../../AUDIT-ACCEPTANCE-150.md#p) and check the actor impersonation invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy assertion A1 and independent ref A2 disagree; record remains unverified, no protected metadata exposed.

Original acceptance trace: `rust/crates/domains/audit/AUDIT-ACCEPTANCE-150.md#p`. This is design qualification only; execution and owner acceptance remain NotRun.
