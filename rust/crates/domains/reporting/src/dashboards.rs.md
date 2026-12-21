# dashboards.rs design contract

**Contract:** TRUST7-070 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/dashboards.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind each number to scoped source cut and coverage; missing not zero.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DashboardCoverageIncomplete stays labelled incomplete. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-070-A1

Confirmed empty interval and unavailable period are observably distinct. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Mark static dashboard layouts as layouts

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `686d3b5c1c67be7db0ef6f96f0e08d551f130208`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Reporting owns display definition and compatible render; upstream services own data facts.

**Typed input and preconditions:** DashboardRevision, BookScope, snapshot, WidgetVersions and access policy.

**Required result:** Preserve baseline layout outputs; add independently scoped computed widgets with source cut and per-widget availability. Qualified totals require complete evidence and matching units.

**Failure/no-effect boundary:** Missing, restricted and unavailable widgets cannot be rendered as financial zero. Mismatched cuts prevent combined totals.

**Acceptance cases (NotRun):**

- B104-22-A: Custom widget layout round-trips without requesting analytics or implicitly publishing a report.
- B104-22-B: One widget load fails: a dependent total is Unavailable rather than a partial sum presented as complete.


## Dashboard placeholders versus posted and pending totals

### Ownership

This file owns scoped rendering of qualified dashboard measures and coverage.

### Does not own

This file does not own classifying accounting transactions or creating posting evidence.

### Invariants

Legacy load_dashboard returns fixed placeholder widgets; displayed nils are not measured zero. Protected cards show authoritative posted and pending measures separately, retaining exact source and entity identity evidence even when totals tie.

### Integration

~~~text
Qualified accounting measures, source identities and projection policy
   ↓
Dashboard placeholders versus posted and pending totals
   ↓
Dashboard and reporting review
~~~

### Scalability

Page measures against one entity and cutoff; partial coverage cannot assert complete totals.

### Determinism

Pin widget definition, approved source cut and receipt classification.

### Resource safety

Render only authorized cards and disclose no count or placeholder substitution for denied data.

### Errors

MeasureNotEvaluated, SourceEntityMismatch, CoverageIncomplete.

### Serialization

Widget ID, entity/cutoff, exact Money and verified/pending state with coverage reason.

### Testing

**Proposed; NotRun.** USD 100 posted plus separate USD 25 pending, never USD 125 posted. Swapped equal-value journals fail verification.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/dashboards.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/reporting/REPORTING-DESIGN.md` line 1577; direct owner-local child documentation verified: dashboard_registry.rs, dashboard_definition.rs, dashboard_instance.rs, dashboard_context.rs, layouts/mod.rs, profiles/mod.rs, data/mod.rs, lifecycle/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Dashboard root preserves source cut, report/card identity and recorded coverage metadata without rendering or deciding audience permission.

Proposed acceptance (NotRun): Two synthetic dashboard descriptors share title and first-page count; one has an incomplete cut and the other completed-reference coverage. Reader displays separate statuses and does not render.

Named existing case: `rust/crates/domains/reporting/REPORTING-ACCEPTANCE-155.md#f` (NotRun).

### Ownership

This file owns the dashboards module surface contract for Reporting `dashboards`. The planned target `src/dashboards/mod.rs` appears in the [pinned master](../REPORTING-DESIGN.md) at source line 1577.

### Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

### Invariants

Document or dashboard presentation cannot alter exact underlying facts, provenance or sign; visible rounding is marked separately. Preserve approved structured mapping, accessibility and privacy for each output. Expose only declared child interfaces: `dashboard_context.rs`, `dashboard_definition.rs`, `dashboard_instance.rs`, `dashboard_registry.rs`, `data/`, `layouts/`, `lifecycle/`, `profiles/`. Import does not render, publish, transmit or grant access. Keep the [existing flat module](dashboards.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
pinned composed dataset and authorized presentation profile
   ↓
dashboards module surface
   ↓
rendered report, dashboard or interchange artifact
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

### Scalability

No semantic limit is imposed on eligible dashboards module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `FormatUnsupported`, `DataMappingMissing`, `CoverageIncomplete`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `ArtifactId`, `DatasetSnapshot`, `TemplateEdition`, `Locale`, `FormatEdition`, `CanonicalValueRef`, `RenderedRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [F](../REPORTING-ACCEPTANCE-155.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
