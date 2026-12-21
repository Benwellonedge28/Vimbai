# Ownership

This file owns migration validation for Domain Identity.

Exact owning design pin: [rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:1924](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md#L1924).

# Does not own

This file does not own login authenticator, issuer secrets, tenancy membership or role grants.

# Invariants

Planned module; absent at the pin. DOMAINS-IDENTITY-DESIGN.md line 1924 specifies src/migration/migration_validation.rs.

Required behavior: Check exact reference lineage, owner scope and evidence eligibility independently of row counts.

**File-specific invariant:** A read-only synthetic migration comparison retains original source-reference lineage; same counts cannot prove exact subject/Book mapping. No actual migration or account action occurs.

# Integration

```text
qualified economic identity and provenance evidence
   ↓
migration validation for Domain Identity
   ↓
authorised identity relationship or disclosure consumer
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

IA74-15 (NotRun): Migration keeps identity/assignment counts but swaps an issuer/subject, Book, or role endpoint. Expected: Block qualification by exact link and authority checks and retain original records readably.


---



### Revision 74: Migration Validation For Domain Identity

**Planned; NotRun.** `src/migration/migration_validation.rs` is absent from `2187ba166dcc`; see [DOMAINS-IDENTITY-DESIGN.md](../../DOMAINS-IDENTITY-DESIGN.md), pinned blob `65277af63795d4bf3522d862d441107ce135915d`, line 1924.

Check exact reference lineage, owner scope and evidence eligibility independently of row counts.

Acceptance: IA74-15 (NotRun): Migration keeps identity/assignment counts but swaps an issuer/subject, Book, or role endpoint. Expected: Block qualification by exact link and authority checks and retain original records readably.

**File-specific proposed acceptance (NotRun):** Fixture source IDs A and B map to separate synthetic record IDs, preview exchanges references while preserving count. Dry comparison reports mismatch and leaves original data.

Original acceptance trace: `IA74-15`. This is design qualification only; execution and owner acceptance remain NotRun.
