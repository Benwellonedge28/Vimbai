# Ownership

This file owns freshness for Platform Identity.

Exact owning design pin: [rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md:1218](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L1218).

# Does not own

This file does not own economic subject relationships, tenant membership, security policy enforcement or Book access.

# Invariants

Planned module; absent at the pin. PLATFORM-IDENTITY-DESIGN.md line 1218 specifies src/authentication_evidence/freshness.rs.

Required behavior: Evaluate validity and current authorization cut separately from evidence issuance timestamp.

**File-specific invariant:** Evidence freshness is reported by authoritative owner for exact policy and identity revision; stale/unknown owner result cannot qualify current protected operation.

# Integration

```text
qualified authentication or lifecycle evidence
   ↓
freshness for Platform Identity
   ↓
authorised scope resolution and Security consumer
```

# Scalability

No semantic limit is imposed on qualified identities, grants, assertions or retained revisions. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, evidence cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, principal/subject identity, evidence type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

IA74-12 (NotRun): Policy or assignment changes after an effective permission projection was cached. Expected: Current protected request revalidates authoritative revisions and does not reuse old permit or assume no risk.


---



### Revision 74: Freshness For Platform Identity

**Planned; NotRun.** `src/authentication_evidence/freshness.rs` is absent from `2187ba166dcc`; see [PLATFORM-IDENTITY-DESIGN.md](../../PLATFORM-IDENTITY-DESIGN.md), pinned blob `654aeb960978125dbedeb00ce7b143cac72e8053`, line 1218.

Evaluate validity and current authorization cut separately from evidence issuance timestamp.

Acceptance: IA74-12 (NotRun): Policy or assignment changes after an effective permission projection was cached. Expected: Current protected request revalidates authoritative revisions and does not reuse old permit or assume no risk.

**File-specific proposed acceptance (NotRun):** Toy current revision 2 has only prior freshness observation for revision 1. Expected stale qualification and no protected handoff.

Original acceptance trace: `IA74-12`. This is design qualification only; execution and owner acceptance remain NotRun.
