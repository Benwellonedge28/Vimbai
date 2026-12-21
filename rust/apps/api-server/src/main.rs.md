# main.rs design contract

**Contract:** TRUST9-003 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/main.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Activate qualified listener and required storage, trust and scoped route profile before readiness. No unapproved provider fallback.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ApiInitializationUnqualified prevents ready state. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-003-A1

Bind failure after configuration causes zero admitted requests. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned source-backed: [main.rs](main.rs) line 18. Pinned worker configuration falls back to the observed processor parallelism when a positive override is absent and uses a fallback if that observation is unavailable.

Required invariant: Worker count is an operational configuration and resource bound, not a semantic limit on accepted Books or report record populations; retain explicit incomplete status and distinguish chosen capacity from actual readiness.

Proposed acceptance (NotRun): A synthetic deployment advertises two worker slots and receives three local report requests; the third remains deferred or explicitly refused under capacity policy without truncation or a completed result claim.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns declared module wiring and exports in [`rust/apps/api-server/src/main.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/main.rs). Start at the pinned review anchor **fn workers**, line 12; an anchor is not a verified runtime effect.

#### Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

#### Invariants

Revision 51 source observation at 2187ba166dcc (blob 0680105f7256c99a69f0a66bde2d4f8f2642e12f): Main config includes API bind address and startup routines.

Proposed readiness behavior: Qualify selected backend and deployed route manifest generation, not liveness alone.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

#### Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/src/main.rs
   ↓
qualified view or downstream adapter
```

#### Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

#### Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

#### Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

#### Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

#### Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Expose delegated versioned types; do not create a second serialization authority.

#### Testing

Proposed acceptance IDs GW05, GW12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---



---

#### F0452 · rust/apps/api-server/src/main.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/main.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/main.rs.md)

Source Git blob: 0680105f7256c99a69f0a66bde2d4f8f2642e12f. Companion SHA-256: 60ae211f2e37b1b31abd1275eef058cac36946e9d9ef98ba7e672c8b4d72e018.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [fn workers, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/main.rs#L12)
- [fn main, L24](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/main.rs#L24)
- [fn serve, L38](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/main.rs#L38)

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
