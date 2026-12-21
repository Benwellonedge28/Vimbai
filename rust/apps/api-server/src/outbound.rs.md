# outbound.rs design contract

**Contract:** TRUST8-011 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/outbound.rs). Pinned source sampled (845fa3f52775a407d8930ccc81e8db91a76c4442). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Validate explicit approved destination, scope and allowed egress profile before outbound delivery; use safe diagnostics and separate receipts.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

OutboundRouteUnqualified emits no external request. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-011-A1

Change destination before dispatch to unapproved region and observe no send. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 109 readiness rider: Distinguish unsupported transport and observed delivery

[Review scope](../../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `845fa3f52775a407d8930ccc81e8db91a76c4442`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Webhook sender adapter, no autonomous contact here

**Typed input and preconditions:** Authorized delivery intent, declared scheme/provider capability, exact dispatch ID/digest; pinned PlainHttp does not deliver HTTPS..

**Required result:** Preserve compatibility reason and explicit NotSupported or Failed. Only separately approved adapter can obtain accepted/acknowledged outcome bound to dispatch.

**Failure/no-effect boundary:** Never downgrade transport automatically or report delivered from configuration. This packet triggers no actual outbound sends.

**Acceptance cases (NotRun):**

- B109-05-A: Declared HTTPS with this adapter returns unsupported with no alternative dispatch.
- B109-05-B: Approved mock adapter accepts but no recipient acknowledgment leaves Accepted, not Delivered.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/apps/api-server/src/outbound.rs:15](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/src/outbound.rs#L15).

Observed source: Pinned outbound module declares an HTTP adapter type; declaration does not prove delivery or any approved destination.

Required boundary: Keep adapter description distinct from transport acknowledgement and independently supplied owner outcome; no claim of successful application from adapter presence.

**File-specific proposed acceptance (NotRun):** Toy outbound descriptor A1 Registered with delivery Unknown remains unresolved, without invoking adapter or constructing any request.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/apps/api-server/src/outbound.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/outbound.rs). Start at the pinned review anchor **struct PlainHttp**, line 15; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob 845fa3f52775a407d8930ccc81e8db91a76c4442): Current build reports HTTPS endpoint unreachable rather than having a TLS transport.

Proposed readiness behavior: No downgrade to HTTP to satisfy HTTPS request; qualify transport independently of provider/consumer acknowledgement.

Revision 20, source observation at 2187ba166dcc (Git blob 845fa3f52775a407d8930ccc81e8db91a76c4442): The pinned PlainHttp explicitly has no TLS client and reports HTTPS as unreachable.

Proposed protected behavior: For protected delivery, require a qualified TLS-capable transport configured through an authorized destination policy, with no downgrade or silent redirect. Validate an approved destination before message release, bound connection, request and response resources, and cancel safely; timeouts after possible send remain Unknown.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/src/outbound.rs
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

Protected representation: Return transport class, safe code, attempt identifier, and classified failure. Never expose private addresses, secrets or raw provider response text to clients.

Keep versioned provider fields, stable IDs and exact types. A placeholder or transport envelope is not a durable owner receipt.

## Testing

Proposed acceptance IDs GW05, GW10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IE14, IE15, IE16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0454 · rust/apps/api-server/src/outbound.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/outbound.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/outbound.rs.md)

