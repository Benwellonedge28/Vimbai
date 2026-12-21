# Ownership

This file owns legacy income value for Domain Identity.

Exact owning design pin: [rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:1921](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md#L1921).

# Does not own

This file does not own login authenticator, issuer secrets, tenancy membership or role grants.

# Invariants

Planned module; absent at the pin. DOMAINS-IDENTITY-DESIGN.md line 1921 specifies src/migration/legacy_income_value.rs.

Required behavior: Preserve original exact value if qualified. Lost floating-point precision cannot be invented from legacy projection.

**File-specific invariant:** Retain only synthetic legacy data status and exact source-record identity, with amount values withheld from this administrative projection; absent is not verified zero or current income assertion.

# Integration

```text
qualified economic identity and provenance evidence
   ↓
legacy income value for Domain Identity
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

IA74-05 (NotRun): A profile marked verified by legacy document threshold is migrated without primary verification evidence. Expected: Retain historical status and source but don't upgrade assurance. Missing evidence remains explicit.


---



### Revision 74: Legacy Income Value For Domain Identity

**Planned; NotRun.** `src/migration/legacy_income_value.rs` is absent from `2187ba166dcc`; see [DOMAINS-IDENTITY-DESIGN.md](../../DOMAINS-IDENTITY-DESIGN.md), pinned blob `65277af63795d4bf3522d862d441107ce135915d`, line 1921.

Preserve original exact value if qualified. Lost floating-point precision cannot be invented from legacy projection.

Acceptance: IA74-05 (NotRun): A profile marked verified by legacy document threshold is migrated without primary verification evidence. Expected: Retain historical status and source but don't upgrade assurance. Missing evidence remains explicit.

**File-specific proposed acceptance (NotRun):** A historical synthetic property has explicit zero in source record and another absent value; dry metadata summary keeps present and absent distinct without exposing income data or making eligibility decisions.

Original acceptance trace: `IA74-05`. This is design qualification only; execution and owner acceptance remain NotRun.
