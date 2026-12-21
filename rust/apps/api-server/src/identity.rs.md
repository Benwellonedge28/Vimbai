# identity.rs design contract

**Contract:** TRUST7-002 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/identity.rs). Pinned source sampled (f78323dae2e34b7983d11a377788a7b7db635280). Opening lines were sampled; proposed behavior and test coverage below are not verified runtime claims.

## Owned behavior

Bind enrollment, authentication and continuation to current scoped Platform Identity evidence; no HTTPS route acceptance can issue implicit authorization.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

IdentityContinuationNotAuthorized cannot use privileged operations. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-002-A1

HTTP sign-in returning factor continuation must not create protected effects. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/apps/api-server/src/identity.rs:55](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/src/identity.rs#L55).

Observed source: Pinned identity source declares an audit-record kind distinct from the account and role declarations.

Required boundary: An audit record reference is not account creation, role change or identity evidence. Retain audit observation and owner state independently and omit secret material from reports.

**File-specific proposed acceptance (NotRun):** Toy identity outcome has audit observation Present and account state Unknown, preserve both without processing actual credentials or account records.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/apps/api-server/src/identity.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/identity.rs). Start at the pinned review anchor **const ACCOUNT**, line 53; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob f78323dae2e34b7983d11a377788a7b7db635280): Identity handlers are separate from tenancy and protected journal routes.

Proposed readiness behavior: A valid token proves session identity only; no implied Book access or owner approval.

Revision 21, source observation at 2187ba166dcc (Git blob f78323dae2e34b7983d11a377788a7b7db635280): The provided routes call the legacy attach and detach operations and then audit their result.

Proposed protected behavior: Apply the proposed protected transition rule at authenticated entry and in the storage mutation, not only in UI or audit. Reject ordinary detach for protected Books; loss of reply is resolved by the original intent identity without new authorization side effects. Existing supported organization listing preserves projection boundaries.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/src/identity.rs
   ↓
qualified view or downstream adapter
```

## Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

## Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Protected representation: Keep audit success and independent state readback distinct; avoid publishing member details to unauthorized readers.

Keep versioned provider fields, stable IDs and exact types. A placeholder or transport envelope is not a durable owner receipt.

## Testing

Proposed acceptance IDs GW02, GW03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs BT05, BT07, BT13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0445 · rust/apps/api-server/src/identity.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/identity.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/identity.rs.md)

Source Git blob: f78323dae2e34b7983d11a377788a7b7db635280. Companion SHA-256: 8257d04be7f8326af5737c87702060baf104d916cdaf1f4308a5ef5e9f9de609.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const ACCOUNT, L53](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/identity.rs#L53)
- [const ROLE, L54](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/identity.rs#L54)
- [const AUDIT, L55](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/identity.rs#L55)

Local test declarations located: 3; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