Source Git blob: 845fa3f52775a407d8930ccc81e8db91a76c4442. Companion SHA-256: d05acecd9ffc52ee1b3081442a971afe188f9aa2d6b9e2019ba90f6aa073c020.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [struct PlainHttp, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/outbound.rs#L15)
- [fn post, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/outbound.rs#L18)

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


## Canonical future module surface reconciliation (NotRun)

The planned companion `rust/apps/api-server/src/outbound/mod.rs.md` is reconciled here, retaining the pinned active flat implementation only. The direct planned child descriptors are `outbound_transport_binding.rs`, `outbound_request_context.rs`, `destination_validation.rs`, `transport_security_binding.rs`, `credential_binding.rs`, `deadline_binding.rs`, `response_budget.rs`, `outbound_outcome.rs`, `legacy_sender.rs`. No new nested root is created. Preserve existing public interface and compatibility until separately qualified migration.

### Ownership

This file owns the outbound module surface contract for Api Server `outbound`. The planned target `src/outbound/mod.rs` appears in the [pinned master](../API-SERVER-DESIGN.md) at source line 3876.

### Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

### Invariants

Only registered scoped exchange, with no arbitrary external destinations or commands. Transfer completion and outbox acknowledgement are not owner application. Recheck access at resume and delivery. Expose only mapped local interfaces: `credential_binding.rs`, `deadline_binding.rs`, `destination_validation.rs`, `legacy_sender.rs`, `outbound_outcome.rs`, `outbound_request_context.rs`, `outbound_transport_binding.rs`, `response_budget.rs`, `transport_security_binding.rs`. Imports perform no work and confer no authority. Keep the [existing flat module](outbound.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
authorized peer, document and delivery projection
   ↓
outbound module surface
   ↓
staged exchange and independently qualified application
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

### Scalability

No semantic limit is imposed on eligible outbound module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `TransferIncomplete`, `DestinationUnapproved`, `RevokedAudience`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `scope_ref`, `upload_id`, `original_operation_id`, `checkpoint`, `projection_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [A05](../API-SERVER-ACCEPTANCE-175.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


### Distinct planned acceptance A05 (NotRun)

Synthetic catalogue inspection preserves nine direct descriptors, transport Accepted observation and independent owner effect Unknown. Missing required scope evidence keeps outbound outcome unqualified; no request, credential access or actual transmission.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/apps/api-server/src/outbound.rs` to the master-planned future façade `rust/apps/api-server/src/outbound/mod.rs` (master `rust/apps/api-server/API-SERVER-DESIGN.md:3876`). The current flat module remains the single active implementation. Current source SHA-256: `bb172935b7d81a75a1d064f99f377b9236b09adcb2bba1428f24cb7723ad42c0`, predecessor design SHA-256: `f376281ba6d8fc1a2644b15fce858feea282f416a89a9858fe77236626af6412`. The current owner contract describes: Validate explicit approved destination, scope and allowed egress profile before outbound delivery; use safe diagnostics and separate receipts.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 9 of 9 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `outbound.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `PlainHttp` (L15).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
outbound flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`outbound_transport_binding.rs.md`](outbound/outbound_transport_binding.rs.md) (SHA-256 `8a808a3b532a35ca10de50461ef3c71cb578528f1243d104a46e0bb63dfd61e9`).
- [`outbound_request_context.rs.md`](outbound/outbound_request_context.rs.md) (SHA-256 `5e4fe13033ed794e132daf34f5a739afc79356bcdbac9e7fcbec6c3edbd50833`).
- [`destination_validation.rs.md`](outbound/destination_validation.rs.md) (SHA-256 `899efd87b9f777ddc87caace6cb4bdcc8a8a35521107321a78ee0e8061b70b05`).
- [`transport_security_binding.rs.md`](outbound/transport_security_binding.rs.md) (SHA-256 `ead40163bd42b879d75d4ed3c8babbba773a01a63f26840ad1a46fdabc1ccb0d`).
- [`credential_binding.rs.md`](outbound/credential_binding.rs.md) (SHA-256 `f62c36bc3d7996cf3d72dbabd6865e61625300a4d59c1c3ca12b9bdf1ccfdf39`).
- [`deadline_binding.rs.md`](outbound/deadline_binding.rs.md) (SHA-256 `6db1cef57a788f41e478c76f557f6986bdfb1a7cb6121658af243806b18ac50a`).
- [`response_budget.rs.md`](outbound/response_budget.rs.md) (SHA-256 `a8e78ddf9f3dbe7c458381eb4cadf9f75f145ea6d46b9ca97a09b03d0ab5ce8f`).
- [`outbound_outcome.rs.md`](outbound/outbound_outcome.rs.md) (SHA-256 `1cbabbadaf36bb7468821c116fe7e16a00bf4b8e944782ef7d461db7b5308332`).
- [`legacy_sender.rs.md`](outbound/legacy_sender.rs.md) (SHA-256 `24c42042bc6bddc99d78fe683eee2d1508bd5741a82750a14d87caf84c67085b`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-1903 (NotRun).** Compare the pinned `PlainHttp` declaration at source line 15 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: No local test function was identified by the source inventory; trace existing consumers and test targets before cutover. No source migration, build, or runtime acceptance was performed.
