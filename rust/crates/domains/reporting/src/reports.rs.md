# reports.rs design contract

**Contract:** TRUST7-073 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/reports.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Freeze exact authorized source cut, period, chart and policy; issue reproducible evidence without restating history.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReportCutUnavailable cannot certify total. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-073-A1

Two equal-input runs match; later journal cannot mutate first issued view. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Keep compatibility echoes apart from publication

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `15ad171a4c4b1b28b2b6eff6e0dcb8dbc22833f1`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Reporting composes publication; Documents owns actual bytes.

**Typed input and preconditions:** Scoped Request, ReportDefinitionRevision, ReportRevision, SnapshotReceipt, render profile and approval policy.

**Required result:** Keep legacy generate/schedule response fields; qualified export exposes only manifest-approved readback-verified bytes. Snapshot and render profile determine immutable artifact identity.

**Failure/no-effect boundary:** Legacy request echo cannot be evidence. Mixed cuts or render failures leave publication absent, with no accessible staged artifact.

**Acceptance cases (NotRun):**

- B104-19-A: Legacy active schedule response produces no durable occurrence or protected publication.
- B104-19-B: Source advances during render: the result remains pinned to the admitted cut or refuses, never mixing both cuts.


## Preview generation requires an acyclic definition and completed render

### Ownership

This file owns report preview generation and qualification of its produced artifact.

### Does not own

This file does not own ledger interpretation, approval, issuance or dispatch.

### Invariants

Legacy generated returns a placeholder URL and no document. Protected preview validates the pinned report definition and rejects dependency cycles before accessing data; successful preview carries immutable definition and artifact references but no approval.

### Integration

~~~text
Validated report definition, authorized input references and selected scope
   ↓
Preview generation requires an acyclic definition and completed render
   ↓
Preview UI and owner review
~~~

### Scalability

Bound definition graph and render budgets; resource exhaustion is not an empty verified result.

### Determinism

Pin definition revision, graph order and supplied cutoff; retry does not mint a new approved edition.

### Resource safety

Reject protected preview before source reads on invalid definition scope; keep unpublished artifacts inaccessible.

### Errors

DependencyCycle, DefinitionUnqualified, PreviewIncomplete.

### Serialization

Definition/revision, scoped input cut, artifact identity and preview state; keep unsupported legacy URL unqualified.

### Testing

**Proposed; NotRun.** An acyclic draft renders preview but not approval. A-to-B-to-A rejects before any source read and produces no artifact.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/reports.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/reporting/REPORTING-DESIGN.md` line 940; direct owner-local child documentation verified: report_request.rs, report_identity.rs, report_instance.rs, report_registry_binding.rs, generation/mod.rs, composition/mod.rs, lifecycle/mod.rs, retrieval/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Report root preserves report identity, edition, generation, lifecycle and retrieval descriptors as distinct administrative evidence; static catalogue import does not render, publish or retrieve protected content.

Proposed acceptance (NotRun): Two fictitious report records share title but one stores earlier edition and missing artifact pointer, the other newer completed-reference edition. Reader separates them and never assembles or publishes an artifact.

Named existing case: `rust/crates/domains/reporting/REPORTING-ACCEPTANCE-155.md#b` (NotRun).

### Ownership

This file owns the reports module surface contract for Reporting `reports`. The planned target `src/reports/mod.rs` appears in the [pinned master](../REPORTING-DESIGN.md) at source line 940.

### Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

### Invariants

Pin scope, cutoff and source coverage. NotRun, incomplete, measured zero and complete empty are distinct; never output qualified complete totals from a partial query. Permission and policy filters apply before selection or paging. Expose only declared child interfaces: `composition/`, `generation/`, `lifecycle/`, `report_identity.rs`, `report_instance.rs`, `report_registry_binding.rs`, `report_request.rs`, `retrieval/`. Import does not render, publish, transmit or grant access. Keep the [existing flat module](reports.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified immutable datasets and authorized query
   ↓
reports module surface
   ↓
composed report candidate
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

### Scalability

No semantic limit is imposed on eligible reports module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `CoverageIncomplete`, `SourceUnavailable`, `CursorMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `ReportId`, `RunId`, `Scope`, `SourceSnapshot`, `Cutoff`, `Quality`, `Cursor`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [B](../REPORTING-ACCEPTANCE-155.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/reporting/src/reports.rs` to the master-planned future façade `rust/crates/domains/reporting/src/reports/mod.rs` (master `rust/crates/domains/reporting/REPORTING-DESIGN.md:940`). The current flat module remains the single active implementation. Current source SHA-256: `9bf3cab4d4b507925274db7e76f90062e243aafe19af13efae8dd5f71a0497ee`, predecessor design SHA-256: `2c3f42f7aa96746228289f807b418267b15bc1b8ca9d2278b77c80010165930e`. The current owner contract describes: Freeze exact authorized source cut, period, chart and policy; issue reproducible evidence without restating history.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 4 of 4 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `reports.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `generate_report` (L65), `schedule_report` (L87).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
reports flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`report_request.rs.md`](reports/report_request.rs.md) (SHA-256 `a96fd66a0b308e0cc3ea3d3230057152df81930fb75cad04a7e171425f349c1c`).
- [`report_identity.rs.md`](reports/report_identity.rs.md) (SHA-256 `f9f39eaf7f6a2b026c9fdcdd3aa6b3dbf4da7271027e08646268be402cbece3f`).
- [`report_instance.rs.md`](reports/report_instance.rs.md) (SHA-256 `bf3be7c95113d0e1ec2c0c22115f41bfe17c37aa394ab3d2acb0e566fa81bbe2`).
- [`report_registry_binding.rs.md`](reports/report_registry_binding.rs.md) (SHA-256 `7d7814a1ad9cd042f18c58929633e8e7d8edbe2f138f8bd653c86ab8a81ee3bd`).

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

**Proposed EXT142-FACADE-9247 (NotRun).** Compare the pinned `generate_report` declaration at source line 65 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_generated_report_says_what_was_asked_for_and_no_more`, `the_file_address_is_the_placeholder_the_service_always_returned`, `a_report_over_no_period_is_refused`, `a_schedule_answers_active_with_the_moment_it_was_recorded`, `a_moment_is_read_from_the_request_rather_than_a_clock` No source migration, build, or runtime acceptance was performed.
