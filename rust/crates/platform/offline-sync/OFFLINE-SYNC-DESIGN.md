**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — COMPREHENSIVE OFFLINE-SYNC DESIGN

Target: `rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md` Package: `vimbai_service_offline_sync` Architectural layer: Platform Target design readiness: D4 Implementation strategy: Expand the existing implementation, preserve safe compatibility and consolidate overlapping responsibilities.

### 1\. Purpose

Vimbai Offline Sync shall provide secure, durable, deterministic, resource-aware and independently verifiable synchronisation and replication between authorised devices, Books, organisations and independently operated Vimbai installations.

Vimbai shall remain usable without continuous internet connectivity or dependence on central Vimbai infrastructure.

The crate shall support disconnected mobile devices, local networks, removable storage, self-hosted installations, cloud infrastructure and federated deployments.

Its responsibility shall be synchronisation and replication—not authoritative financial recording, accounting calculations, Book lifecycle management, authentication, security policy evaluation or physical database management.

The existing implementation shall be strengthened rather than replaced with an independent V2 synchronisation engine.

### 2\. Repository verification

The existing source has been rechecked against the preceding repository inspection.

Verified commit:

```text
d206a3251edeb5e0460f21a07d87b6a4b502f9c6
```

[Actual Vimbai offline-sync crate](https://github.com/Benwellonedge28/Vimbai/tree/d206a3251edeb5e0460f21a07d87b6a4b502f9c6/rust/crates/platform/offline-sync)

### 2.1 Existing structure

```text
rust/crates/platform/offline-sync/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── conflict.rs
    └── sync.rs
```

| File            | Size         | Responsibility                                                     |
| --------------- | ------------ | ------------------------------------------------------------------ |
| Cargo.toml      | 402 bytes    | Package and dependencies                                           |
| src/lib.rs      | 460 bytes    | Crate entry point                                                  |
| src/conflict.rs | 13,050 bytes | Conflict detection and record versions                             |
| src/sync.rs     | 55,576 bytes | Book management, membership, devices and encrypted synchronisation |
| Total           | 69,488 bytes |                                                                    |

### 2.2 Existing manifest

```toml
[package]
name = "vimbai_service_offline_sync"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Book sync: the shared Books a person belongs to, their members, devices and encrypted entries."

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

### 2.3 Existing crate entry point

```rust
#![forbid(unsafe_code)]

pub mod conflict;
pub mod sync;
```

The prohibition against unsafe Rust shall remain.

### 2.4 Existing persistent records

```text
SyncBook
OWNS_SYNC_BOOK

SyncMembership
OWNS_SYNC_MEMBERSHIP

SyncDevice
OWNS_SYNC_DEVICE

SyncEntry
OWNS_SYNC_ENTRY

SyncMetadata
OWNS_SYNC_METADATA

SyncAudit
OWNS_SYNC_AUDIT

SyncRecordVersion
OWNS_SYNC_RECORD_VERSION
```

Existing record identities shall be preserved through controlled migration. No incompatible replacement shall be introduced without reconciliation of existing data and consumers.

### 3\. Actual existing public interfaces

### 3.1 `src/sync.rs`

| Interface          | Existing responsibility              |
| ------------------ | ------------------------------------ |
| book_of()          | Retrieve Book record                 |
| membership_for()   | Retrieve membership                  |
| member_of()        | Validate active membership and roles |
| create_book()      | Create Book and owner                |
| list_books()       | List accessible Books                |
| get_book()         | Retrieve Book                        |
| update_book()      | Rename or refile Book                |
| invite_member()    | Invite member with wrapped key       |
| wrapped_key_of()   | Retrieve recipient's wrapped key     |
| book_members()     | List Book members                    |
| update_member()    | Change role or membership status     |
| delete_book()      | Delete an eligible empty Book        |
| leave_book()       | Revoke own membership                |
| accept_invite()    | Accept membership invitation         |
| register_device()  | Register synchronisation device      |
| push_entries()     | Push encrypted operations            |
| pull_entries()     | Retrieve encrypted operations        |
| upsert_metadata()  | Replace encrypted metadata           |
| pull_metadata()    | Retrieve metadata                    |
| audit_log()        | Retrieve Book activity               |
| membership_check() | Gateway membership check             |
| default_book()     | Get or provision Personal Book       |
| list_devices()     | List registered devices              |
| is_shared()        | Determine whether Book is shared     |
| carries_key()      | Check wrapped-key flag               |

### 3.2 `src/conflict.rs`

| Interface          | Existing responsibility               |
| ------------------ | ------------------------------------- |
| family_of()        | Derive record family from key         |
| may_lose_updates() | Determine last-write-wins eligibility |
| Claim::parse()     | Parse client record-version claim     |
| held()             | Retrieve current record version       |
| plan()             | Prepare batch conflict decisions      |
| advance()          | Update record version                 |
| Plan::refusal()    | Return conflict refusal               |
| Conflict::reason() | Describe conflicting versions         |

Existing compatible interfaces shall remain available during migration.

### 4\. Critical findings from the actual source

The additional source inspection reveals several correctness and security issues beyond those identified in the preceding assessment.

These are source-level findings. Their exposure through deployed gateways and database implementations still requires verification.

| ID          | Finding                                                              | Required correction                                           |
| ----------- | -------------------------------------------------------------------- | ------------------------------------------------------------- |
| OS-FIND-001 | Empty pushes return the Book sequence before membership validation   | Authorise every request, including empty batches              |
| OS-FIND-002 | Duplicate entry IDs are skipped without comparing payloads           | Bind operation identity to immutable content                  |
| OS-FIND-003 | Push processing performs multiple separate persistence operations    | Establish verified transactional boundaries                   |
| OS-FIND-004 | Book sequence uses read-increment-update processing                  | Atomic sequence allocation and concurrency control            |
| OS-FIND-005 | Conflict planner uses the first matching in-batch version            | Maintain the latest planned version per record                |
| OS-FIND-006 | Record-version arithmetic uses unchecked addition                    | Checked exact integer arithmetic                              |
| OS-FIND-007 | Version parsing converts generic numeric values to integers          | Strict integer validation                                     |
| OS-FIND-008 | Client record declarations are optional                              | Require authoritative operation classification                |
| OS-FIND-009 | Last-write-wins eligibility depends on client-named record families  | Use authoritative domain conflict contracts                   |
| OS-FIND-010 | Metadata writes replace existing values without comparing timestamps | Revision-aware metadata reconciliation                        |
| OS-FIND-011 | Metadata retrieval uses timestamp-only progress                      | Stable revision-based cursors                                 |
| OS-FIND-012 | General metadata operations can address wrapped-key namespaces       | Separate protected key-envelope operations                    |
| OS-FIND-013 | Membership update accepts recognised roles including owner           | Enforce explicit ownership-transfer authority                 |
| OS-FIND-014 | Device registration is primarily a record association                | Bind authenticated device identity and security evidence      |
| OS-FIND-015 | Push and pull load Book-wide entry collections                       | Indexed incremental processing                                |
| OS-FIND-016 | Listing limits are clamped to 1,000                                  | Configurable resource-aware pagination                        |
| OS-FIND-017 | book_seq() converts lookup errors to zero                            | Preserve missing-record and persistence failures              |
| OS-FIND-018 | Push updates device high-water mark to Book sequence                 | Separate uploaded, received, verified and applied progress    |
| OS-FIND-019 | Book metadata includes readable name, description and folder         | Reconcile with encrypted Book privacy requirements            |
| OS-FIND-020 | Book deletion performs multiple record deletions                     | Authoritative lifecycle and recoverable deletion coordination |
| OS-FIND-021 | Default Book provisioning uses lookup followed by creation           | Atomic or idempotent provisioning                             |
| OS-FIND-022 | is_shared() counts membership rows without filtering status          | Use authoritative active membership semantics                 |

### 4.1 Critical conflict-planning defect

The current conflict planner uses:

```rust
picture.iter().find(|(key, _, _)| key == &claim.key)
```

It then appends new versions to the same collection.

For three consecutive operations against one record:

```text
Operation A: version 0 → 1
Operation B: version 1 → 2
Operation C: version 2 → 3
```

The third operation may encounter version 1 from the first matching entry rather than the latest planned version 2.

The existing test covers two consecutive operations, but the planner requires stronger multi-operation verification.

The correction shall use an authoritative current-version map or equivalent indexed structure.

### 4.2 Atomicity concern

The existing push implementation performs:

```text
Create encrypted entry
Advance record version
Update Book sequence
Update device high-water mark
Append audit record
```

The function does not visibly establish one transaction around these operations.

Prevalidating a batch before writing is not equivalent to transactional atomicity.

If the persistence adapter does not provide an enclosing transaction, an interruption between these operations could leave partially applied synchronisation state.

### 4.3 Protected metadata concern

The same metadata storage mechanism currently handles ordinary metadata and wrapped Book keys.

The general metadata update accepts a nonempty key supplied by a writer, while key-envelope records use names such as:

```text
_wrapped_book_key
_wrapped_key:{user_id}
```

These namespaces require explicit protection.

Ordinary metadata writers must not be able to replace another recipient's key envelope through the general metadata interface.

### 4.4 Actual metadata semantics

Although the existing documentation describes client-timestamp-based last-write-wins, `store_metadata()` replaces the existing value without comparing the old and new timestamps.

Consequently, a delayed older update may replace a newer value.

The expanded implementation must distinguish arrival order, physical time, causal order and authoritative revision.

### 5\. Architectural ownership and non-duplication

The expanded offline-sync crate shall have precisely defined responsibility boundaries.

An important dependency has been confirmed in the actual repository:

```rust
// platform/tenancy/src/access.rs

use vimbai_service_offline_sync::sync;
```

Tenancy currently consumes Book and membership functionality from offline-sync.

Therefore, simply introducing a dependency from offline-sync back to tenancy would risk creating a circular dependency.

Book ownership extraction, tenancy integration and synchronisation authority must be reconciled together.

### 5.1 Authoritative ownership

| Component                    | Authoritative responsibility                                                |
| ---------------------------- | --------------------------------------------------------------------------- |
| platform/offline-sync        | Synchronisation, replication, checkpoints and convergence                   |
| platform/books               | Proposed Book definitions, provisioning, lifecycle and encrypted containers |
| platform/tenancy             | Organisations, institutional boundaries and membership                      |
| platform/identity            | Authentication and authenticated device identities                          |
| platform/access-control/rbac | Role-based permissions                                                      |
| platform/access-control/abac | Attribute-based permissions                                                 |
| domains/security             | Security policies, cryptography, trust, protection and security evidence    |
| domains/accounting           | Accounting interpretation and processing                                    |
| kernel/ledger-core           | Authoritative ledger invariants and financial recording                     |
| kernel/ledger-services       | Ledger service and read operations                                          |
| platform/documents           | Document lifecycle and representation                                       |
| platform/events              | Authoritative event publication                                             |
| platform/webhooks            | External event delivery                                                     |
| platform/notifications       | Human-facing notifications                                                  |
| platform/alerts              | Alert semantics                                                             |
| platform/cache               | Derived cached information                                                  |
| platform/admin               | Administrative operations                                                   |
| platform/integrations        | External system connectivity                                                |
| domains/workflow             | Business workflow semantics                                                 |
| domains/automation           | Automated business operations                                               |
| domains/compliance           | Regulatory obligations                                                      |
| domains/audit                | Audit assessment and assurance                                              |
| domains/data                 | Applicable domain data management                                           |
| adapters/database            | Physical persistence and transactions                                       |
| adapters/wire                | Applicable wire representations                                             |
| adapters/gateway             | External API interfaces                                                     |
| application                  | Cross-component orchestration                                               |
| common                       | Shared foundational primitives                                              |
| apps/local-runtime           | On-device execution                                                         |
| apps/sync-server             | Synchronisation server execution                                            |
| apps/worker                  | Background execution                                                        |

### 5.2 Existing functionality requiring ownership extraction

| Existing offline-sync functionality  | Target owner                                           |
| ------------------------------------ | ------------------------------------------------------ |
| Book creation                        | Books                                                  |
| Book type definitions                | Books                                                  |
| Default Book provisioning            | Books                                                  |
| Book naming and configuration        | Books                                                  |
| Book deletion eligibility            | Books with authoritative domain checks                 |
| Book membership                      | Tenancy and applicable Book contracts                  |
| Member invitations                   | Tenancy                                                |
| Membership acceptance                | Tenancy                                                |
| Role assignment                      | Access-control and tenancy                             |
| Ownership transfer                   | Books and tenancy                                      |
| Wrapped-key generation               | Security                                               |
| Wrapped-key storage and distribution | Approved security and Book key-envelope infrastructure |
| Device authentication                | Platform identity                                      |
| Device trust                         | Security                                               |
| Replica registration                 | Offline-sync                                           |
| Device replication progress          | Offline-sync                                           |
| Encrypted operation exchange         | Offline-sync                                           |
| Conflict detection                   | Offline-sync                                           |
| Domain conflict resolution           | Authoritative domain                                   |
| Replication evidence                 | Offline-sync                                           |
| Audit assessment                     | Audit                                                  |

Extraction shall preserve existing records and compatibility interfaces until their consumers have migrated.

No second authoritative copy of a Book, membership, role or financial transaction shall be introduced.

### 6\. Overall architecture

Local replica A

Offline operations

Local replica B

Independent operations

### Offline Sync

Authenticated replication sessions

Operation exchange and deduplication

Causal ordering and dependency validation

Conflict detection and reconciliation

Integrity verification and checkpoints

Application orchestration

Authoritative validation and execution

Ledger-coreFinancial truth

Domain cratesBusiness semantics

SecurityProtection and authority

DatabaseDurable persistence

The synchronisation layer shall transport and reconcile authoritative information without replacing the components responsible for its meaning.

### 7\. Complete proposed directory structure

```text
rust/crates/platform/offline-sync/
│
├── AGENTS.md
├── Cargo.toml
├── README.md
├── OFFLINE-SYNC-DESIGN.md
├── OFFLINE-SYNC-CONTRACT.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── sync.rs
│   ├── conflict.rs
│   │
│   ├── foundation/
│   ├── contracts/
│   ├── protocol/
│   ├── replicas/
│   ├── devices/
│   ├── sessions/
│   ├── capabilities/
│   ├── topology/
│   ├── operations/
│   ├── change_tracking/
│   ├── change_sets/
│   ├── journals/
│   ├── replication/
│   ├── push/
│   ├── pull/
│   ├── checkpoints/
│   ├── cursors/
│   ├── sequencing/
│   ├── causality/
│   ├── ordering/
│   ├── dependencies/
│   ├── versioning/
│   ├── conflict_detection/
│   ├── conflict_resolution/
│   ├── merge/
│   ├── reconciliation/
│   ├── convergence/
│   ├── anti_entropy/
│   ├── integrity/
│   ├── verification/
│   ├── idempotency/
│   ├── selective_sync/
│   ├── partial_replication/
│   ├── snapshots/
│   ├── delta/
│   ├── streaming/
│   ├── chunking/
│   ├── compression/
│   ├── transfer/
│   ├── transport/
│   ├── peer_to_peer/
│   ├── federation/
│   ├── scheduling/
│   ├── retry/
│   ├── backpressure/
│   ├── concurrency/
│   ├── persistence/
│   ├── encryption_binding/
│   ├── authority_binding/
│   ├── revocation/
│   ├── recovery/
│   ├── retention/
│   ├── resources/
│   ├── observability/
│   ├── configuration/
│   ├── integration/
│   ├── migration/
│   ├── compatibility/
│   ├── diagnostics/
│   └── errors/
│
├── catalog/
│   ├── replication_profiles/
│   ├── consistency_profiles/
│   ├── conflict_profiles/
│   ├── transport_profiles/
│   ├── protocol_profiles/
│   └── migrations/
│
├── contracts/
│   ├── schemas/
│   ├── state_machines/
│   ├── requirements/
│   └── compatibility/
│
├── specifications/
├── docs/
├── tests/
├── benches/
├── fixtures/
└── examples/
```

This is the proposed logical structure. Every module must have a distinct responsibility. Modules with overlapping functionality shall be consolidated before implementation.

### 8\. Existing source expansion

### 8.1 `src/lib.rs`

The crate entry point shall define supported public interfaces, module visibility and compatibility exports.

```rust
#![forbid(unsafe_code)]
```

Unchecked persistence operations, unrestricted replication interfaces and unauthorised key-envelope operations must not become public execution paths.

### 8.2 `src/sync.rs`

The existing file shall become a compatibility facade while its synchronisation functionality is progressively extracted.

| Existing functionality         | Target module                                   |
| ------------------------------ | ----------------------------------------------- |
| Device registration            | replicas/, devices/                             |
| Push entries                   | push/                                           |
| Pull entries                   | pull/                                           |
| Metadata replication           | operations/, versioning/                        |
| Device progress                | checkpoints/                                    |
| Book sequence                  | sequencing/                                     |
| Duplicate detection            | idempotency/                                    |
| Synchronisation audit          | observability/, authoritative evidence bindings |
| Book and membership operations | Compatibility bindings to authoritative owners  |

### 8.3 `src/conflict.rs`

The existing conflict implementation shall be strengthened immediately and subsequently reorganised.

| Existing functionality | Target module                             |
| ---------------------- | ----------------------------------------- |
| Claim                  | versioning/                               |
| Plan                   | conflict_detection/                       |
| Accepted               | conflict_resolution/                      |
| Conflict               | conflict_detection/                       |
| plan()                 | conflict_detection/planning/              |
| advance()              | Transactional version persistence         |
| may_lose_updates()     | Authoritative conflict-profile resolution |

The existing tests shall be preserved where they represent valid behaviour and revised where they encode unsafe assumptions.

### 9\. Foundation

```text
src/foundation/
├── mod.rs
├── replica_reference.rs
├── operation_reference.rs
├── stream_reference.rs
├── session_reference.rs
├── checkpoint_reference.rs
├── transfer_reference.rs
├── conflict_reference.rs
├── generation.rs
├── epoch.rs
├── revision.rs
├── sequence.rs
├── validity.rs
├── invariants.rs
└── validation.rs
```

| File                    | Responsibility                             |
| ----------------------- | ------------------------------------------ |
| replica_reference.rs    | Stable replica identity                    |
| operation_reference.rs  | Stable synchronised operation identity     |
| stream_reference.rs     | Replication stream identity                |
| session_reference.rs    | Synchronisation session identity           |
| checkpoint_reference.rs | Verified progress reference                |
| transfer_reference.rs   | Resumable transfer identity                |
| conflict_reference.rs   | Traceable conflict identity                |
| generation.rs           | Replica generation semantics               |
| epoch.rs                | Authority and replication epoch semantics  |
| revision.rs             | Exact revision representation              |
| sequence.rs             | Checked stream sequence representation     |
| validity.rs             | Applicable validity intervals              |
| invariants.rs           | Fundamental synchronisation guarantees     |
| validation.rs           | Shared synchronisation-specific validation |

Common identifiers, timestamps, hashes and numerical primitives shall reuse existing authoritative common infrastructure.

### 10\. Internal contracts

```text
src/contracts/
├── mod.rs
├── replica_contract.rs
├── session_contract.rs
├── operation_contract.rs
├── replication_contract.rs
├── push_contract.rs
├── pull_contract.rs
├── checkpoint_contract.rs
├── causality_contract.rs
├── conflict_contract.rs
├── merge_contract.rs
├── domain_application_contract.rs
├── persistence_contract.rs
├── transport_contract.rs
├── authority_contract.rs
├── integrity_contract.rs
├── recovery_contract.rs
└── compatibility_contract.rs
```

Contracts shall define typed inputs, outputs, preconditions, postconditions, invariants, error semantics and required guarantees.

Repository-wide published contracts must remain authoritative. Internal Rust contracts must not become independently maintained copies of existing wire schemas.

### 11\. Synchronisation protocol

```text
src/protocol/
├── mod.rs
├── protocol_version.rs
├── protocol_profile.rs
├── protocol_message.rs
├── protocol_state.rs
├── protocol_error.rs
│
├── negotiation/
│   ├── mod.rs
│   ├── version_negotiation.rs
│   ├── capability_negotiation.rs
│   ├── profile_negotiation.rs
│   ├── compatibility_validation.rs
│   └── negotiation_result.rs
│
├── messages/
│   ├── mod.rs
│   ├── handshake.rs
│   ├── inventory.rs
│   ├── operation_batch.rs
│   ├── missing_operations.rs
│   ├── acknowledgement.rs
│   ├── checkpoint_exchange.rs
│   ├── conflict_report.rs
│   ├── resume_request.rs
│   └── termination.rs
│
└── validation/
    ├── mod.rs
    ├── message_validation.rs
    ├── state_validation.rs
    ├── version_validation.rs
    └── authority_validation.rs
```

The protocol shall be transport-independent and versioned.

A compatible replica shall be able to negotiate supported protocol versions, resource capabilities, replication scopes and applicable integrity requirements.

Unknown mandatory capabilities shall cause explicit incompatibility rather than silent security downgrade.

### 12\. Replica infrastructure

```text
src/replicas/
├── mod.rs
├── replica.rs
├── replica_descriptor.rs
├── replica_registry.rs
├── replica_status.rs
├── replica_generation.rs
├── replica_scope.rs
│
├── registration/
│   ├── mod.rs
│   ├── registration_request.rs
│   ├── registration_validation.rs
│   └── registration_result.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── activate.rs
│   ├── suspend.rs
│   ├── reactivate.rs
│   ├── revoke.rs
│   ├── retire.rs
│   └── replace.rs
│
└── queries/
    ├── mod.rs
    ├── replica_lookup.rs
    ├── replica_listing.rs
    └── replica_history.rs
```

A replica represents an independently maintained copy of an authorised replication scope.

A physical device may contain multiple replicas. A replica may also exist within a server, virtual machine or independently operated installation.

### 12.1 Replica data model

| Field                  | Meaning                               |
| ---------------------- | ------------------------------------- |
| Replica ID             | Stable identity                       |
| Device reference       | Authenticated device where applicable |
| Installation reference | Operating deployment                  |
| Book reference         | Authoritative Book                    |
| Replication scope      | Permitted records                     |
| Generation             | Current replica incarnation           |
| Authority epoch        | Applicable authorisation generation   |
| Status                 | Current lifecycle state               |
| Checkpoint reference   | Verified progress                     |
| Protocol profile       | Supported synchronisation behaviour   |
| Creation evidence      | Authoritative registration provenance |

A restored device shall not silently reuse an obsolete replica generation.

### 13\. Device bindings

```text
src/devices/
├── mod.rs
├── device_reference.rs
├── authenticated_device_binding.rs
├── device_replica_binding.rs
├── device_capability_binding.rs
├── device_authority_binding.rs
├── device_revocation_binding.rs
├── device_replacement.rs
└── device_validation.rs
```

Offline-sync shall own device-to-replica associations, not general device authentication.

Device credentials and authenticated identities shall come from platform identity. Device trust decisions shall come from security.

A client-supplied device ID alone shall not prove possession or authority.

### 14\. Synchronisation sessions

```text
src/sessions/
├── mod.rs
├── sync_session.rs
├── session_descriptor.rs
├── session_status.rs
├── session_context.rs
│
├── establishment/
│   ├── mod.rs
│   ├── session_request.rs
│   ├── handshake_validation.rs
│   ├── replica_binding.rs
│   └── session_creation.rs
│
├── execution/
│   ├── mod.rs
│   ├── session_progress.rs
│   ├── session_validation.rs
│   └── session_checkpoint.rs
│
└── lifecycle/
    ├── mod.rs
    ├── suspend.rs
    ├── resume.rs
    ├── expire.rs
    ├── terminate.rs
    └── revoke.rs
```

A synchronisation session shall be distinct from a user authentication session.

It shall bind authenticated participants, authorised replication scope, negotiated protocol, resource budgets and progress.

### 15\. Capability negotiation

```text
src/capabilities/
├── mod.rs
├── replica_capabilities.rs
├── protocol_capabilities.rs
├── transport_capabilities.rs
├── resource_capabilities.rs
├── capability_negotiation.rs
├── required_capabilities.rs
└── capability_validation.rs
```

Capabilities may include supported protocol versions, streaming, compression, partial replication, checkpoint proofs, batch processing and available resource budgets.

Negotiated capabilities must never grant additional permissions.

### 16\. Replication topology

```text
src/topology/
├── mod.rs
├── topology_descriptor.rs
├── replica_relationship.rs
├── replication_route.rs
├── topology_validation.rs
│
├── profiles/
│   ├── mod.rs
│   ├── standalone.rs
│   ├── hub_and_spoke.rs
│   ├── peer_to_peer.rs
│   ├── multi_hub.rs
│   └── federated.rs
│
└── coordination/
    ├── mod.rs
    ├── authority_binding.rs
    ├── route_selection.rs
    ├── topology_change.rs
    └── loop_prevention.rs
```

Hub-and-spoke

Authorised central replication hub

Peer-to-peer

Direct authorised replica exchange

Federated

Independent institutional boundaries

Removable storage

Encrypted asynchronous package transfer

Topology selection shall not alter authoritative domain invariants.

### 17\. Synchronised operations

```text
src/operations/
├── mod.rs
├── operation.rs
├── operation_descriptor.rs
├── operation_identity.rs
├── operation_kind.rs
├── operation_status.rs
├── operation_envelope.rs
├── operation_provenance.rs
│
├── classification/
│   ├── mod.rs
│   ├── resource_type_binding.rs
│   ├── operation_type_binding.rs
│   ├── domain_contract_binding.rs
│   └── classification_validation.rs
│
├── validation/
│   ├── mod.rs
│   ├── envelope_validation.rs
│   ├── identity_validation.rs
│   ├── dependency_validation.rs
│   ├── authority_validation.rs
│   └── payload_binding_validation.rs
│
└── application/
    ├── mod.rs
    ├── application_request.rs
    ├── application_plan.rs
    ├── domain_application_binding.rs
    ├── application_result.rs
    └── application_evidence.rs
```

### 17.1 Proposed operation envelope

```json
{
  "protocol_version": "1.0",
  "operation_id": "op_example",
  "replica_id": "replica_example",
  "replica_generation": "1",
  "stream_id": "stream_example",
  "origin_sequence": "42",
  "authority_epoch": "3",
  "dependencies": [],
  "payload_digest": "digest_example",
  "encrypted_payload": "ciphertext_example"
}
```

This is illustrative, not an existing wire contract.

The final representation shall be reconciled with the authoritative wire and security specifications.

### 17.2 Operation acceptance levels

| State              | Meaning                                              |
| ------------------ | ---------------------------------------------------- |
| Received           | Bytes arrived                                        |
| Integrity verified | Applicable integrity checks passed                   |
| Durably stored     | Operation survived the required persistence boundary |
| Authorised         | Applicable authority was validated                   |
| Domain validated   | Authoritative domain accepted its meaning            |
| Applied            | Required local state transition committed            |
| Reconciled         | Applicable cross-replica consistency established     |
| Quarantined        | Operation cannot safely proceed                      |
| Rejected           | Operation was explicitly refused                     |

A ciphertext relay may be able to establish only some of these states.

It must never claim that encrypted financial information is valid merely because it was successfully stored.

### 18\. Change tracking

```text
src/change_tracking/
├── mod.rs
├── change_descriptor.rs
├── change_reference.rs
├── change_source_binding.rs
├── committed_change_binding.rs
├── change_capture_contract.rs
├── change_capture_checkpoint.rs
├── change_visibility.rs
└── change_validation.rs
```

Change capture shall observe authoritative committed operations or explicitly classified provisional operations.

Database-specific change capture remains within the database adapter.

Offline-sync must not independently modify business records to manufacture synchronisation changes.

### 19\. Change sets

```text
src/change_sets/
├── mod.rs
├── change_set.rs
├── change_set_descriptor.rs
├── change_set_manifest.rs
├── change_set_builder.rs
├── change_set_validation.rs
│
├── grouping/
│   ├── mod.rs
│   ├── atomic_group.rs
│   ├── dependency_group.rs
│   ├── resource_group.rs
│   └── grouping_validation.rs
│
└── application/
    ├── mod.rs
    ├── change_set_plan.rs
    ├── change_set_application.rs
    └── change_set_result.rs
```

Operations belonging to an authoritative atomic business transaction must retain their grouping semantics during replication.

A transfer batch is not automatically equivalent to a financial transaction.

### 20\. Synchronisation journals

```text
src/journals/
├── mod.rs
├── replication_journal.rs
├── journal_entry.rs
├── journal_cursor.rs
├── journal_checkpoint.rs
│
├── outbound/
│   ├── mod.rs
│   ├── outbound_operation.rs
│   ├── outbound_queue.rs
│   └── outbound_progress.rs
│
├── inbound/
│   ├── mod.rs
│   ├── inbound_operation.rs
│   ├── inbound_staging.rs
│   └── inbound_progress.rs
│
└── maintenance/
    ├── mod.rs
    ├── journal_reconciliation.rs
    ├── compaction_requirements.rs
    └── retention_binding.rs
```

These are replication journals, not accounting journals.

They shall preserve operation identities, transfer status and recoverable application progress.

They must not duplicate the financial ledger.

### 21\. Replication engine

```text
src/replication/
├── mod.rs
├── replication_context.rs
├── replication_plan.rs
├── replication_result.rs
├── replication_policy.rs
│
├── planning/
│   ├── mod.rs
│   ├── replica_inventory.rs
│   ├── missing_operation_plan.rs
│   ├── dependency_plan.rs
│   └── transfer_plan.rs
│
├── execution/
│   ├── mod.rs
│   ├── replication_execution.rs
│   ├── inbound_processing.rs
│   ├── outbound_processing.rs
│   └── application_coordination.rs
│
└── completion/
    ├── mod.rs
    ├── replication_completion.rs
    ├── acknowledgement_binding.rs
    └── checkpoint_commit.rs
```

The replication engine shall coordinate synchronisation-specific operations.

Cross-domain business execution shall remain in application orchestration and authoritative domain owners.

### 22\. Push infrastructure

```text
src/push/
├── mod.rs
├── push_request.rs
├── push_response.rs
├── push_context.rs
├── push_result.rs
│
├── preparation/
│   ├── mod.rs
│   ├── batch_preparation.rs
│   ├── operation_selection.rs
│   └── dependency_selection.rs
│
├── validation/
│   ├── mod.rs
│   ├── scope_validation.rs
│   ├── replica_validation.rs
│   ├── batch_validation.rs
│   └── duplicate_validation.rs
│
└── acceptance/
    ├── mod.rs
    ├── acceptance_plan.rs
    ├── durable_acceptance.rs
    ├── acceptance_transaction.rs
    └── acceptance_acknowledgement.rs
```

Every push request, including an empty batch, must be authorised.

The response shall distinguish accepted, already stored, conflicting, rejected and deferred operations.

Repeated operation IDs with different immutable content must not be treated as harmless duplicates.

### 23\. Pull infrastructure

```text
src/pull/
├── mod.rs
├── pull_request.rs
├── pull_response.rs
├── pull_context.rs
├── pull_result.rs
│
├── selection/
│   ├── mod.rs
│   ├── stream_selection.rs
│   ├── checkpoint_selection.rs
│   ├── operation_selection.rs
│   └── authorised_projection.rs
│
├── pagination/
│   ├── mod.rs
│   ├── page_request.rs
│   ├── page_cursor.rs
│   ├── page_boundary.rs
│   └── continuation.rs
│
└── acknowledgement/
    ├── mod.rs
    ├── receipt_acknowledgement.rs
    ├── durable_acknowledgement.rs
    └── application_acknowledgement.rs
```

Pulling a page must not advance the applied checkpoint before the receiving replica durably applies the required operations.

A server reporting its latest sequence does not establish that a client has received every intervening operation.

### 24\. Checkpoints

```text
src/checkpoints/
├── mod.rs
├── checkpoint.rs
├── checkpoint_descriptor.rs
├── checkpoint_registry.rs
├── checkpoint_generation.rs
├── checkpoint_integrity.rs
│
├── progress/
│   ├── mod.rs
│   ├── uploaded_checkpoint.rs
│   ├── received_checkpoint.rs
│   ├── verified_checkpoint.rs
│   ├── applied_checkpoint.rs
│   └── reconciled_checkpoint.rs
│
├── exchange/
│   ├── mod.rs
│   ├── checkpoint_offer.rs
│   ├── checkpoint_comparison.rs
│   └── checkpoint_validation.rs
│
└── recovery/
    ├── mod.rs
    ├── checkpoint_restore.rs
    ├── checkpoint_regression.rs
    └── checkpoint_reconciliation.rs
```

A checkpoint shall bind its Book, stream, replica generation, authority epoch, progress position and applicable integrity evidence.

Checkpoint progression must be monotonic within its valid generation.

Restoration shall establish an explicit new generation or verified recovery relationship rather than silently rewinding authoritative progress.

### 25\. Cursors

```text
src/cursors/
├── mod.rs
├── replication_cursor.rs
├── cursor_scope.rs
├── cursor_position.rs
├── cursor_generation.rs
├── cursor_validation.rs
├── cursor_continuation.rs
└── cursor_expiration.rs
```

Cursors shall support deterministic pagination and incremental retrieval.

Timestamp-only cursors are insufficient because multiple changes may share a timestamp or arrive out of chronological order.

### 26\. Sequencing

```text
src/sequencing/
├── mod.rs
├── sequence_number.rs
├── sequence_scope.rs
├── sequence_allocator_contract.rs
├── sequence_validation.rs
├── sequence_gap.rs
├── sequence_range.rs
├── sequence_checkpoint.rs
└── sequence_reconciliation.rs
```

The existing Book sequence shall be preserved where applicable.

Sequence allocation must be atomic within its authoritative stream.

A single global sequence shall not be required across independent organisations and installations.

All sequence arithmetic shall be exact and checked.

### 27\. Causal ordering

```text
src/causality/
├── mod.rs
├── causal_context.rs
├── causal_relationship.rs
├── causal_dependency.rs
├── causal_frontier.rs
│
├── clocks/
│   ├── mod.rs
│   ├── logical_clock.rs
│   ├── hybrid_clock.rs
│   ├── version_vector.rs
│   └── clock_validation.rs
│
├── comparison/
│   ├── mod.rs
│   ├── happens_before.rs
│   ├── concurrent_operations.rs
│   ├── causal_comparison.rs
│   └── causal_result.rs
│
└── maintenance/
    ├── mod.rs
    ├── causal_compaction.rs
    ├── replica_retirement.rs
    └── causal_reconciliation.rs
```

These are candidate mechanisms. The final protocol shall select a coherent causal representation rather than implement every clock algorithm unnecessarily.

### 27.1 Concurrent operations

B and C independently follow A. D cannot be applied until its required dependencies are available.

Physical timestamps shall not be the sole basis for determining causality.

### 28\. Ordering and dependencies

```text
src/ordering/
├── mod.rs
├── ordering_scope.rs
├── ordering_policy.rs
├── ordered_stream.rs
├── operation_order.rs
├── deterministic_tiebreaker.rs
├── blocked_operation.rs
└── ordering_validation.rs

src/dependencies/
├── mod.rs
├── operation_dependency.rs
├── dependency_graph.rs
├── dependency_resolution.rs
├── missing_dependency.rs
├── dependency_cycle.rs
├── dependency_request.rs
└── dependency_validation.rs
```

Missing dependencies shall cause deferral or explicit refusal according to the applicable contract.

The system shall detect malformed dependency cycles and prevent unbounded dependency expansion.

Ordering rules must not invent a new financial posting order that contradicts authoritative ledger history.

### 29\. Record versioning

```text
src/versioning/
├── mod.rs
├── record_reference.rs
├── record_revision.rs
├── revision_claim.rs
├── revision_state.rs
├── revision_comparison.rs
│
├── planning/
│   ├── mod.rs
│   ├── current_revision_map.rs
│   ├── revision_plan.rs
│   └── revision_validation.rs
│
└── persistence/
    ├── mod.rs
    ├── revision_repository_contract.rs
    ├── expected_revision.rs
    └── revision_commit.rs
```

The existing `SyncRecordVersion` record shall be migrated into a precise versioning contract.

The implementation must reject malformed, negative, fractional and overflowing revision values.

A client declaration is not sufficient authority to change a protected record.

### 30\. Conflict detection

```text
src/conflict_detection/
├── mod.rs
├── conflict.rs
├── conflict_kind.rs
├── conflict_context.rs
├── conflict_evidence.rs
│
├── detection/
│   ├── mod.rs
│   ├── revision_conflict.rs
│   ├── concurrent_change.rs
│   ├── identity_collision.rs
│   ├── dependency_conflict.rs
│   ├── authority_conflict.rs
│   └── deletion_conflict.rs
│
├── planning/
│   ├── mod.rs
│   ├── conflict_plan.rs
│   ├── batch_conflict_planning.rs
│   ├── current_state_binding.rs
│   └── conflict_classification.rs
│
└── reporting/
    ├── mod.rs
    ├── conflict_report.rs
    ├── conflict_projection.rs
    └── conflict_history.rs
```

Conflict detection shall identify incompatible operations without independently deciding their financial or legal meaning.

### 31\. Conflict resolution

```text
src/conflict_resolution/
├── mod.rs
├── resolution_policy.rs
├── resolution_profile.rs
├── resolution_request.rs
├── resolution_result.rs
│
├── strategies/
│   ├── mod.rs
│   ├── reject.rs
│   ├── defer.rs
│   ├── preserve_both.rs
│   ├── authorised_last_write_wins.rs
│   ├── deterministic_merge_binding.rs
│   ├── manual_resolution.rs
│   └── domain_resolution_binding.rs
│
└── validation/
    ├── mod.rs
    ├── strategy_eligibility.rs
    ├── authority_validation.rs
    ├── resolution_validation.rs
    └── resolution_evidence.rs
```

### 31.1 Conflict policy matrix

| Record category              | Required approach                          |
| ---------------------------- | ------------------------------------------ |
| Committed ledger entries     | Immutable; no destructive merge            |
| Pending financial operations | Authoritative ledger and domain validation |
| Account definitions          | Accounting and ledger contracts            |
| Accounting period closure    | Authoritative transition                   |
| Issued invoices              | Preserve issued revisions                  |
| Approved contracts           | Preserve authorised revisions              |
| Inventory movements          | Authoritative domain reconciliation        |
| Payroll records              | Payroll-specific validation                |
| Tax submissions              | Taxation and compliance contracts          |
| Security policies            | Security-controlled revisions              |
| Membership                   | Tenancy authority                          |
| Credentials                  | Platform identity and security             |
| Wrapped Book keys            | Protected key-envelope lifecycle           |
| Draft documents              | Controlled merge where permitted           |
| Personal notes               | Configurable merge                         |
| Display preferences          | Approved last-write-wins                   |
| Collaborative text           | Suitable convergent data structures        |
| Deleted records              | Versioned deletion semantics               |

Unknown record types shall not automatically receive a permissive merge strategy.

### 32\. Merge infrastructure

```text
src/merge/
├── mod.rs
├── merge_contract.rs
├── merge_context.rs
├── merge_plan.rs
├── merge_result.rs
│
├── strategies/
│   ├── mod.rs
│   ├── field_merge.rs
│   ├── set_merge.rs
│   ├── sequence_merge.rs
│   └── convergent_merge_binding.rs
│
├── convergent_data/
│   ├── mod.rs
│   ├── supported_type_binding.rs
│   ├── operation_merge.rs
│   ├── state_merge.rs
│   └── convergence_validation.rs
│
└── validation/
    ├── mod.rs
    ├── merge_eligibility.rs
    ├── merge_invariants.rs
    └── merge_provenance.rs
```

Conflict-free replicated data types may be used where authoritative record semantics permit them.

They shall not be used to overwrite committed ledger entries, combine balances without ledger validation or merge incompatible financial approvals.

### 33\. Reconciliation

```text
src/reconciliation/
├── mod.rs
├── reconciliation_context.rs
├── reconciliation_plan.rs
├── reconciliation_result.rs
│
├── operations/
│   ├── mod.rs
│   ├── missing_operation.rs
│   ├── divergent_operation.rs
│   ├── duplicate_operation.rs
│   └── incomplete_application.rs
│
├── replicas/
│   ├── mod.rs
│   ├── replica_divergence.rs
│   ├── checkpoint_divergence.rs
│   ├── generation_conflict.rs
│   └── authority_conflict.rs
│
└── execution/
    ├── mod.rs
    ├── reconciliation_validation.rs
    ├── reconciliation_application.rs
    └── reconciliation_evidence.rs
```

Reconciliation shall preserve provenance and explain unresolved differences.

It shall not silently discard an operation merely to make two replicas appear identical.

### 34\. Convergence

```text
src/convergence/
├── mod.rs
├── convergence_scope.rs
├── convergence_requirements.rs
├── convergence_state.rs
├── convergence_comparison.rs
├── convergence_evidence.rs
├── unresolved_divergence.rs
└── convergence_verification.rs
```

Convergence means compatible replicas with the same authorised operations and applicable deterministic rules reach equivalent state.

It does not mean every device must store every record.

Partial replicas may converge within their declared scopes.

Convergence guarantees depend on eventual communication, valid authority, compatible protocols and successful reconciliation.

### 35\. Anti-entropy

```text
src/anti_entropy/
├── mod.rs
├── inventory_descriptor.rs
├── inventory_summary.rs
├── inventory_comparison.rs
│
├── digests/
│   ├── mod.rs
│   ├── range_digest.rs
│   ├── tree_digest_binding.rs
│   ├── digest_comparison.rs
│   └── proof_validation.rs
│
├── discovery/
│   ├── mod.rs
│   ├── missing_range.rs
│   ├── divergent_range.rs
│   ├── operation_discovery.rs
│   └── discovery_plan.rs
│
└── repair/
    ├── mod.rs
    ├── repair_request.rs
    ├── repair_validation.rs
    └── repair_result.rs
```

Anti-entropy shall discover missing and divergent operations without requiring a complete database transfer.

Cryptographic digest primitives shall be reused from their authoritative providers.

Merkle-tree or range-digest approaches may be selected after protocol and resource evaluation.

### 36\. Integrity and verification

```text
src/integrity/
├── mod.rs
├── operation_digest_binding.rs
├── payload_digest_binding.rs
├── batch_integrity.rs
├── checkpoint_integrity.rs
├── stream_integrity.rs
├── integrity_failure.rs
└── integrity_validation.rs

src/verification/
├── mod.rs
├── verification_context.rs
├── verification_result.rs
├── provenance_verification.rs
├── signature_verification_binding.rs
├── authority_evidence_verification.rs
├── dependency_verification.rs
└── application_evidence_verification.rs
```

Synchronisation integrity is distinct from financial integrity.

The ledger's existing hash-chain and reversal mechanisms shall remain authoritative in ledger-core.

Offline-sync shall not create a competing financial hash chain.

### 37\. Idempotency

```text
src/idempotency/
├── mod.rs
├── operation_identity_binding.rs
├── deduplication_key.rs
├── deduplication_repository_contract.rs
├── duplicate_detection.rs
├── content_comparison.rs
├── replay_classification.rs
├── application_idempotency.rs
└── idempotency_validation.rs
```

The system shall distinguish:

| Situation                                    | Required outcome        |
| -------------------------------------------- | ----------------------- |
| Same operation ID and same immutable content | Idempotent duplicate    |
| Same operation ID and different content      | Identity collision      |
| New operation ID and valid content           | Evaluate normally       |
| Operation from obsolete replica generation   | Apply generation policy |
| Operation already applied                    | Do not apply twice      |
| Repeated incomplete operation                | Recover safely          |

Deduplication records must remain available for the applicable replay and recovery horizon.

### 38\. Selective synchronisation

```text
src/selective_sync/
├── mod.rs
├── selection_profile.rs
├── selection_scope.rs
├── selection_revision.rs
│
├── selectors/
│   ├── mod.rs
│   ├── book_selector.rs
│   ├── resource_selector.rs
│   ├── component_selector.rs
│   ├── stream_selector.rs
│   └── dependency_selector.rs
│
└── evaluation/
    ├── mod.rs
    ├── selection_validation.rs
    ├── disclosure_binding.rs
    ├── dependency_closure.rs
    └── selection_result.rs
```

Selective synchronisation shall permit authorised subsets of a Book to be replicated.

Selection shall not bypass access-control, confidentiality or required domain dependencies.

An opaque relay cannot safely filter encrypted fields it cannot inspect. Fine-grained replication therefore requires appropriately partitioned streams, authorised projections or encryption scopes.

### 39\. Partial replication

```text
src/partial_replication/
├── mod.rs
├── partial_replica.rs
├── completeness_descriptor.rs
├── coverage_manifest.rs
├── missing_component.rs
├── dependency_coverage.rs
├── completeness_validation.rs
└── partial_replica_reconciliation.rs
```

A partial replica must explicitly identify its coverage.

It shall not present incomplete financial information as a complete authoritative statement.

Financial report completeness remains the responsibility of accounting and reporting, using supplied replication evidence.

### 40\. Snapshot synchronisation

```text
src/snapshots/
├── mod.rs
├── snapshot_reference.rs
├── snapshot_descriptor.rs
├── snapshot_checkpoint.rs
├── snapshot_manifest_binding.rs
│
├── bootstrap/
│   ├── mod.rs
│   ├── bootstrap_request.rs
│   ├── bootstrap_validation.rs
│   └── bootstrap_plan.rs
│
└── application/
    ├── mod.rs
    ├── snapshot_staging.rs
    ├── snapshot_verification.rs
    ├── snapshot_activation.rs
    └── post_snapshot_replay.rs
```

Offline-sync shall own snapshot-based replica bootstrap semantics.

Complete Book snapshot creation, encrypted backup formats and restoration remain within Books and applicable persistence infrastructure.

### 41\. Delta synchronisation

```text
src/delta/
├── mod.rs
├── delta_descriptor.rs
├── delta_manifest.rs
├── base_checkpoint.rs
├── target_checkpoint.rs
│
├── generation/
│   ├── mod.rs
│   ├── delta_selection.rs
│   ├── delta_preparation.rs
│   └── delta_validation.rs
│
└── application/
    ├── mod.rs
    ├── delta_import_binding.rs
    ├── base_validation.rs
    ├── delta_reconciliation.rs
    └── delta_application_result.rs
```

Delta packages shall contain authorised changes and sufficient provenance to validate their relationship to the receiving replica.

The `.vdelta` container encoding shall remain owned by the proposed Books infrastructure.

### 42\. Streaming

```text
src/streaming/
├── mod.rs
├── stream_descriptor.rs
├── stream_reader_contract.rs
├── stream_writer_contract.rs
├── stream_position.rs
├── stream_progress.rs
├── stream_validation.rs
├── stream_resume.rs
└── stream_completion.rs
```

Large datasets shall be processed incrementally.

The synchronisation engine must not require the entire Book or complete replication history to be loaded into memory.

### 43\. Chunking

```text
src/chunking/
├── mod.rs
├── chunk_descriptor.rs
├── chunk_manifest.rs
├── chunk_selection.rs
├── chunk_integrity.rs
├── missing_chunk.rs
├── chunk_reassembly.rs
└── chunk_validation.rs
```

Chunk sizes shall adapt to transport and resource budgets.

Interrupted transfers shall request missing chunks rather than retransmit an entire large package.

Shared container chunking mechanisms shall be reused where compatible.

### 44\. Compression

```text
src/compression/
├── mod.rs
├── compression_profile_binding.rs
├── compression_negotiation.rs
├── compression_budget.rs
├── decompression_requirements.rs
└── compression_validation.rs
```

Offline-sync shall negotiate and apply approved compression capabilities.

It shall not implement independent general-purpose compression algorithms.

Decompression must enforce resource budgets and protect against maliciously expanded payloads.

Compression of sensitive plaintext requires security review because compression can introduce information leakage in some contexts.

### 45\. Transfer infrastructure

```text
src/transfer/
├── mod.rs
├── transfer.rs
├── transfer_descriptor.rs
├── transfer_status.rs
├── transfer_manifest.rs
│
├── preparation/
│   ├── mod.rs
│   ├── transfer_plan.rs
│   ├── transfer_validation.rs
│   └── transfer_initialisation.rs
│
├── execution/
│   ├── mod.rs
│   ├── transfer_progress.rs
│   ├── transfer_acknowledgement.rs
│   ├── transfer_interruption.rs
│   └── transfer_resume.rs
│
└── completion/
    ├── mod.rs
    ├── transfer_verification.rs
    ├── transfer_completion.rs
    └── transfer_cleanup.rs
```

### 45.1 Transfer lifecycle

Prepared

Authorised

Transferring

Durably received

Integrity verified

Ready for authoritative application

Completed

Interruption may produce a resumable state. Invalid content or expired authority may produce rejection or quarantine instead of completion.

Transfer completion shall not be confused with authoritative business application.

### 46\. Transport abstraction

```text
src/transport/
├── mod.rs
├── transport_contract.rs
├── transport_descriptor.rs
├── transport_capabilities.rs
├── transport_request.rs
├── transport_response.rs
├── transport_outcome.rs
│
├── profiles/
│   ├── mod.rs
│   ├── network_transport_binding.rs
│   ├── local_network_binding.rs
│   ├── nearby_transport_binding.rs
│   ├── removable_storage_binding.rs
│   └── file_transfer_binding.rs
│
└── requirements/
    ├── mod.rs
    ├── transport_security_binding.rs
    ├── timeout_requirements.rs
    ├── bandwidth_requirements.rs
    ├── cancellation_binding.rs
    └── transport_validation.rs
```

Supported deployment mechanisms may include:

| Transport            | Use                              |
| -------------------- | -------------------------------- |
| Internet             | Remote synchronisation           |
| Local Wi-Fi          | Synchronisation without internet |
| Ethernet             | Institutional local networks     |
| Bluetooth            | Nearby authorised devices        |
| USB                  | Local package exchange           |
| Memory card          | Disconnected installations       |
| External storage     | Large protected transfers        |
| Peer-to-peer network | Direct replica communication     |

Actual networking, Bluetooth, USB and filesystem operations belong to adapters and runtimes.

### 47\. Peer-to-peer synchronisation

```text
src/peer_to_peer/
├── mod.rs
├── peer_reference.rs
├── peer_descriptor.rs
├── peer_session.rs
├── peer_capability_binding.rs
│
├── establishment/
│   ├── mod.rs
│   ├── peer_discovery_binding.rs
│   ├── peer_authentication_binding.rs
│   └── peer_authority_validation.rs
│
├── exchange/
│   ├── mod.rs
│   ├── peer_inventory.rs
│   ├── peer_operation_exchange.rs
│   └── peer_checkpoint_exchange.rs
│
└── reconciliation/
    ├── mod.rs
    ├── peer_divergence.rs
    ├── peer_reconciliation.rs
    └── peer_completion.rs
```

Discovering a nearby device shall not grant access to its Books.

Peer authentication and trust establishment shall reuse platform identity and security.

### 48\. Federation

```text
src/federation/
├── mod.rs
├── deployment_reference.rs
├── federation_replica.rs
├── federation_scope.rs
├── namespace_binding.rs
├── federation_contract_binding.rs
│
├── authority/
│   ├── mod.rs
│   ├── external_authority_binding.rs
│   ├── delegated_replication_binding.rs
│   ├── authority_epoch.rs
│   └── authority_conflict.rs
│
├── exchange/
│   ├── mod.rs
│   ├── federated_inventory.rs
│   ├── federated_operation_exchange.rs
│   └── federated_checkpoint_exchange.rs
│
└── reconciliation/
    ├── mod.rs
    ├── namespace_reconciliation.rs
    ├── federation_divergence.rs
    ├── duplicate_replica_resolution.rs
    └── federation_reconciliation.rs
```

Independent installations shall retain institutional sovereignty.

Federation shall not imply unrestricted access, shared financial ownership or a single global ledger.

### 49\. Scheduling

```text
src/scheduling/
├── mod.rs
├── sync_schedule.rs
├── scheduling_policy.rs
├── eligible_replica.rs
├── sync_priority.rs
├── connectivity_binding.rs
├── fairness_requirements.rs
└── runtime_scheduler_binding.rs
```

Offline-sync shall determine synchronisation eligibility and priority.

Actual timers, task scheduling, background execution and operating-system integration shall reuse runtime and worker infrastructure.

### 50\. Retry infrastructure

```text
src/retry/
├── mod.rs
├── retry_policy.rs
├── retry_classification.rs
├── retry_schedule.rs
├── retry_budget.rs
├── backoff_binding.rs
├── retry_exhaustion.rs
└── retry_validation.rs
```

Retries shall preserve stable operation and transfer identities.

Authentication failures, revocation, invalid content and unresolved financial conflicts must not be treated as ordinary transient network failures.

### 51\. Backpressure

```text
src/backpressure/
├── mod.rs
├── replication_pressure.rs
├── replica_pressure.rs
├── tenant_pressure.rs
├── queue_pressure.rs
├── admission_binding.rs
├── flow_control.rs
├── overload_behaviour.rs
└── pressure_recovery.rs
```

An unavailable or excessively active replica must not consume unrestricted resources.

Backpressure shall defer work safely without silently discarding authoritative financial operations.

### 52\. Concurrency

```text
src/concurrency/
├── mod.rs
├── replication_claim.rs
├── expected_revision.rs
├── replica_generation_binding.rs
├── authority_epoch_binding.rs
├── lease_binding.rs
├── fencing_reference.rs
├── concurrent_push.rs
├── concurrent_pull.rs
├── concurrent_application.rs
└── concurrency_reconciliation.rs
```

| Concurrent scenario                      | Required guarantee                |
| ---------------------------------------- | --------------------------------- |
| Two devices push simultaneously          | Unique stream sequences           |
| Duplicate operation arrives concurrently | Single logical acceptance         |
| Record changes during conflict planning  | Expected revision revalidation    |
| Two workers claim one operation          | Coordinated execution             |
| Device is revoked during transfer        | Applicable authority revalidation |
| Worker crashes during application        | Recoverable operation state       |
| Stale worker returns                     | Cannot overwrite newer progress   |
| Replica restored during synchronisation  | Generation conflict detection     |

Database locks, isolation levels and physical transaction mechanisms remain owned by the database adapter.

### 53\. Persistence contracts

```text
src/persistence/
├── mod.rs
├── replica_repository_contract.rs
├── operation_repository_contract.rs
├── journal_repository_contract.rs
├── checkpoint_repository_contract.rs
├── revision_repository_contract.rs
├── conflict_repository_contract.rs
├── transfer_repository_contract.rs
├── uniqueness_requirements.rs
├── transaction_requirements.rs
├── indexing_requirements.rs
├── pagination_requirements.rs
└── durability_requirements.rs
```

### 53.1 Mandatory atomic acceptance boundary

Where the applicable protocol requires atomic batch acceptance, the following shall commit together:

```text
Validate expected state
Reserve operation identities
Allocate stream sequences
Persist accepted operations
Advance applicable record revisions
Persist acceptance evidence
Advance the durable receipt checkpoint
```

Either all required changes shall commit or none shall commit.

Where a shared transaction is unavailable, durable coordination and reconciliation shall be used without falsely claiming atomicity across independent systems.

### 54\. Encryption bindings

```text
src/encryption_binding/
├── mod.rs
├── encryption_profile_binding.rs
├── encrypted_operation.rs
├── key_reference.rs
├── key_epoch_binding.rs
├── authenticated_metadata_binding.rs
├── encryption_provider_binding.rs
│
├── envelopes/
│   ├── mod.rs
│   ├── recipient_envelope_reference.rs
│   ├── envelope_distribution_binding.rs
│   └── envelope_validation_binding.rs
│
└── lifecycle/
    ├── mod.rs
    ├── key_rotation_binding.rs
    ├── revoked_key_binding.rs
    └── historical_key_requirements.rs
```

Offline-sync shall reuse the existing security and Book encryption infrastructure.

It shall not implement its own cryptographic algorithms, key vault or independent Book encryption format.

### 54.1 End-to-end encryption

Authorised originating device

Authoritative operation → authenticated encryption

Encrypted operation envelope

Optional untrusted relay

Stores and forwards ciphertext; no plaintext Book key

Authorised receiving replica

Decrypts, verifies and invokes authoritative application

A relay may still observe transfer sizes, timing, routing identifiers and other exposed protocol metadata.

Privacy requirements shall minimise such exposure.

### 55\. Authority bindings

```text
src/authority_binding/
├── mod.rs
├── sync_authority_context.rs
├── authenticated_actor_binding.rs
├── authenticated_replica_binding.rs
├── book_scope_binding.rs
├── organisation_scope_binding.rs
├── permission_binding.rs
├── security_decision_binding.rs
│
├── offline/
│   ├── mod.rs
│   ├── offline_authority_reference.rs
│   ├── authority_validity.rs
│   ├── authority_freshness.rs
│   └── provisional_authority.rs
│
└── validation/
    ├── mod.rs
    ├── push_authority.rs
    ├── pull_authority.rs
    ├── application_authority.rs
    └── reconciliation_authority.rs
```

The crate shall consume authoritative identity, tenancy, access-control and security decisions.

It shall not create a competing policy engine.

Offline authority must explicitly account for stale revocation information.

### 56\. Revocation

```text
src/revocation/
├── mod.rs
├── replica_revocation_binding.rs
├── membership_revocation_binding.rs
├── credential_revocation_binding.rs
├── authority_epoch_change.rs
├── revocation_propagation.rs
├── pending_operation_review.rs
└── revocation_reconciliation.rs
```

Revocation shall prevent subsequent unauthorised replication when applicable revocation information becomes available.

Previously copied plaintext cannot be reliably erased from an independently controlled disconnected device.

Key rotation can protect future content but does not automatically revoke knowledge of previously decrypted content.

### 57\. Ledger integration

The actual inspected ledger-core entry point exposes authoritative double-entry validation, hash-chain and reversal functionality.

Offline-sync shall preserve these boundaries.

```text
src/integration/ledger/
├── mod.rs
├── ledger_operation_reference.rs
├── ledger_checkpoint_binding.rs
├── ledger_dependency_binding.rs
├── ledger_validation_binding.rs
├── ledger_commit_evidence_binding.rs
├── ledger_conflict_binding.rs
└── ledger_reconciliation_binding.rs
```

### 57.1 Financial operation lifecycle

1

Financial operation created locally

2

Applicable local authority validated

3

Ledger and accounting rules applied

4

Authoritative local commitment or provisional state

5

Operation captured for replication

6

Encrypted operation transferred

7

Receiving replica verifies and reconciles

8

Authoritative application and checkpoint recorded

### 57.2 Offline financial authority

Vimbai shall distinguish independent local commitments from operations requiring shared coordination.

| Operation                                            | Offline treatment                                  |
| ---------------------------------------------------- | -------------------------------------------------- |
| Personal expense recording                           | Local authoritative commitment where permitted     |
| Independent append-only financial record             | Local commitment under applicable ledger authority |
| Shared restricted financial resource                 | Reservation, delegation or coordination            |
| Concurrent invoice numbering                         | Approved numbering allocation                      |
| Accounting period closure                            | Authoritative coordinated transition               |
| Reversal of an existing entry                        | Ledger reversal validation                         |
| Concurrent expenditure against a strict shared limit | Reserved authority or provisional operation        |
| Modification of committed journal entry              | Prohibited                                         |

The exact financial authority model shall be defined by ledger-core, ledger-services, accounting and security contracts.

Offline-sync shall not decide financial validity independently.

### 57.3 Distributed consistency limitation

Vimbai cannot simultaneously guarantee unrestricted disconnected writes and immediate global consistency for every shared financial invariant.

The architecture shall explicitly support appropriate combinations of:

* Local authoritative commitments.

* Partitioned authority.

* Preallocated reservations.

* Delegated operation rights.

* Provisional operations.

* Coordinated authoritative commitments.

* Reconciliation after connectivity returns.

No synchronisation algorithm shall conceal this fundamental distributed-systems constraint.

### 58\. Continuous financial reporting

Vimbai users should be able to inspect financial information at any applicable time without waiting for a monthly closing process.

Offline-sync shall expose replication completeness and freshness evidence to accounting and reporting.

Illustrative financial reporting status

### $12,450.00

Locally available account balance

Local records

Applied

Remote operations

3 pending

Replication completeness

Partial

Illustrative data. Accounting calculates balances; offline-sync supplies completeness and checkpoint evidence.

A report may be locally correct while not yet reflecting every remote operation.

The user interface must distinguish local, provisional, partially replicated and fully reconciled information where applicable.

### 59\. Encrypted Book container integration

```text
src/integration/books/
├── mod.rs
├── book_reference_binding.rs
├── book_lifecycle_binding.rs
├── book_component_binding.rs
├── snapshot_binding.rs
├── delta_container_binding.rs
├── backup_checkpoint_binding.rs
├── restoration_generation_binding.rs
└── portability_validation.rs
```

| Format     | Offline-sync responsibility                             |
| ---------- | ------------------------------------------------------- |
| .vbook     | Establish authorised replica from Book snapshot         |
| .vbooks    | Maintain independent Book replication boundaries        |
| .vbackup   | Preserve and restore applicable replication checkpoints |
| .vdelta    | Prepare and reconcile incremental changes               |
| .vdoc      | Replicate authorised document references and content    |
| .vtemplate | Synchronise applicable template revisions               |

The container format, encryption envelope and complete Book lifecycle shall remain in Books.

The proposed `platform/books/Cargo.toml` was checked and does not exist at the inspected commit. Its integration is therefore a target architecture, not a verified current dependency.

### 59.1 Synchronisation using a memory card

Device APrepare authorised incremental changes

Encrypted .vdeltaBind operations and base checkpoint

Memory cardCarry protected package without internet

Device BVerify and reconcile missing operations

Updated replicaRecord durable application checkpoint

Reimporting the same package shall not duplicate its financial operations.

### 60\. Universal Book type support

Offline-sync shall operate independently of Book type.

Applicable Books may include personal, household, family, community, sole trader, partnership, company, cooperative, nonprofit, charity, foundation, trust, estate, government, municipality, financial institution, international organisation and custom Book types.

Adding a new Book type shall not require modifying the replication engine.

Book-specific replication capabilities shall be obtained from authoritative declarative contracts.

### 61\. Universal document synchronisation

Offline-sync shall support authorised replication of all applicable document families.

| Document family          | Synchronisation considerations       |
| ------------------------ | ------------------------------------ |
| Sales and commercial     | Issued revision integrity            |
| Procurement              | Approval and dependency preservation |
| Accounting and financial | Ledger references and completeness   |
| Inventory and warehouse  | Movement reconciliation              |
| HR and payroll           | Confidential replication scopes      |
| Legal and contracts      | Signed revision preservation         |
| Governance               | Authorised resolution history        |
| Tax and statutory        | Submission evidence                  |
| Banking and treasury     | Reconciliation dependencies          |
| Assets and property      | Ownership and movement references    |
| Budgeting and planning   | Versioned revisions                  |
| Manufacturing            | Operational dependencies             |
| Logistics and trade      | Distributed status updates           |
| Insurance and actuarial  | Protected claim and policy records   |
| Audit and compliance     | Evidence preservation                |
| Projects                 | Collaborative revisions              |
| Government               | Institutional authority              |
| Community and nonprofit  | Authorised member access             |
| Personal and household   | Local and shared privacy             |
| General administration   | Configurable document replication    |

Document management, OCR, multimodal processing, rendering and signatures remain within their authoritative components.

### 62\. Recovery

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── recovery_plan.rs
├── recovery_result.rs
│
├── interrupted_operations/
│   ├── mod.rs
│   ├── interrupted_push.rs
│   ├── interrupted_pull.rs
│   ├── interrupted_transfer.rs
│   └── interrupted_application.rs
│
├── replica_recovery/
│   ├── mod.rs
│   ├── damaged_replica.rs
│   ├── restored_replica.rs
│   ├── generation_recovery.rs
│   └── checkpoint_recovery.rs
│
└── verification/
    ├── mod.rs
    ├── recovery_integrity.rs
    ├── recovery_completeness.rs
    └── recovery_evidence.rs
```

Recovery shall address power loss, application termination, database failure, interrupted transfers, missing dependencies, damaged packages and historical backup restoration.

A recovered replica shall not falsely report operations as applied.

### 63\. Retention and compaction

```text
src/retention/
├── mod.rs
├── replication_retention.rs
├── retention_policy_binding.rs
├── legal_hold_binding.rs
├── replay_horizon.rs
│
├── compaction/
│   ├── mod.rs
│   ├── compaction_eligibility.rs
│   ├── checkpoint_coverage.rs
│   ├── deletion_marker_retention.rs
│   └── compaction_validation.rs
│
└── disposal/
    ├── mod.rs
    ├── disposal_plan.rs
    ├── disposal_validation.rs
    └── disposal_evidence.rs
```

Replication history may be compacted only when applicable recovery, replay, audit and legal requirements remain satisfied.

Compaction must not delete authoritative financial history.

Deletion markers shall prevent obsolete replicas from unintentionally resurrecting deleted records.

### 64\. Resource management

```text
src/resources/
├── mod.rs
├── resource_context.rs
├── resource_budget_binding.rs
├── memory_budget.rs
├── storage_budget.rs
├── bandwidth_budget.rs
├── processing_budget.rs
├── energy_budget.rs
├── concurrency_budget.rs
├── transfer_budget.rs
└── resource_exhaustion.rs
```

There shall be no arbitrary hardcoded maximum number of Books, replicas, organisations or synchronised records.

Configurable safety budgets remain mandatory.

### 64.1 Deployment adaptation

| Deployment                 | Expected adaptation                       |
| -------------------------- | ----------------------------------------- |
| Low-powered smartphone     | Small incremental batches                 |
| Intermittent electricity   | Durable progress and rapid suspension     |
| Expensive mobile data      | Selective sync and compression            |
| Offline household          | Local network exchange                    |
| Remote community           | Asynchronous package exchange             |
| Enterprise                 | Partitioned replication                   |
| Government                 | Institutional replication authority       |
| International organisation | Federated replication                     |
| Data centre                | Parallel streaming and resource isolation |

### 65\. Observability

```text
src/observability/
├── mod.rs
├── replication_metrics.rs
├── replica_health.rs
├── replication_lag.rs
├── transfer_progress.rs
├── pending_operations.rs
├── conflict_metrics.rs
├── reconciliation_metrics.rs
├── convergence_metrics.rs
├── checkpoint_metrics.rs
├── resource_metrics.rs
├── replication_evidence.rs
└── telemetry_binding.rs
```

Metrics shall distinguish transport progress, durable receipt, application progress and unresolved conflicts.

Telemetry shall not expose plaintext financial records, protected keys or unnecessary personal information.

### 66\. Configuration

```text
src/configuration/
├── mod.rs
├── sync_configuration.rs
├── configuration_schema.rs
├── configuration_revision.rs
├── configuration_validation.rs
│
├── profiles/
│   ├── mod.rs
│   ├── replication_profile.rs
│   ├── consistency_profile.rs
│   ├── conflict_profile.rs
│   ├── transport_profile.rs
│   └── resource_profile.rs
│
└── resolution/
    ├── mod.rs
    ├── configuration_precedence.rs
    ├── effective_configuration.rs
    └── admin_binding.rs
```

Configuration shall be versioned, validated and extensible.

Adding a replication profile shall not require rewriting unrelated modules.

### 67\. Integration architecture

```text
src/integration/
├── mod.rs
├── books/
├── tenancy/
├── platform_identity/
├── access_control/
├── security/
├── ledger/
├── accounting/
├── documents/
├── data/
├── events/
├── cache/
├── alerts/
├── notifications/
├── admin/
├── integrations/
├── compliance/
├── audit/
├── database/
├── wire/
├── gateway/
├── application/
├── local_runtime/
├── sync_server/
└── worker/
```

These are logical integration boundaries, not instructions to add direct dependencies on every crate.

Cross-component orchestration shall reside in application or adapters wherever those components own execution.

### 67.1 Security integration limitation

The requested:

```text
rust/crates/domains/security/SECURITY_CONTRACT.md
```

was checked and is absent from the inspected GitHub commit.

The locally implemented security capabilities you previously specified shall be reused.

Exact Rust interfaces must be reconciled when that contract becomes available. No independent security implementation shall be introduced to compensate for its current absence.

### 68\. Migration

```text
src/migration/
├── mod.rs
├── legacy_book.rs
├── legacy_membership.rs
├── legacy_device.rs
├── legacy_entry.rs
├── legacy_metadata.rs
├── legacy_audit.rs
├── legacy_record_version.rs
│
├── ownership/
│   ├── mod.rs
│   ├── book_ownership_migration.rs
│   ├── membership_migration.rs
│   ├── key_envelope_migration.rs
│   └── device_identity_migration.rs
│
├── replication/
│   ├── mod.rs
│   ├── operation_identity_migration.rs
│   ├── sequence_migration.rs
│   ├── checkpoint_migration.rs
│   ├── metadata_revision_migration.rs
│   └── replica_generation_migration.rs
│
└── execution/
    ├── mod.rs
    ├── migration_plan.rs
    ├── migration_checkpoint.rs
    ├── migration_validation.rs
    └── migration_reconciliation.rs
```

### 68.1 Legacy reconciliation

| Existing behaviour            | Required target                        |
| ----------------------------- | -------------------------------------- |
| Five fixed Book tiers         | Authoritative Book type registry       |
| Fixed membership roles        | Tenancy and access-control integration |
| Plaintext Book descriptors    | Approved privacy-aware representation  |
| Device association            | Authenticated replica binding          |
| Duplicate ID skipping         | Identity and content validation        |
| Book-wide scans               | Indexed incremental queries            |
| Client-timestamp metadata     | Revision-aware reconciliation          |
| Optional record claims        | Authoritative operation classification |
| Fixed conflict-family list    | Approved domain conflict contracts     |
| Single high-water mark        | Distinct progress checkpoints          |
| Sequential persistence writes | Verified transaction boundaries        |
| Shared metadata key namespace | Protected key-envelope operations      |
| Existing Book sequence        | Compatible stream sequencing           |
| Existing audit records        | Preserved historical evidence          |

Legacy encrypted entries may not contain enough authenticated metadata to establish newer guarantees.

Migration must identify these limitations rather than fabricate historical evidence.

### 69\. Compatibility

```text
src/compatibility/
├── mod.rs
├── legacy_sync_exports.rs
├── legacy_conflict_exports.rs
├── legacy_push_request.rs
├── legacy_push_response.rs
├── legacy_pull_response.rs
├── legacy_metadata_contract.rs
├── legacy_record_mapping.rs
├── protocol_compatibility.rs
└── deprecation.rs
```

Unsafe historical behaviour shall not be preserved merely for compatibility.

Any incompatible correction shall have explicit migration and consumer reconciliation requirements.

### 70\. Diagnostics and errors

```text
src/diagnostics/
├── mod.rs
├── replica_diagnostics.rs
├── session_diagnostics.rs
├── operation_diagnostics.rs
├── conflict_diagnostics.rs
├── checkpoint_diagnostics.rs
├── transfer_diagnostics.rs
├── recovery_diagnostics.rs
└── redacted_projection.rs

src/errors/
├── mod.rs
├── protocol_error.rs
├── replica_error.rs
├── authority_error.rs
├── operation_error.rs
├── sequence_error.rs
├── dependency_error.rs
├── conflict_error.rs
├── checkpoint_error.rs
├── integrity_error.rs
├── transfer_error.rs
├── persistence_error.rs
├── resource_error.rs
├── recovery_error.rs
└── compatibility_error.rs
```

Errors shall distinguish missing records, forbidden operations, conflicts, invalid content, resource exhaustion, persistence failures and incompatible protocols.

Error handling must not expose protected Book contents.

### 71\. Catalog architecture

```text
catalog/
├── replication_profiles/
│   ├── schema.json
│   └── registry.json
├── consistency_profiles/
│   ├── schema.json
│   └── registry.json
├── conflict_profiles/
│   ├── schema.json
│   └── registry.json
├── transport_profiles/
│   ├── schema.json
│   └── registry.json
├── protocol_profiles/
│   ├── schema.json
│   └── registry.json
└── migrations/
    ├── registry.json
    └── compatibility.json
```

Catalogs shall contain synchronisation-specific declarative definitions.

They must not duplicate Book types, security policies, cryptographic algorithm registries or authoritative domain schemas.

### 72\. Mandatory invariants

| Requirement ID | Normative invariant                                                                   |
| -------------- | ------------------------------------------------------------------------------------- |
| OS-INV-001     | Every replication operation has stable identity                                       |
| OS-INV-002     | Operation identity is bound to immutable content                                      |
| OS-INV-003     | Duplicate delivery cannot duplicate application                                       |
| OS-INV-004     | Every push request is authorised                                                      |
| OS-INV-005     | Every pull request is authorised                                                      |
| OS-INV-006     | Replica identity is authenticated where required                                      |
| OS-INV-007     | Book and tenant boundaries remain authoritative                                       |
| OS-INV-008     | Sequence allocation is concurrency-safe                                               |
| OS-INV-009     | Required atomic batches commit completely or not at all                               |
| OS-INV-010     | Record revisions use exact checked arithmetic                                         |
| OS-INV-011     | Missing dependencies cannot be silently ignored                                       |
| OS-INV-012     | Conflicting operations retain provenance                                              |
| OS-INV-013     | Financial conflicts cannot use destructive last-write-wins                            |
| OS-INV-014     | Committed ledger entries remain immutable                                             |
| OS-INV-015     | Financial validity remains with authoritative domains                                 |
| OS-INV-016     | Ciphertext receipt does not imply financial validity                                  |
| OS-INV-017     | Applied checkpoints reflect durable application                                       |
| OS-INV-018     | Checkpoints are scope- and generation-bound                                           |
| OS-INV-019     | Restored replicas cannot silently reuse obsolete authority                            |
| OS-INV-020     | Protected key envelopes cannot be overwritten through general metadata                |
| OS-INV-021     | Unauthorised plaintext disclosure is prohibited                                       |
| OS-INV-022     | Revocation is enforced according to applicable freshness requirements                 |
| OS-INV-023     | Unknown conflict policies fail safely                                                 |
| OS-INV-024     | Protocol incompatibility cannot silently downgrade protection                         |
| OS-INV-025     | Recovery cannot fabricate successful application                                      |
| OS-INV-026     | Partial replicas disclose their completeness limitations                              |
| OS-INV-027     | Deletion markers prevent unintended resurrection                                      |
| OS-INV-028     | Resource exhaustion produces explicit outcomes                                        |
| OS-INV-029     | No arbitrary hardcoded scalability limits                                             |
| OS-INV-030     | Independent tenant failures remain appropriately isolated                             |
| OS-INV-031     | Transfer interruption remains recoverable                                             |
| OS-INV-032     | Compaction preserves required recovery and replay evidence                            |
| OS-INV-033     | Book container formats remain with Books                                              |
| OS-INV-034     | Synchronisation cannot override security policies                                     |
| OS-INV-035     | Synchronisation cannot override ledger invariants                                     |
| OS-INV-036     | Unknown mandatory operation types fail safely                                         |
| OS-INV-037     | Physical timestamps are not sole causal authority                                     |
| OS-INV-038     | Stale workers cannot overwrite current progress                                       |
| OS-INV-039     | Independent deployments retain sovereignty                                            |
| OS-INV-040     | Local operation does not require continuous internet                                  |
| OS-INV-041     | Legacy migration preserves historical facts                                           |
| OS-INV-042     | Replication evidence remains traceable                                                |
| OS-INV-043     | Authoritative financial records are never discarded to achieve convergence            |
| OS-INV-044     | Security and authentication implementations are not duplicated                        |
| OS-INV-045     | Compatible replicas converge within their declared scopes under applicable conditions |

### 73\. Fundamental guarantees

| Characteristic   | Required guarantee                                   |
| ---------------- | ---------------------------------------------------- |
| Atomicity        | Complete applicable state transitions                |
| Consistency      | Valid replication state                              |
| Isolation        | Independent Book and tenant boundaries               |
| Durability       | Recoverable operations and checkpoints               |
| Immutability     | Protected operation provenance                       |
| Determinism      | Reproducible protocol and reconciliation outcomes    |
| Idempotency      | Duplicate-safe acceptance and application            |
| Traceability     | Operation-to-replica-to-checkpoint relationships     |
| Recoverability   | Interrupted execution recovery                       |
| Convergence      | Equivalent authorised state under defined conditions |
| Authenticity     | Verified origin and authority                        |
| Confidentiality  | Protected synchronised information                   |
| Integrity        | Detectable corruption and identity collisions        |
| Resilience       | Continued operation during failures                  |
| Concurrency      | Coordinated parallel execution                       |
| Scalability      | Resource-aware incremental processing                |
| Portability      | Independent deployment and transfer                  |
| Sovereignty      | No mandatory central infrastructure                  |
| Interoperability | Versioned protocol contracts                         |
| Extensibility    | New domains and Book types without engine redesign   |

### 74\. User experience integration

The user interface shall remain outside the offline-sync crate.

The crate shall provide authorised synchronisation status projections.

### Synchronisation

Working offline

Your locally committed records remain available.

Applied

### 1,284

Pending

### 12

Conflicts

### 2

Available replicas

This phoneLocal records available

Office computerLast known checkpoint retained

Self-hosted serverCurrently unreachable

Offline package transfer

Export or import encrypted changes

Illustrative interface and statistics, not current Vimbai data.

Users shall be able to inspect synchronisation progress, pending operations, conflicts, replica status and available recovery options.

These controls shall appear within the applicable Book or authorised institutional context.

### 75\. Complete documentation architecture

All documentation categories discussed in this conversation shall be incorporated.

```text
rust/crates/platform/offline-sync/
│
├── AGENTS.md
├── Cargo.toml
├── README.md
├── OFFLINE-SYNC-DESIGN.md
├── OFFLINE-SYNC-CONTRACT.md
├── CHANGELOG.md
│
└── docs/
    ├── RESPONSIBILITY_BOUNDARIES.md
    ├── DEPENDENCY_CONTRACT.md
    ├── DATA_MODEL.md
    ├── INVARIANTS.md
    │
    ├── REPLICATION_MODEL.md
    ├── CONSISTENCY_MODEL.md
    ├── PROTOCOL.md
    ├── REPLICAS.md
    ├── DEVICES.md
    ├── SESSIONS.md
    ├── CAPABILITY_NEGOTIATION.md
    ├── TOPOLOGY.md
    ├── OPERATION_MODEL.md
    ├── OPERATION_LIFECYCLE.md
    ├── CHANGE_TRACKING.md
    ├── CHANGE_SETS.md
    ├── REPLICATION_JOURNALS.md
    ├── PUSH.md
    ├── PULL.md
    ├── CHECKPOINTS.md
    ├── CURSORS.md
    ├── SEQUENCING.md
    ├── CAUSAL_ORDERING.md
    ├── DEPENDENCIES.md
    ├── VERSIONING.md
    ├── CONFLICT_DETECTION.md
    ├── CONFLICT_RESOLUTION.md
    ├── MERGE.md
    ├── RECONCILIATION.md
    ├── CONVERGENCE.md
    ├── ANTI_ENTROPY.md
    ├── INTEGRITY.md
    ├── IDEMPOTENCY.md
    ├── SELECTIVE_SYNC.md
    ├── PARTIAL_REPLICATION.md
    ├── SNAPSHOTS.md
    ├── DELTA_SYNCHRONISATION.md
    ├── STREAMING.md
    ├── CHUNKING.md
    ├── COMPRESSION.md
    ├── TRANSFER.md
    ├── TRANSPORT.md
    ├── PEER_TO_PEER.md
    ├── FEDERATION.md
    ├── SCHEDULING.md
    ├── RETRY.md
    ├── BACKPRESSURE.md
    ├── CONCURRENCY.md
    ├── PERSISTENCE.md
    ├── ENCRYPTION_BINDINGS.md
    ├── OFFLINE_AUTHORITY.md
    ├── REVOCATION.md
    │
    ├── SECURITY_INTEGRATION.md
    ├── ACCESS_CONTROL_INTEGRATION.md
    ├── IDENTITY_INTEGRATION.md
    ├── TENANCY_INTEGRATION.md
    ├── BOOKS_INTEGRATION.md
    ├── BOOK_OWNERSHIP_MIGRATION.md
    ├── DOCUMENTS_INTEGRATION.md
    ├── LEDGER_INTEGRATION.md
    ├── ACCOUNTING_INTEGRATION.md
    ├── FINANCIAL_COMPLETENESS.md
    ├── EVENTS_INTEGRATION.md
    ├── DATA_INTEGRATION.md
    ├── CACHE_BOUNDARY.md
    ├── ADMIN_INTEGRATION.md
    ├── AUDIT_INTEGRATION.md
    ├── COMPLIANCE_INTEGRATION.md
    ├── DATABASE_INTEGRATION.md
    ├── WIRE_INTEGRATION.md
    ├── APPLICATION_INTEGRATION.md
    ├── LOCAL_RUNTIME_INTEGRATION.md
    ├── SYNC_SERVER_INTEGRATION.md
    ├── WORKER_INTEGRATION.md
    │
    ├── RECOVERY.md
    ├── RETENTION.md
    ├── COMPACTION.md
    ├── PORTABILITY.md
    ├── RESOURCE_MANAGEMENT.md
    ├── OBSERVABILITY.md
    ├── CONFIGURATION.md
    ├── MIGRATION.md
    ├── COMPATIBILITY.md
    ├── PERFORMANCE.md
    ├── VERIFICATION.md
    ├── IMPLEMENTATION_PLAN.md
    ├── READINESS.md
    │
    ├── architecture/
    ├── subsystems/
    ├── components/
    ├── operations/
    └── evidence/
```

Equivalent authoritative documents already maintained elsewhere shall be referenced rather than independently duplicated.

### 76\. Root document requirements

| Document                 | Required contents                                                                  |
| ------------------------ | ---------------------------------------------------------------------------------- |
| AGENTS.md                | Engineering mandates, ownership, dependency rules and verification gates           |
| Cargo.toml               | Existing package identity, justified dependencies, features and targets            |
| README.md                | Purpose, supported capabilities, usage, limitations and status                     |
| OFFLINE-SYNC-DESIGN.md   | Master architecture, baseline, findings, subsystems and implementation direction   |
| OFFLINE-SYNC-CONTRACT.md | Normative requirements, interfaces, invariants, state machines and freeze criteria |
| CHANGELOG.md             | Design revisions, implementation changes, migrations and security corrections      |

### 77\. Specialised document requirements

### 77.1 Foundation and replication

| Document                     | Required contents                                      |
| ---------------------------- | ------------------------------------------------------ |
| RESPONSIBILITY_BOUNDARIES.md | Ownership and prohibited duplication                   |
| DEPENDENCY_CONTRACT.md       | Dependency direction and consumed interfaces           |
| DATA_MODEL.md                | Records, identities, fields and uniqueness             |
| INVARIANTS.md                | Stable requirements and verification mapping           |
| REPLICATION_MODEL.md         | Replica relationships and operation exchange           |
| CONSISTENCY_MODEL.md         | Local, coordinated and eventual consistency guarantees |
| PROTOCOL.md                  | Negotiation, messages and compatibility                |
| REPLICAS.md                  | Replica identity, scope and lifecycle                  |
| DEVICES.md                   | Authenticated device bindings                          |
| SESSIONS.md                  | Synchronisation session lifecycle                      |
| CAPABILITY_NEGOTIATION.md    | Supported capabilities and safe negotiation            |
| TOPOLOGY.md                  | Standalone, hub, peer and federated models             |
| OPERATION_MODEL.md           | Operation envelopes and provenance                     |
| OPERATION_LIFECYCLE.md       | Receipt, verification, application and rejection       |
| CHANGE_TRACKING.md           | Authoritative change capture                           |
| CHANGE_SETS.md               | Grouping and dependency requirements                   |
| REPLICATION_JOURNALS.md      | Inbound and outbound operation progress                |

### 77.2 Synchronisation correctness

| Document               | Required contents                              |
| ---------------------- | ---------------------------------------------- |
| PUSH.md                | Authorised batch acceptance                    |
| PULL.md                | Incremental authorised retrieval               |
| CHECKPOINTS.md         | Distinct receipt and application progress      |
| CURSORS.md             | Stable continuation semantics                  |
| SEQUENCING.md          | Exact atomic sequence allocation               |
| CAUSAL_ORDERING.md     | Causal relationships and concurrent operations |
| DEPENDENCIES.md        | Missing dependencies and cycle detection       |
| VERSIONING.md          | Record revisions and expected state            |
| CONFLICT_DETECTION.md  | Conflict identification and evidence           |
| CONFLICT_RESOLUTION.md | Authoritative resolution strategies            |
| MERGE.md               | Permitted merge algorithms                     |
| RECONCILIATION.md      | Divergence and incomplete operation recovery   |
| CONVERGENCE.md         | Conditional convergence guarantees             |
| ANTI_ENTROPY.md        | Missing and divergent operation discovery      |
| INTEGRITY.md           | Digest, provenance and verification bindings   |
| IDEMPOTENCY.md         | Identity collision and replay semantics        |

### 77.3 Transfer and deployment

| Document                 | Required contents                               |
| ------------------------ | ----------------------------------------------- |
| SELECTIVE_SYNC.md        | Authorised record selection                     |
| PARTIAL_REPLICATION.md   | Coverage and completeness                       |
| SNAPSHOTS.md             | Replica bootstrap and checkpoint binding        |
| DELTA_SYNCHRONISATION.md | Incremental package preparation and application |
| STREAMING.md             | Incremental resource-aware processing           |
| CHUNKING.md              | Resumable chunk exchange                        |
| COMPRESSION.md           | Approved compression and safety budgets         |
| TRANSFER.md              | Transfer lifecycle and interruption recovery    |
| TRANSPORT.md             | Transport-independent contracts                 |
| PEER_TO_PEER.md          | Direct authorised replica exchange              |
| FEDERATION.md            | Independent institutional replication           |
| SCHEDULING.md            | Eligibility and runtime bindings                |
| RETRY.md                 | Retry classification and budgets                |
| BACKPRESSURE.md          | Overload and flow control                       |
| CONCURRENCY.md           | Claims, revisions and fencing                   |
| PERSISTENCE.md           | Transactions, indexes and durability            |
| ENCRYPTION_BINDINGS.md   | Existing cryptographic provider integration     |
| OFFLINE_AUTHORITY.md     | Disconnected authority and freshness            |
| REVOCATION.md            | Revocation propagation and limitations          |

### 78\. Integration document requirements

| Document                      | Required contents                                    |
| ----------------------------- | ---------------------------------------------------- |
| SECURITY_INTEGRATION.md       | Security decisions, trust, cryptography and evidence |
| ACCESS_CONTROL_INTEGRATION.md | RBAC and ABAC bindings                               |
| IDENTITY_INTEGRATION.md       | Authenticated principal and device references        |
| TENANCY_INTEGRATION.md        | Organisation and membership boundaries               |
| BOOKS_INTEGRATION.md          | Book lifecycle and encrypted containers              |
| BOOK_OWNERSHIP_MIGRATION.md   | Extraction of existing Book functionality            |
| DOCUMENTS_INTEGRATION.md      | Document revisions and content references            |
| LEDGER_INTEGRATION.md         | Financial operation replication and non-duplication  |
| ACCOUNTING_INTEGRATION.md     | Authoritative accounting processing                  |
| FINANCIAL_COMPLETENESS.md     | Report freshness and replica coverage                |
| EVENTS_INTEGRATION.md         | Committed change and event bindings                  |
| DATA_INTEGRATION.md           | Data-management boundaries                           |
| CACHE_BOUNDARY.md             | Derived caches versus authoritative replicas         |
| ADMIN_INTEGRATION.md          | Administrative authority                             |
| AUDIT_INTEGRATION.md          | Replication evidence consumption                     |
| COMPLIANCE_INTEGRATION.md     | Retention and disclosure requirements                |
| DATABASE_INTEGRATION.md       | Physical persistence contracts                       |
| WIRE_INTEGRATION.md           | Canonical wire representations                       |
| APPLICATION_INTEGRATION.md    | Cross-component orchestration                        |
| LOCAL_RUNTIME_INTEGRATION.md  | Offline device execution                             |
| SYNC_SERVER_INTEGRATION.md    | Server execution and relay boundaries                |
| WORKER_INTEGRATION.md         | Background processing                                |

### 79\. Operational document requirements

| Document               | Required contents                             |
| ---------------------- | --------------------------------------------- |
| RECOVERY.md            | Interrupted execution and replica restoration |
| RETENTION.md           | Replay horizons and retention policies        |
| COMPACTION.md          | Safe replication-history compaction           |
| PORTABILITY.md         | Transfer between independent installations    |
| RESOURCE_MANAGEMENT.md | Memory, storage, bandwidth and energy budgets |
| OBSERVABILITY.md       | Metrics, progress and protected diagnostics   |
| CONFIGURATION.md       | Profiles, precedence and validation           |
| MIGRATION.md           | Existing records and controlled transition    |
| COMPATIBILITY.md       | Supported protocols and deprecation           |
| PERFORMANCE.md         | Complexity, benchmarks and measured capacity  |
| VERIFICATION.md        | Test specifications and acceptance evidence   |
| IMPLEMENTATION_PLAN.md | Dependency-first implementation               |
| READINESS.md           | D0–D7 evidence and outstanding blockers       |

### 80\. Protocol specifications

```text
specifications/
├── SYNC-PROTOCOL-SPEC.md
├── REPLICATION-SPEC.md
├── OPERATION-ENVELOPE-SPEC.md
├── REPLICA-IDENTITY-SPEC.md
├── SESSION-PROTOCOL-SPEC.md
├── CHECKPOINT-SPEC.md
├── SEQUENCE-SPEC.md
├── CAUSAL-ORDERING-SPEC.md
├── CONFLICT-RESOLUTION-SPEC.md
├── CONVERGENCE-SPEC.md
├── ANTI-ENTROPY-SPEC.md
├── IDEMPOTENCY-SPEC.md
├── SELECTIVE-REPLICATION-SPEC.md
├── SNAPSHOT-BOOTSTRAP-SPEC.md
├── DELTA-TRANSFER-SPEC.md
├── STREAMING-SPEC.md
├── RESUMABLE-TRANSFER-SPEC.md
├── PEER-TO-PEER-SPEC.md
├── FEDERATION-SPEC.md
├── OFFLINE-AUTHORITY-SPEC.md
└── PROTOCOL-COMPATIBILITY-SPEC.md
```

Specifications shall be precise enough for independent implementations to exchange compatible synchronisation information.

They shall define encoding, required fields, state transitions, security requirements, failure semantics and verification examples.

### 81\. Machine-readable contracts

```text
contracts/
├── schemas/
│   ├── replica.schema.json
│   ├── sync-session.schema.json
│   ├── operation-envelope.schema.json
│   ├── change-set.schema.json
│   ├── push-request.schema.json
│   ├── push-response.schema.json
│   ├── pull-request.schema.json
│   ├── pull-response.schema.json
│   ├── checkpoint.schema.json
│   ├── replication-cursor.schema.json
│   ├── conflict.schema.json
│   ├── resolution-result.schema.json
│   ├── transfer-manifest.schema.json
│   └── replication-profile.schema.json
│
├── state_machines/
│   ├── replica-lifecycle.json
│   ├── session-lifecycle.json
│   ├── operation-lifecycle.json
│   ├── transfer-lifecycle.json
│   └── conflict-lifecycle.json
│
├── requirements/
│   ├── invariants.json
│   ├── replication-guarantees.json
│   ├── consistency-guarantees.json
│   ├── security-bindings.json
│   ├── ledger-boundaries.json
│   └── acceptance-criteria.json
│
└── compatibility/
    ├── legacy-record-mappings.json
    ├── legacy-protocol-mappings.json
    ├── supported-versions.json
    └── migration-requirements.json
```

The final physical location of published schemas shall comply with existing repository-wide contract ownership.

### 82\. Architecture documentation

```text
docs/architecture/
├── SYSTEM_CONTEXT.md
├── COMPONENT_MODEL.md
├── DEPENDENCY_GRAPH.md
├── TRUST_BOUNDARIES.md
├── REPLICATION_ARCHITECTURE.md
├── DISTRIBUTED_CONSISTENCY.md
├── OPERATION_FLOW.md
├── DATA_FLOW.md
├── CONTROL_FLOW.md
├── STATE_MODEL.md
├── TRANSACTION_BOUNDARIES.md
├── CONCURRENCY_MODEL.md
├── OFFLINE_EXECUTION.md
├── FEDERATED_DEPLOYMENT.md
├── FAILURE_ISOLATION.md
├── RECOVERY_ARCHITECTURE.md
├── RESOURCE_ARCHITECTURE.md
└── EVOLUTION_AND_COMPATIBILITY.md
```

Architecture documents shall explain relationships between subsystems rather than duplicate their normative contracts.

### 83\. Subsystem documentation

```text
docs/subsystems/
├── FOUNDATION.md
├── CONTRACTS.md
├── PROTOCOL.md
├── REPLICAS.md
├── DEVICES.md
├── SESSIONS.md
├── CAPABILITIES.md
├── TOPOLOGY.md
├── OPERATIONS.md
├── CHANGE_TRACKING.md
├── CHANGE_SETS.md
├── JOURNALS.md
├── REPLICATION.md
├── PUSH.md
├── PULL.md
├── CHECKPOINTS.md
├── CURSORS.md
├── SEQUENCING.md
├── CAUSALITY.md
├── ORDERING.md
├── DEPENDENCIES.md
├── VERSIONING.md
├── CONFLICT_DETECTION.md
├── CONFLICT_RESOLUTION.md
├── MERGE.md
├── RECONCILIATION.md
├── CONVERGENCE.md
├── ANTI_ENTROPY.md
├── INTEGRITY.md
├── VERIFICATION.md
├── IDEMPOTENCY.md
├── SELECTIVE_SYNC.md
├── PARTIAL_REPLICATION.md
├── SNAPSHOTS.md
├── DELTA.md
├── STREAMING.md
├── CHUNKING.md
├── COMPRESSION.md
├── TRANSFER.md
├── TRANSPORT.md
├── PEER_TO_PEER.md
├── FEDERATION.md
├── SCHEDULING.md
├── RETRY.md
├── BACKPRESSURE.md
├── CONCURRENCY.md
├── PERSISTENCE.md
├── ENCRYPTION_BINDING.md
├── AUTHORITY_BINDING.md
├── REVOCATION.md
├── RECOVERY.md
├── RETENTION.md
├── RESOURCES.md
├── OBSERVABILITY.md
├── CONFIGURATION.md
├── INTEGRATION.md
├── MIGRATION.md
├── COMPATIBILITY.md
├── DIAGNOSTICS.md
└── ERRORS.md
```

Where a specialised document already fully describes a subsystem, it shall be referenced rather than maintained as a second independent specification.

### 84\. Individual component documentation

Every approved source directory, subdirectory, nested directory and source file shall have an applicable implementation contract.

```text
docs/components/
├── LIB-CONTRACT.md
├── SYNC-LEGACY-CONTRACT.md
├── CONFLICT-LEGACY-CONTRACT.md
│
├── replicas/
│   ├── DESIGN.md
│   ├── MOD-CONTRACT.md
│   ├── REPLICA-CONTRACT.md
│   ├── REPLICA-REGISTRY-CONTRACT.md
│   ├── REPLICA-GENERATION-CONTRACT.md
│   │
│   └── registration/
│       ├── DESIGN.md
│       ├── MOD-CONTRACT.md
│       ├── REGISTRATION-REQUEST-CONTRACT.md
│       ├── REGISTRATION-VALIDATION-CONTRACT.md
│       └── REGISTRATION-RESULT-CONTRACT.md
│
├── checkpoints/
│   ├── DESIGN.md
│   ├── CHECKPOINT-CONTRACT.md
│   │
│   └── progress/
│       ├── DESIGN.md
│       ├── UPLOADED-CHECKPOINT-CONTRACT.md
│       ├── RECEIVED-CHECKPOINT-CONTRACT.md
│       ├── VERIFIED-CHECKPOINT-CONTRACT.md
│       ├── APPLIED-CHECKPOINT-CONTRACT.md
│       └── RECONCILED-CHECKPOINT-CONTRACT.md
│
├── conflict_detection/
│   ├── DESIGN.md
│   │
│   └── planning/
│       ├── DESIGN.md
│       ├── CONFLICT-PLAN-CONTRACT.md
│       ├── BATCH-CONFLICT-PLANNING-CONTRACT.md
│       ├── CURRENT-STATE-BINDING-CONTRACT.md
│       └── CONFLICT-CLASSIFICATION-CONTRACT.md
│
└── ...
```

The remaining component documentation shall mirror the approved source tree. The abbreviated example is not permission to leave placeholder contracts.

### 84.1 Mandatory per-file contract

```text
FILE_PATH
COMPONENT_ID
PURPOSE
STATUS
AUTHORITATIVE_OWNERSHIP
SCOPE
NON_SCOPE
DEPENDENCIES
CONSUMERS
PUBLIC_INTERFACES
INPUTS
OUTPUTS
PRECONDITIONS
POSTCONDITIONS
INVARIANTS
ALGORITHMS
STATE_TRANSITIONS
PERSISTENCE
TRANSACTIONAL_REQUIREMENTS
CONCURRENCY
IDEMPOTENCY
DETERMINISM
SECURITY
PRIVACY
OFFLINE_BEHAVIOUR
RESOURCE_REQUIREMENTS
SCALABILITY
FAILURE_SEMANTICS
RECOVERY
COMPATIBILITY
OBSERVABILITY
TEST_REQUIREMENTS
ACCEPTANCE_CRITERIA
FREEZE_CRITERIA
TRACEABILITY
```

Additional repository-mandated requirements shall take precedence.

### 85\. Operational runbooks

```text
docs/operations/
├── INITIAL_REPLICA_SETUP.md
├── OFFLINE_SYNCHRONISATION.md
├── LOCAL_NETWORK_SYNCHRONISATION.md
├── MEMORY_CARD_TRANSFER.md
├── REPLICA_REPLACEMENT.md
├── DEVICE_REVOCATION.md
├── INTERRUPTED_TRANSFER_RECOVERY.md
├── CHECKPOINT_RECOVERY.md
├── CONFLICT_INVESTIGATION.md
├── REPLICA_DIVERGENCE.md
├── FEDERATION_SETUP.md
├── BACKLOG_RECOVERY.md
├── RESOURCE_EXHAUSTION.md
├── BACKUP_RESTORATION.md
├── PROTOCOL_UPGRADE.md
└── MIGRATION_RECOVERY.md
```

Runbooks shall explain authorised operational procedures without bypassing security or financial invariants.

### 86\. Verification evidence

```text
docs/evidence/
├── REPOSITORY_BASELINE.md
├── SOURCE_INSPECTION.md
├── FINDINGS_REGISTER.md
├── REQUIREMENTS_TRACEABILITY.md
├── OWNERSHIP_VERIFICATION.md
├── PROTOCOL_CONFORMANCE.md
├── SECURITY_VERIFICATION.md
├── LEDGER_BOUNDARY_VERIFICATION.md
├── CONCURRENCY_VERIFICATION.md
├── ATOMICITY_VERIFICATION.md
├── CONVERGENCE_VERIFICATION.md
├── OFFLINE_VERIFICATION.md
├── RECOVERY_VERIFICATION.md
├── MIGRATION_VERIFICATION.md
├── PERFORMANCE_EVIDENCE.md
└── READINESS_EVIDENCE.md
```

Evidence documents shall contain actual inspection and execution results, repository commit references and outstanding limitations.

They must not fabricate successful tests.

### 87\. Testing architecture

```text
tests/
├── unit/
├── integration/
├── conformance/
├── protocol/
├── replicas/
├── devices/
├── sessions/
├── topology/
├── operations/
├── change_tracking/
├── change_sets/
├── journals/
├── push/
├── pull/
├── checkpoints/
├── cursors/
├── sequencing/
├── causality/
├── ordering/
├── dependencies/
├── versioning/
├── conflict_detection/
├── conflict_resolution/
├── merge/
├── reconciliation/
├── convergence/
├── anti_entropy/
├── integrity/
├── idempotency/
├── selective_sync/
├── partial_replication/
├── snapshots/
├── delta/
├── streaming/
├── chunking/
├── compression/
├── transfer/
├── transport/
├── peer_to_peer/
├── federation/
├── scheduling/
├── retry/
├── backpressure/
├── concurrency/
├── persistence/
├── atomicity/
├── encryption/
├── authority/
├── revocation/
├── tenancy/
├── isolation/
├── ledger_integration/
├── financial_correctness/
├── offline/
├── recovery/
├── retention/
├── migration/
├── compatibility/
├── fault_injection/
├── property/
├── fuzz/
├── distributed_simulation/
└── scale/
```

Existing embedded tests in `sync.rs` and `conflict.rs` shall be retained and strengthened.

### 88\. Critical acceptance scenarios

| Scenario                                               | Required outcome                                |
| ------------------------------------------------------ | ----------------------------------------------- |
| Unauthorised empty push                                | Refused                                         |
| Duplicate operation with identical content             | Idempotent acceptance                           |
| Duplicate operation with different content             | Explicit identity collision                     |
| Three consecutive changes to one record                | Correct latest revision planning                |
| Concurrent pushes                                      | Unique authoritative sequences                  |
| Crash during batch persistence                         | Atomic rollback or defined recovery             |
| Crash after durable receipt                            | Operation remains recoverable                   |
| Crash during application                               | No unintended duplicate application             |
| Pull interrupted halfway                               | Resume from verified progress                   |
| Missing dependency                                     | Defer or explicitly refuse                      |
| Dependency cycle                                       | Reject malformed dependency graph               |
| Older metadata arrives late                            | Cannot silently overwrite protected newer state |
| Two metadata updates share timestamp                   | Neither is lost due to timestamp-only cursor    |
| Writer modifies wrapped-key namespace                  | Refused                                         |
| Unauthorised owner promotion                           | Refused                                         |
| Revoked member reconnects                              | Applicable access refused                       |
| Obsolete replica generation reconnects                 | Explicit generation reconciliation              |
| Committed ledger entry is overwritten                  | Prohibited                                      |
| Concurrent financial operations conflict               | Authoritative domain reconciliation             |
| Partial replica requests financial report              | Completeness limitation available               |
| Corrupted ciphertext arrives                           | Integrity failure                               |
| Same .vdelta imported twice                            | No duplicate application                        |
| Memory card removed during import                      | Recoverable transfer                            |
| Server unavailable                                     | Permitted local operations continue             |
| Device clock incorrect                                 | Causal and revision semantics preserved         |
| Multiple organisations synchronise                     | Appropriate tenant isolation                    |
| One replica floods the system                          | Resource budgets enforced                       |
| More than 1,000 records exist                          | Correct incremental pagination                  |
| New Book type registered                               | No replication engine rewrite                   |
| Unsupported protocol version                           | Explicit incompatibility                        |
| Old backup restored                                    | Generation and checkpoint reconciliation        |
| Replica reconnects after compaction                    | Verified bootstrap or compatible replay         |
| Malicious replica supplies false record classification | Authoritative validation fails                  |
| External relay stores ciphertext                       | No false financial-validity claim               |
| Independent peers receive equivalent operations        | Conditional convergence verified                |

### 89\. Benchmarks

```text
benches/
├── replica_lookup.rs
├── operation_identity_lookup.rs
├── duplicate_detection.rs
├── batch_acceptance.rs
├── concurrent_push.rs
├── incremental_pull.rs
├── checkpoint_lookup.rs
├── sequence_allocation.rs
├── causal_comparison.rs
├── dependency_resolution.rs
├── conflict_planning.rs
├── record_version_lookup.rs
├── merge_execution.rs
├── anti_entropy.rs
├── snapshot_bootstrap.rs
├── delta_generation.rs
├── streaming.rs
├── chunk_transfer.rs
├── selective_replication.rs
├── partial_replication.rs
├── tenant_isolation.rs
├── backpressure.rs
├── recovery.rs
├── low_resource_device.rs
└── large_deployment.rs
```

Benchmarks shall measure throughput, latency, memory consumption, storage growth, bandwidth, recovery time, conflict rates and failure isolation.

Support for billions of records is a scalability objective, not a verified capacity claim.

### 90\. Fixtures

```text
fixtures/
├── replicas/
├── devices/
├── sessions/
├── operation_envelopes/
├── change_sets/
├── checkpoints/
├── causal_contexts/
├── dependencies/
├── conflicts/
├── merge_cases/
├── replica_inventories/
├── encrypted_operations/
├── snapshots/
├── delta_packages/
├── transfer_manifests/
├── partial_replicas/
├── federated_replicas/
├── legacy_books/
├── legacy_memberships/
├── legacy_entries/
├── legacy_metadata/
├── legacy_record_versions/
├── corrupted_packages/
├── revoked_replicas/
├── restored_replicas/
├── migration/
└── security/
```

Fixtures shall use synthetic records and non-production cryptographic material.

### 91\. Examples

```text
examples/
├── register_replica.rs
├── establish_sync_session.rs
├── negotiate_protocol.rs
├── push_operations.rs
├── pull_operations.rs
├── inspect_checkpoint.rs
├── resume_transfer.rs
├── resolve_conflict.rs
├── compare_replica_inventory.rs
├── selective_replication.rs
├── bootstrap_replica.rs
├── prepare_delta_package.rs
├── import_delta_package.rs
├── local_network_sync.rs
├── peer_to_peer_sync.rs
├── federated_sync.rs
├── recover_interrupted_application.rs
└── restore_replica.rs
```

Examples shall use approved public interfaces and shall not demonstrate security bypasses.

### 92\. Dependency-first implementation plan

1

Repository reconciliationComplete governance, ADR, roadmap, consumer and dependency inspection.

2

Critical existing defectsCorrect empty-push authorisation, conflict planning, duplicate identity handling and metadata protection.

3

Transactional guaranteesEstablish verified atomic acceptance, sequence allocation and revision persistence.

4

Ownership extractionReconcile Book, membership, role and key-envelope responsibilities.

5

Foundation and contractsEstablish stable identities, invariants and typed interfaces.

6

Replica infrastructureImplement authenticated replica bindings, generations and lifecycle.

7

ProtocolDefine versioned messages, negotiation and compatibility.

8

Operation modelEstablish authoritative classification and immutable identity binding.

9

Change captureIntegrate committed changes and durable replication journals.

10

Push and pullImplement incremental authorised processing.

11

CheckpointsSeparate received, verified, applied and reconciled progress.

12

Causality and orderingImplement dependency-aware replication.

13

Conflict infrastructureIntroduce authoritative resolution contracts.

14

Convergence and anti-entropyImplement divergence discovery and repair.

15

Ledger integrationVerify financial authority and non-duplication.

16

Security integrationReuse existing protection, trust and key infrastructure.

17

Streaming and transferImplement resumable resource-aware exchange.

18

Selective replicationEstablish authorised scopes and completeness evidence.

19

Book container integrationSupport snapshot bootstrap and delta exchange.

20

Peer-to-peer and federationEstablish independent deployment replication.

21

Resource managementImplement backpressure, budgets and fairness.

22

Recovery and retentionImplement restoration, replay horizons and compaction.

23

Migration and compatibilityPreserve existing records and reconcile consumers.

24

Verification and readinessComplete file contracts, conformance, benchmarks and readiness evidence.

Each phase shall identify exact files, prerequisites, tests, acceptance criteria and verification evidence.

Critical defects in existing functionality shall be addressed before introducing advanced distributed capabilities.

### 93\. Documentation traceability

Master offline-sync design

Normative requirement ID

Subsystem specification

Individual file contract

Rust implementation

Verification test

Execution evidence and repository commit

Readiness assessment

Every mandatory requirement shall be traceable to implementation and verification.

Documentation volume, directory count and successful compilation alone shall not establish production readiness.

### 94\. Production freeze criteria

### Production acceptance checklist

0/35 reviewed

Existing source findings resolved

Repository governance and ADRs reconciled

Book ownership boundaries reconciled

Tenancy dependency direction reconciled

Existing security contract integrated

Every push and pull path authorised

Replica identity and generation verified

Operation identity and content binding verified

Atomic acceptance verified

Concurrent sequence allocation verified

Exact revision arithmetic verified

Conflict planning verified

Protected key-envelope namespaces verified

Distinct replication checkpoints verified

Causal ordering and dependencies verified

Ledger non-duplication verified

Financial application idempotency verified

Selective replication authority verified

Partial replica completeness verified

Encrypted operation integrity verified

Resumable transfers verified

Offline authority and revocation verified

Peer-to-peer and federation verified

Convergence guarantees verified

Power-loss and interrupted execution recovery verified

Backup restoration verified

Safe retention and compaction verified

Resource budgets and failure isolation verified

Legacy migration and compatibility verified

Downstream consumers reconciled

Individual file contracts completed

Machine-readable contracts reconciled

Performance measured

Required tests and CI passed

No unresolved critical or high-severity release blockers

Manual review checklist. Selecting an item does not establish technical verification.

### 95\. Current readiness assessment

| Assessment                                        | Status                  |
| ------------------------------------------------- | ----------------------- |
| Existing crate identified                         | Verified                |
| Existing manifest inspected                       | Verified                |
| Existing crate entry point inspected              | Verified                |
| Existing conflict implementation inspected        | Verified                |
| Existing synchronisation implementation inspected | Substantially inspected |
| Existing persistent records identified            | Verified                |
| Critical source-level defects identified          | Verified                |
| Tenancy dependency identified                     | Verified                |
| Ledger-core entry point inspected                 | Verified                |
| Repository governance inspected                   | Partial                 |
| Expanded architecture                             | Proposed                |
| Documentation architecture                        | Specified               |
| Normative invariants                              | Proposed                |
| Individual file contracts                         | Pending                 |
| Complete database transaction audit               | Pending                 |
| Complete gateway and runtime audit                | Pending                 |
| Complete ADR reconciliation                       | Pending                 |
| Local security contract integration               | Pending                 |
| Existing tests executed                           | No                      |
| New implementation completed                      | No                      |
| Repository modifications                          | None                    |
| D4 design readiness                               | Not certified           |
| Production readiness                              | Not established         |

### 96\. Final architectural position

The existing crate shall remain:

```text
rust/crates/platform/offline-sync/
```

With its existing package identity:

```text
vimbai_service_offline_sync
```

Its authoritative master documents shall be:

```text
OFFLINE-SYNC-DESIGN.md
OFFLINE-SYNC-CONTRACT.md
```

The relationship between Vimbai's infrastructure components shall remain clear.

BooksDefines and contains independent Books.

Ledger-coreProtects authoritative financial truth.

AccountingProcesses accounting semantics.

SecurityProtects information, operations and authority.

IdentityAuthenticates people, devices and services.

TenancyEstablishes institutional boundaries.

Access-controlDetermines applicable permissions.

Offline-syncReplicates and reconciles authorised information.

DatabaseDurably persists authoritative state.

ApplicationCoordinates authoritative components.

Vimbai Offline Sync shall ultimately enable Vimbai to operate across devices, networks, institutions and generations without sacrificing financial correctness, privacy, institutional sovereignty or recoverability.

Vimbai must be offline-first by architecture—not an online application that temporarily caches information when connectivity disappears.

### Repository verification disclosure

This design is grounded in the actual repository at commit `d206a3251edeb5e0460f21a07d87b6a4b502f9c6`.

I retrieved the existing synchronisation and conflict source in successive ranges, although a small portion of the combined synchronisation output was truncated. I also inspected the relevant tenancy access implementation, ledger-core entry point and opening repository governance requirements.

The complete downstream consumer audit, database transaction verification, remaining governance and ADR inspection, and local security contract reconciliation remain outstanding.

The expanded directory structure, protocol choices, contracts and documentation are proposed designs. The individual supporting documents have been specified here, not separately created in the repository. No source files were modified and no tests were executed.

The immediate priority should be correcting the verified existing synchronisation defects before expanding into advanced distributed replication.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 093 implementation handoff reconciliation.** Resolve pending original operations under their own Book/profile evidence, never retag them onto a Company Book. See [operation contracts](../../../../review/BATCH-093-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-093-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 092 implementation handoff reconciliation.** Offline terms or payment hints remain provisional and cannot establish debt or apply funds. See [operation contracts](../../../../review/BATCH-092-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-092-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 088 reconciliation.** Persist original local and wire digests before offering, and preserve both across migration. See [state model and fault oracle](../../../../review/BATCH-088-HUSTLE-STATE-AND-FAULT-ORACLE.md).

**Batch 087 implementation handoff reconciliation.** Preserve immutable admission receipt lineage and original scope through restore and resume. See [operation contracts](../../../../review/BATCH-087-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-087-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 086 implementation handoff reconciliation.** Commit draft and receipt atomically and resolve uncertain outcomes via original identity. See [operation contracts](../../../../review/BATCH-086-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-086-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 085 implementation handoff reconciliation.** Use explicitly negotiated inert draft capability and current authorization; unsupported peers remain queued. See [operation contracts](../../../../review/BATCH-085-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-085-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 082 implementation handoff reconciliation.** Draft copies and transport acknowledgement do not authorize immutable allocation. See [operation contracts](../../../../review/BATCH-082-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-082-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 081 implementation handoff reconciliation.** Offline schedule intentions remain provisional and must revalidate evidence and open period online. See [operation contracts](../../../../review/BATCH-081-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-081-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 080 implementation handoff reconciliation.** An offline accrual or reversal intent is not authorization or durable financial state. See [operation contracts](../../../../review/BATCH-080-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-080-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 078 implementation handoff reconciliation.** Offline forecast drafts cannot overwrite or become authoritative by sync acknowledgement. See [operation contracts](../../../../review/BATCH-078-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-078-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 074 implementation handoff reconciliation.** Offline lease evidence remains provisional; on reconnect recheck scope, eligible period and original result identity. See [operation contracts](../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 073 implementation handoff reconciliation.** Offline allowance or write-off proposals remain provisional; reconnect requalifies permissions, evidence cut and original operation. See [operation contracts](../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 072 implementation handoff reconciliation.** Offline import stages immutable drafts; use stable identity with reauthorization on reconnect and prohibit duplicate Ledger impact. See [operation contracts](../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 071 implementation handoff reconciliation.** Allow eligible local draft, but no shared custody issue or remittance proof from an offline acknowledgement. See [operation contracts](../../../../review/BATCH-071-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-071-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 070 implementation handoff reconciliation.** Offline proposals and old rates are provisional; resolve source-independent original identities after fresh access and evidence checks. See [operation contracts](../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 069 implementation handoff reconciliation.** Offline work drafts and observed progress remain provisional; reconnect checks current scope and stable operation identities before effect. See [operation contracts](../../../../review/BATCH-069-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-069-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 068 implementation handoff reconciliation.** Offline proposals cannot authoritatively drive due slots; use original scoped key plus fresh authority on reconnection. See [operation contracts](../../../../review/BATCH-068-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-068-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 067 implementation handoff reconciliation.** Offline proposal and bank/provider events remain provisional until authoritative original-id admission and revalidation. See [operation contracts](../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 066 implementation handoff reconciliation.** Queue proposals only while offline and requalify each Book separately; replay original scoped outcomes, not opposite-side substitutes. See [operation contracts](../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 065 implementation handoff reconciliation.** Offline donor intents remain provisional; resolve original scoped identity with fresh permissions and restriction versions on reconnect. See [operation contracts](../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 064 implementation handoff reconciliation.** Capture provisional amendment evidence offline with stable operation identity; reconnect rechecks scope and exact cut before mutation. See [operation contracts](../../../../review/BATCH-064-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-064-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 062 implementation handoff reconciliation.** Retry item or draft identity exactly under current scope; durable local capture never means uploaded, reviewed, paid or posted. See [operation contracts](../../../../review/BATCH-062-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-062-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** Offline drafts cannot close or reopen a fiscal period; stale queued write must not be admitted after reconnection solely on old evidence. See [operation contracts](../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 060 implementation handoff reconciliation.** Distinguish existing local records from new managed sync; expiry or uncertain commercial state does not delete or truncate authorized local data. See [operation contracts](../../../../review/BATCH-060-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-060-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 059 implementation handoff reconciliation.** Offline disposal can draft but not retire, post or allocate from stale authority; reconnect checks original IDs and cut. See [operation contracts](../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Offline recording stays provisional; authenticate current access and resolve outcome by original scope, identity and digest. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** Keep receipt drafts provisional; reconnect uses exact operation identity, fresh permission and eligible quote/cut checks. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 056 implementation handoff reconciliation.** Allow offline drafts but do not reserve shared capacity from stale state; after uncertain outcome retry via exact operation lookup. See [operation contracts](../../../../review/BATCH-056-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-056-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** Offline evidence draft is not provider action or approved correction. Validate current scope and original owner result before any replay. See [operation contracts](../../../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Local tender intent is provisional. Reconnect with current authority and exact original intent; never automatically initiate mobile payment or reapply accepted cash. See [operation contracts](../../../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Resolve pending intent at current authority on reconnect; original IDs/digests survive restart. Never restore an already consumed advance as fresh capacity. See [operation contracts](../../../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Offline fulfillment capture is provisional, needs current scope/epoch, and resolves original owner results before eligible retry. See [operation contracts](../../../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** Preserve original stage identities and immutable manifests across reconnect and failover; delayed current-authority checks never reactivate retired writers. See [operation contracts](../../../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** Freeze and preserve original observation identity, site and cut across reconnect; stale or unresolved live admission cannot be bypassed by reissuing. See [operation contracts](../../../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Retain per-owner original identity for offline receipt/inspection intents and require live authority at admission. No automatic approval or journal from transport. See [operation contracts](../../../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Recover encrypted drafts using original intent and current scope/generation. An accepted transport message cannot imply a returned unit or an issued note. See [operation contracts](../../../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Carry accepted snapshot and later authorized recovery delta separately. Successor device activation requires authoritative source-generation fence; preserve the original pending intent and resolve it before an eligible replay. See [operation contracts](../../../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Restored drafts remain provisional and require a current owner fence and resolution by original scoped operation identity. Restoring is not promotion. See [operation contracts](../../../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Carry exact day/context, original intent and current device authority across restart and reconnect. Local review and forwarding are separate from immutable accepted close. No generic success or conflict may license a resubmission. See [operation contracts](../../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 044 implementation handoff reconciliation.** Stable origin, Book, device generation, receipt and current scope survive restart and reconnect. Generic conflict, transport success or old cached membership cannot certify application. See [operation contracts](../../../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 101 reconciliation.** Keep scoped local draft, transport, and verified Ledger effects independent through retries and revocation. See [depth review](../../../../review/BATCH-101-READINESS-DEPTH.md).

**Batch 105 reconciliation.** Requalify current enrollment, appropriate grants and versioned conflict policies independently of imported delivery records. See [depth review](../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md).

**Batch 107 reconciliation.** Protected callbacks and queued operations retain original scope, are fenced after session/Book changes, and never claim posting from generic sync. See [depth review](../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md).

**Batch 111 reconciliation.** Require original staged identity, current authority, durable confirmation and separately qualified replica apply. See [depth review](../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md).


# Ownership

This file owns offline replica and reconnection architecture.

# Does not own

This file does not own identity authentication, actor permissions, custody or authoritative posting.

# Invariants

Revision 75 source evidence: Pinned source rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md (blob 1dab8ded10d8c311f8e9330ede3221a754625a1c): Existing Sync keeps recipient-specific wrapped key and pending membership. The pinned source accepts signed-in caller's pending invitation.

Required behavior: Keep new invitation communication separate and add explicitly scoped resume/idempotency semantics rather than assuming old behavior is atomic or invite links public.

Revision 73 source evidence: Pinned source rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md (blob 1dab8ded10d8c311f8e9330ede3221a754625a1c): Pinned legacy writer recognizes five tokens and prior handoff protects historical metadata and generation.

Required behavior: Negotiate explicit profile round trip from create to restore, preserving original tier, history and current authorization separately.

Revision 66 source evidence: Pinned source rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md (blob 1dab8ded10d8c311f8e9330ede3221a754625a1c): The master defines five progress stages and prohibits in-place rewind of authoritative progress.

Required behavior: Use ordered stage evidence per generation and scope; separated restore staging and authority activation protect both queued work and owner receipts.

Revision 49 source observation at 2187ba166dcc (blob 1dab8ded10d8c311f8e9330ede3221a754625a1c): Compiled sync and conflict modules coexist with this design.

Proposed protected behavior: Keep transport, provisional local state and owner-confirmed financial effects separate.

Revision 39 source observation at 2187ba166dcc (blob 1dab8ded10d8c311f8e9330ede3221a754625a1c): Existing sync implementation records Book tier and sync state separately from platform commerce.
Proposed protected behavior: Retain original draft identity and source on denied service dispatch, surface suspended service without discarding authorized local capability.


Revision 90: preserve legacy push counts and pull shapes while introducing a separately versioned protected contract. Each operation record carries Book scope, origin device generation, immutable operation ID, canonical payload digest, base revision and predecessor references. Transport receipt, durable intake, applied owner receipt and reconciled checkpoint are distinct types.
Protected intake: accept(scope, generation, operation_id, digest, expected_revision) returns Stored(receipt), Duplicate(same receipt), Conflict, Deferred, Denied, or Unknown. Validate authority before preserving protected payloads. Retry by original key. Issue owner application separately after current authority and preconditions; resolve uncertain application against the original effect owner before replay.
Cursor update: compare-and-set(scope, partition, selection_revision, generation, prior_revision, cut, proof_set). Cut must cover a contiguous qualified prefix at its specific grade. A filtered cursor cannot advance an unfiltered stream, and a received cut never promotes applied by itself. Eligibility to replay protected intent requires the relevant owner receipt and current policy.
Rollout: observe existing identifiers, then introduce compatibility reader and shadow intake/checkpoint evaluation without extra effects. Run interruption and independent authority tests before enabling scope-by-scope. Replacement installs snapshots into staging and activates with a new generation only after verified scope, coverage and retained unsynced lineage. Rollback changes routing, not receipt history.
Observed pinned source `rust/crates/platform/offline-sync/src/conflict.rs:147` (`/// Decide a batch of claims against what the Book holds, in order, without writing anything.`): Existing claim planning is documented as deciding the held Book state before writing anything.

Reconciliation rule: Expose proposed administrative record revisions separately from durable applied records; a planned batch does not qualify as completed sync.

# Integration

```text
authorized commercial entitlements and capability resolution
   ↓
scoped entitlement and capability resolution
   ↓
authorized Book, service and domain consumers
```

# Scalability

No semantic limit is imposed on Book profiles, plan revisions or capability registrations. Use explicit memory and work budgets.

# Determinism

Freeze effective and recorded cuts, units, source versions and stable ordering.

# Resource safety

Use bounded native Safe Rust concurrency and no external waits under write locks.

# Errors

Distinguish unknown effect, stale revision, conflicting operation key, incomplete evidence and refusal.

# Serialization

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Versioned scoped IDs and effective/revision cuts. Preserve exact decimal strings with their currency or time unit, and explicit missing and withheld states where applicable.

# Testing

File-specific proposed acceptance (NotRun): Stationery note revision 4 is held and planning proposes revision 5; show proposed 5 and durable 4 until separately recorded acceptance exists.

Proposed acceptance IDs OF01, OF02, OF04, OF07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs ME07, ME08, ME11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

DBX05 (NotRun): Compaction is requested while a retained incremental backup and admissible replica depend on an old tombstone. Expected: Dependency blocks removal; once legitimately expired, a stale replica requires rebootstrap rather than resurrecting data. DBX12 (NotRun): Restore generation A after its authority was revoked, while B is live; attempt activation of recovered generation C. Expected: A never resumes writes. C needs fresh authority and atomic generation change; exactly one active writer remains. DBX13 (NotRun): Deliver durable receive evidence for sequences 1 and 3, with no verified/application evidence for 2. Expected: Received contiguous progress is 1; preserve explicit gap. No applied or reconciled progress is inferred. DBX14 (NotRun): Worker A expires, worker B claims and resolves the operation; delayed A attempts to advance progress. Expected: Stale fence is rejected; B's outcome remains unchanged and only one owner effect exists.

BK73-07 (NotRun): Run all five legacy tiers on old client and receive missing, null, unknown and conflicting classification on the new path. Expected: Legacy ABI preserves exact supported values. New reader rejects or presents unresolved rather than silently defaulting any ambiguity to Personal. BK73-09 (NotRun): Open an archived Book with eligible read access but a revoked former member or writer is named in the package. Expected: History may stage read-only; current authoritative membership and writer fence are never inherited. BK73-15 (NotRun): An authorized offline device stages profile/change data and receives a stale version during reconnect. Expected: Keep draft and exact original identity; revalidate profile, schema and current membership before activation.

IN75-02 (NotRun): A sender wants to invite someone not yet registered or not eligible for the current wrapped-key flow. Expected: Do not pretend legacy invite is created. New onboarding is explicit pending until recipient verification and qualified owner/key flow succeed. IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden. IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.

Revision 90 proposed acceptance register. Design cases are not baseline Rust tests.
SY90-01 (NotRun). Given Apply an original Book operation, then retry it with matching and changed payloads. Expected: Matching ID and digest returns the original receipt; changed digest is rejected. No second effect is committed.
SY90-02 (NotRun). Given Replica B lacks range 4–6 and has observed range 7–8. Expected: Fetch permitted dependencies and missing intervals. Prefix remains at 3 until 4–6 are qualified; 7–8 do not reset the cut.
SY90-03 (NotRun). Given Power fails after item 1 is stored in a two-item push but before batch response. Expected: Lookup both original IDs. Item 1 returns its durable acceptance; item 2 remains absent or pending according to evidence, not implicitly accepted.
SY90-04 (NotRun). Given A receiver downloads one page, loses power, and resumes with a changed selection. Expected: Reject old cursor for changed selection, retain verified original position and require a new scoped baseline. No hidden skipped rows.
SY90-05 (NotRun). Given A worker offers applied position 8 while a required receipt at 7 is missing. Expected: Applied remains at 6; received can be 8. A competing stale checkpoint revision cannot advance either counter.
SY90-06 (NotRun). Given Two devices edit the same base using equal wall times and disconnected causal histories. Expected: Classify concurrent or unknown according to evidence. No timestamp winner or duplicate posting.
SY90-07 (NotRun). Given An update arrives against a deleted item and a previously approved merge. Expected: Preserve tombstone; report changed base and require new decision rather than recreate.
SY90-08 (NotRun). Given Two inventories have equal counts but differ in one stable identity. Expected: Return a divergent range and require scoped repair. Do not accept complete replica or advance application cursor.
SY90-09 (NotRun). Given A selective replica is missing a mandatory permission-bound document. Expected: Show incomplete and block dependent work without revealing restricted fields; independent covered work proceeds.
SY90-10 (NotRun). Given Restore a valid snapshot whose source device was revoked, with one unsent replacement-device draft. Expected: Restore can be validated but cannot inherit write authority. Preserve the legitimate local draft and activate only under current authorization and a new generation.
SY90-11 (NotRun). Given Power fails after owner commit and before Sync records the result. Expected: Recover original key and retrieve matching owner proof; one effect, one immutable receipt, no second posting.
SY90-12 (NotRun). Given A retry receives a previously stored entry but an uncertain Book sequence update. Expected: Return known per-item intake; don't infer entire batch finality. Reconcile sequence against verified rows and durable cut.


---

[Original pinned companion retained verbatim above.]


---

## Revision 49: scoped replica and effect protocol

**Admission and framing.** Register supported profile/version separately from legacy tier. Each protected push envelope binds schema, actor, tenant, Book, device, writer epoch, replay key, sequence, predecessor version, canonical payload digest and authenticated ciphertext context. Authoritative admission resolves active membership and qualified lease at current policy cut; an invitation, key possession, previous session or backup is insufficient. A trusted owner clock is required when expiry matters; rollback, unusable clock evidence or unverified generation prevents protected writes. Device clock may order local presentation but cannot extend or replace authorization.

**Stage and apply.** Persist contiguous verified prefix with checkpoint; replay exact original returns the authorized receipt, changed bytes conflict, future sequence returns last eligible prefix. A transport ACK proves only that transport milestone. Offline content remains local or provisionally received until independently qualified owner receipt. Use strict version checks and atomic effect/receipt; no financial LWW, append-only bypass or inferred authorization from payload labels. Untyped/unsupported operations produce explicit refusal; certified draft merge only where policy permits and preserve both inputs. Reverse financial effects using authorized linked corrections. If owner response is lost after dispatch, first look up original identity, then safely resume same bytes only under owner-supported idempotency. Never use a new key or label Unknown as abort. Stream budgets defer with exact checkpoint; no unbounded backlog or remote waiting under local mutation locks.

**Pull, recovery and release.** Bind cursor to scope, current actor generation, allowed projection and verified source cut. Discard stale session/window responses and require authenticated resnapshot on lost interval. Tombstones and security epochs survive migration and restore. Verify snapshot bytes, allowed subset and complete cut independently before replacing local projection. Recovered data stays read-only until a separate approved new writer epoch fences earlier writers. If revoked while queued, safely quarantine or retain original evidence as policy permits, but do not retry until separately authorized. Keep legacy interfaces and original IDs without treating earlier tier or response labels as protected proof. OF01–OF12 describe synthetic acceptance, not implemented guarantees.


### Revision 66: Recovery evidence

Pinned source rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md (blob 1dab8ded10d8c311f8e9330ede3221a754625a1c): The master defines five progress stages and prohibits in-place rewind of authoritative progress.

Proposed: Use ordered stage evidence per generation and scope; separated restore staging and authority activation protect both queued work and owner receipts.

Acceptance: DBX05 (NotRun): Compaction is requested while a retained incremental backup and admissible replica depend on an old tombstone. Expected: Dependency blocks removal; once legitimately expired, a stale replica requires rebootstrap rather than resurrecting data. DBX12 (NotRun): Restore generation A after its authority was revoked, while B is live; attempt activation of recovered generation C. Expected: A never resumes writes. C needs fresh authority and atomic generation change; exactly one active writer remains. DBX13 (NotRun): Deliver durable receive evidence for sequences 1 and 3, with no verified/application evidence for 2. Expected: Received contiguous progress is 1; preserve explicit gap. No applied or reconciled progress is inferred. DBX14 (NotRun): Worker A expires, worker B claims and resolves the operation; delayed A attempts to advance progress. Expected: Stale fence is rejected; B's outcome remains unchanged and only one owner effect exists.

### Revision 66: Checkpoint and replica recovery protocol

Use a key `(tenant, book, stream, replica_id, generation, authority_epoch, stage)`; the value records the contiguous position plus any sparse receipt evidence, expected prior version, payload/digest version, and applicable owner receipt. The wire field for a device or worker claim cannot be reused as the logical operation ID.

Receive and verify records under one fixed scope; then submit to the owning domain using the original operation identity. Persist new contiguous progress with the corresponding durable stage receipt. If retention removed authoritative lookup history, return a recovery-horizon error and reconcile or rebootstrap rather than blindly reapply. A pending transfer and an unknown commit are distinct states. Do not infer application from verification or posting from application.

During recovery, open only a read-only isolated replica under current access rules. Preserve the old scope/cut and pending operations as historical evidence; never copy the old active fence. Re-evaluate with current authority and storage, assign a new generation and activate only after confirming that exactly one writer generation can commit. Old generation and applied-result records remain queryable only through valid scope. One sync peer acknowledging a message is not proof that a domain mutation happened.

Roll out protocol additions as a capability version. Legacy clients keep their existing response schema, but cannot authorize protected semantics they do not negotiate. Synthetic replay/concurrency/restore cases DBX01, DBX04, DBX05 and DBX12–14 are not implemented or run by this documentation package.


### Revision 73: Book identity and authority evidence

Pinned source rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md (blob 1dab8ded10d8c311f8e9330ede3221a754625a1c): Pinned legacy writer recognizes five tokens and prior handoff protects historical metadata and generation.

Proposed: Negotiate explicit profile round trip from create to restore, preserving original tier, history and current authorization separately.

Acceptance: BK73-07 (NotRun): Run all five legacy tiers on old client and receive missing, null, unknown and conflicting classification on the new path. Expected: Legacy ABI preserves exact supported values. New reader rejects or presents unresolved rather than silently defaulting any ambiguity to Personal. BK73-09 (NotRun): Open an archived Book with eligible read access but a revoked former member or writer is named in the package. Expected: History may stage read-only; current authoritative membership and writer fence are never inherited. BK73-15 (NotRun): An authorized offline device stages profile/change data and receives a stale version during reconnect. Expected: Keep draft and exact original identity; revalidate profile, schema and current membership before activation.


### Revision 75: Recipient and condition evidence

Pinned source rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md (blob 1dab8ded10d8c311f8e9330ede3221a754625a1c): Existing Sync keeps recipient-specific wrapped key and pending membership. The pinned source accepts signed-in caller's pending invitation.

Proposed: Keep new invitation communication separate and add explicitly scoped resume/idempotency semantics rather than assuming old behavior is atomic or invite links public.

Acceptance: IN75-02 (NotRun): A sender wants to invite someone not yet registered or not eligible for the current wrapped-key flow. Expected: Do not pretend legacy invite is created. New onboarding is explicit pending until recipient verification and qualified owner/key flow succeed. IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden. IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.

## Rev167: Offline Sync file-level implementation readiness

The pinned map contains 899 Rust paths. This overlay adds the remaining 680 colocated contracts and preserves original source and design content. [Acceptance and compatibility](OFFLINE-SYNC-ACCEPTANCE-167.md) documents the qualified boundary; new acceptance is NotRun. Legacy implementation remains unchanged. No source or workflow changed.
