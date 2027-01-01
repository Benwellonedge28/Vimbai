# Ownership

This file owns the Ledger Services `context/mod` contract for owner ports and Ledger Services workflow. Its source destination, `rust/crates/kernel/ledger-services/src/context/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md:215](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md#L215).

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Export shared immutable request context types without synthesizing Book or actor authority.

Historic evidence does not carry present authorization; enforce the current caller and scope on resume.

**File-specific invariant:** Shared context facade exposes opaque immutable input descriptors and supplied independent context/edition references; no credential, authority issuance or actual execution on import. Exact owning direct interfaces: request.rs, book_context.rs, organisation_context.rs, caller_context.rs, financial_context.rs, currency_context.rs, temporal_context.rs, policy_context.rs, snapshot_context.rs, consistency_context.rs, execution_context.rs, evidence_context.rs, validation.rs. Direct owner-local child contracts: `book_context.rs.md`, `caller_context.rs.md`, `consistency_context.rs.md`, `currency_context.rs.md`, `evidence_context.rs.md`, `execution_context.rs.md`, `financial_context.rs.md`, `organisation_context.rs.md`, `policy_context.rs.md`, `request.rs.md`, `snapshot_context.rs.md`, `temporal_context.rs.md`, `validation.rs.md`.

# Integration

```text
authenticated caller, approved policy and adapter cut
   ↓
rust/crates/kernel/ledger-services/src/context/mod.rs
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

**File-specific proposed acceptance (NotRun):** Two synthetic contexts share a request title but differ cut, caller-pointer and budget metadata; catalogue preserves them independently without deciding authorization.

Original acceptance trace: `LS96-06`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-01

Built in `mod.rs`. Tested by `two_contexts_with_one_title_but_other_cuts_callers_and_budgets_stay_two`. The ledger kernel's own types are reused rather than made again.
