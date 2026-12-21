# lib.rs design contract

**Contract:** TRUST9-001 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Keep registered route groups tied to shared scoped authority middleware; declaration does not qualify domain runtime.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ApiCapabilityUnavailable no anonymous substitute path. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-001-A1

Direct and nested protected paths both refuse revoked tenant. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned source-backed: [lib.rs](lib.rs) line 1100. The pinned health response starts with a healthy status label, engine name and calculator count; it subsequently attaches local profile descriptors where available.

Required invariant: Preserve the compatible liveness response separately from qualified dependency readiness and profile completeness; a count or configured profile label alone cannot prove readiness.

Proposed acceptance (NotRun): A synthetic local report engine lists ten calculator entries but its owner's dependency status is unknown; compatibility health data remains visible and qualified readiness is unknown.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns declared module wiring and exports in [`rust/apps/api-server/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/lib.rs). Start at the pinned review anchor **mod accounting_book**, line 23; an anchor is not a verified runtime effect.

#### Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

#### Invariants

Revision 51 source observation at 2187ba166dcc (blob e654ed22a77406518cdd6a31a0729fa9aa99561d): Router exposes calculators, records and named compatibility endpoints.

Proposed readiness behavior: Maintain stable routes, version protected schema and verify method/capability before handler; no implicit fallback.

Revision 36 source observation at 2187ba166dcc (blob e654ed22a77406518cdd6a31a0729fa9aa99561d): The pension-accounting-calculate route and pension calculator alias both delegate to the bridge.

Proposed protected behavior: Preserve route selection and output compatibility; a successful calculation cannot create a plan, remittance, accounting decision or journal.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

#### Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/src/lib.rs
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

Protected representation: Pass exact value conversion only on separately negotiated protected version; legacy JSON remains readable.

Expose delegated versioned types; do not create a second serialization authority.

#### Testing

Proposed acceptance IDs GW01, GW06, GW12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IP07, IP08, IP15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---



---

#### F0450 · rust/apps/api-server/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/lib.rs.md)

Source Git blob: e654ed22a77406518cdd6a31a0729fa9aa99561d. Companion SHA-256: 9743706d544286f6b939fb67b5a567039d785110fbad6e088b2bf6c685be149f.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod accounting_book, L23](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/lib.rs#L23)
- [mod accounting_standards, L24](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/lib.rs#L24)
- [mod device_quarantine, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/lib.rs#L25)

Local test declarations located: 36; not executed by this card.

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
