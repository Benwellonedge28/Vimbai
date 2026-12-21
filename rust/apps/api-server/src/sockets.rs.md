# sockets.rs design contract

**Contract:** TRUST8-014 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/sockets.rs). Pinned source sampled (ed5b4c2543f26fa603c02253ed58fbe86170e116). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Authorize each protected subscription and validate current actor route and scope before delivery.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

SocketSubscriptionRevoked stops release without changing owner results. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-014-A1

Policy changes after enqueue, queued payload withheld and original effect remains. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/apps/api-server/src/sockets.rs:90](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/src/sockets.rs#L90).

Observed source: Pinned source contains a relay function. That source identity does not prove owner event application.

Required boundary: Preserve supplied transport relay observation independently of consumer application/checkpoint, and no delivery inferred from registry or availability.

**File-specific proposed acceptance (NotRun):** Toy relay record R1 transport observation Present and consumer application Unknown, preserve distinct facts without contacting sockets or sending messages.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/apps/api-server/src/sockets.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/sockets.rs). Start at the pinned review anchor **fn socket**, line 24; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob ed5b4c2543f26fa603c02253ed58fbe86170e116): Connected handshake is transport acknowledgement.

Proposed readiness behavior: Revalidate channel membership/scope, prevent stale session release and distinguish connection, delivered frame and applied effect.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/src/sockets.rs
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

Keep versioned provider fields, stable IDs and exact types. A placeholder or transport envelope is not a durable owner receipt.

## Testing

Proposed acceptance IDs GW07, GW09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0459 · rust/apps/api-server/src/sockets.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/sockets.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/sockets.rs.md)

Source Git blob: ed5b4c2543f26fa603c02253ed58fbe86170e116. Companion SHA-256: 10fd1ce659bb319296e34825b2acdcddb3077bb6661754d094e087053add4d3c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [fn socket, L24](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/sockets.rs#L24)
- [fn hold, L28](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/sockets.rs#L28)
- [fn relay, L90](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/sockets.rs#L90)

Local test declarations located: 2; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


## Canonical future module surface reconciliation (NotRun)

The planned companion `rust/apps/api-server/src/sockets/mod.rs.md` is reconciled here, retaining the pinned active flat implementation only. The direct planned child descriptors are `websocket_endpoint.rs`, `connection_context.rs`, `upgrade_validation.rs`, `connection_authentication.rs`, `connection_authorization.rs`, `channels/mod.rs`, `messages/mod.rs`, `flow_control/mod.rs`, `lifecycle/mod.rs`. No new nested root is created. Preserve existing public interface and compatibility until separately qualified migration.

### Ownership

This file owns the sockets module surface contract for Api Server `sockets`. The planned target `src/sockets/mod.rs` appears in the [pinned master](../API-SERVER-DESIGN.md) at source line 3615.

### Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

### Invariants

Only registered scoped exchange, with no arbitrary external destinations or commands. Transfer completion and outbox acknowledgement are not owner application. Recheck access at resume and delivery. Expose only mapped local interfaces: `channels/`, `connection_authentication.rs`, `connection_authorization.rs`, `connection_context.rs`, `flow_control/`, `lifecycle/`, `messages/`, `upgrade_validation.rs`, `websocket_endpoint.rs`. Imports perform no work and confer no authority. Keep the [existing flat module](sockets.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
authorized peer, document and delivery projection
   ↓
sockets module surface
   ↓
staged exchange and independently qualified application
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

### Scalability

No semantic limit is imposed on eligible sockets module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

Synthetic socket catalogue inspection preserves nine direct descriptors, checkpoint Partial and current owner qualification Unknown. No qualified continuation, channel access, connection, content or transmission.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/apps/api-server/src/sockets.rs` to the master-planned future façade `rust/apps/api-server/src/sockets/mod.rs` (master `rust/apps/api-server/API-SERVER-DESIGN.md:3615`). The current flat module remains the single active implementation. Current source SHA-256: `abe2217d186b3966c7f13fe9d0cca7fc7bceb044ee9e013249cf4c253a1a2c65`, predecessor design SHA-256: `b1e14790cbb865ac14e89e0ef8ed3df2b7afee8cb779f74f915a941a822b7dd1`. The current owner contract describes: Authorize each protected subscription and validate current actor route and scope before delivery.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 5 of 5 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `sockets.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `socket` (L24).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
sockets flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`websocket_endpoint.rs.md`](sockets/websocket_endpoint.rs.md) (SHA-256 `ffcf308b08bf1a1b7b498be2e25a3c45a5999fb4ed822a2d5ed3c33d7aab299d`).
- [`connection_context.rs.md`](sockets/connection_context.rs.md) (SHA-256 `e91e3ce65cf1374ca4c74769c083e57de4085ee0e0fa70c04f65a074c249534f`).
- [`upgrade_validation.rs.md`](sockets/upgrade_validation.rs.md) (SHA-256 `57e9c20b1c21b66e9d0090bffa95e6364f06fd258650d56a1ea03832ecc4a808`).
- [`connection_authentication.rs.md`](sockets/connection_authentication.rs.md) (SHA-256 `448656bc896fa42fbfaee45c70a6b1bcd66e40e52d10b7fc83a88e52e94af41e`).
- [`connection_authorization.rs.md`](sockets/connection_authorization.rs.md) (SHA-256 `2f956acdd39ee56812700ad8398d543d5ac321554f4b6308a8142e7fcdf64a6e`).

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

**Proposed EXT142-FACADE-1905 (NotRun).** Compare the pinned `socket` declaration at source line 24 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_client_message_is_carried_in_the_shape_the_shipped_service_sent`, `a_message_is_carried_to_every_socket_on_the_channel_and_no_other` No source migration, build, or runtime acceptance was performed.
