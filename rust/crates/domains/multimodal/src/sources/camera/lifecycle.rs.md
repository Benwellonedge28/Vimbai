# Ownership

This file owns device capture lifecycle.

Exact owning design pin: [rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md:549](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md#L549).

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Planned module named on line 549 of the pinned master; no implementation at this path.
Proposed qualified behavior: Stop capture and wipe temporary authorized buffers when scope, consent or session changes; persist only admitted observations.

**File-specific invariant:** Camera-source capability lifecycle metadata distinguishes declared availability and independently reported session state from received evidence; a state label does not activate a device.

# Integration

```text
authorized source, page or recognition evidence
   ↓
device capture lifecycle
   ↓
qualified document, review or downstream consumers
```

# Scalability

No semantic limit is imposed on eligible source pages, evidence objects or revisions. Use explicit resource budgets and resumable continuations.

# Determinism

Pin stable identity, authority/version and actual temporal basis.

# Resource safety

Use Safe Rust, bounded buffers, checked units and cancellation.

# Errors

Distinguish refused, ambiguous, incomplete, stale and unknown outcomes.

# Serialization

Encode scoped document/page, exact quantities and provenance, independent evidence kind, exact source version and owner receipt.

# Testing

Proposed acceptance IDs DOX03, DOX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/sources/camera/lifecycle.rs is named in **rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md**, line 549. No Rust implementation exists at the pinned path.

**File-specific proposed acceptance (NotRun):** An inert camera capability descriptor is declared supported but has no session/capture result. Keep declared/unknown, no hardware or capture action.

Original acceptance trace: `DOX08`. This is design qualification only; execution and owner acceptance remain NotRun.
