# Ownership

This file owns the Ledger Services `context/caller_context` contract for owner ports and Ledger Services workflow. Its source destination, `rust/crates/kernel/ledger-services/src/context/caller_context.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md:219](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md#L219).

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Carry evaluated authenticated actor context and scope constraint; reject changes of caller mid-resume.

Historic evidence does not carry present authorization; enforce the current caller and scope on resume.

**File-specific invariant:** Caller context descriptor carries opaque supplied current-context pointer and original scoped request identity only; it does not authenticate, issue permissions or reveal identities.

# Integration

```text
authenticated caller, approved policy and adapter cut
   ↓
rust/crates/kernel/ledger-services/src/context/caller_context.rs
   ↓
owner ports and Ledger Services workflow
```

Logical typed contract: CallerContext, Scope, BookIdentity, PolicyEdition, RecordingCut. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped context work. Do not persist credentials in checkpoints; release leases on timeout or cancellation. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Do not persist credentials in checkpoints; release leases on timeout or cancellation. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for Forbidden, ScopeMismatch, ExpiredSnapshot. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with CallerContext, Scope, BookIdentity, PolicyEdition, RecordingCut. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LS96-06 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, restart under the same historical cut after caller access changes and prove no records are disclosed under invalid scope. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Two mock context records same label but distinct request IDs and supplied context editions; reader keeps both and does not decide access.

Original acceptance trace: `LS96-06`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-01

Built in `caller_context.rs`. Tested by `two_records_with_one_actor_keep_their_requests_and_a_resume_by_another_is_refused`. The ledger kernel's own types are reused rather than made again.
