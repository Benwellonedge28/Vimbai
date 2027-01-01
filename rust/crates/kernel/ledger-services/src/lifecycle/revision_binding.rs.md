# Ownership

This file owns revision binding within the Ledger Services’ lifecycle boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact owning design pin: [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md:676](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md#L676).

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Reject approval bound to changed content and require reapproval.

**File-specific invariant:** Lifecycle record ties original subject and request edition with supplied outcome evidence, preventing ambiguous matching by display label.

# Integration

```text
Authorized document transition and original owner proof
   ↓
Ledger Services lifecycle/revision_binding
   ↓
Conditional document metadata and audit trail
```

# Scalability

No semantic limit is imposed on qualified lifecycle records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for scope, stable document revision, actor/approval reference, operation key and owner posting receipt. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

LS94-07 (NotRun), in the [owning master](../../LEDGER-SERVICES-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

**File-specific proposed acceptance (NotRun):** Two mock subject revisions share title but distinct IDs and supplied result pointer belongs only to earlier edition; reader preserves original links, no revision change.

Original acceptance trace: `LS94-07`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-01

Built in `revision_binding.rs`. Tested by `an_approval_lapses_when_the_content_changes`. The ledger kernel's own types are reused rather than made again.
