# Ownership

This file owns atomic scoped allocation of evidence.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:2014](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L2014).

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot grant regulatory authority, file a return, settle funds or post a journal.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 513f5835e91a6771919488fd0177e4df8e8d542d): Planned module named on line 2014 of the pinned master; no implementation at this path.
Proposed qualified behavior: Check both remaining obligation and verified payment remainder under same fence; partial/credit explicitly distinct, no inferred payment.

**File-specific invariant:** File-specific design boundary preserves supplied allocation record ties original obligation and receipt references with exact currency and residual; no matching inference or transfer operation. Keep independent original record scope, evidence reference and documentary coverage; a read fixture cannot establish external authority or financial effect.

# Integration

```text
authorized tax scope, rule or receipt evidence
   ↓
atomic scoped allocation of evidence
   ↓
qualified determination, filing or Accounting consumers
```

# Scalability

No semantic limit is imposed on tax profiles, eligible periods or historical editions. Use explicit budgets, continuation and no silent truncation.

# Determinism

Pin version, unit, policy, effective dates and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped cancellation.

# Errors

Distinguish incomplete, unknown, refused and stale authority.

# Serialization

Encode versioned rule, fact and edition identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

# Testing

Proposed acceptance IDs TFX05, TFX08, TFX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/taxation/TAXATION-DESIGN.md**, line 2014. No Rust implementation exists at the pinned path.

**File-specific proposed acceptance (NotRun):** Two toy payment allocation descriptors share amount, one linked to a different obligation ID and has unresolved remainder. Reader preserves source IDs and no settlement.

Original acceptance trace: `TFX05`. This is design qualification only; execution and owner acceptance remain NotRun.
