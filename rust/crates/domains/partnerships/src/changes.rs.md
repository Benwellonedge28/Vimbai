# changes.rs design contract

**Contract:** TRUST9-064 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/changes.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Stage partnership changes against exact predecessor and authorized source and verify durable write before issuing current facts.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PartnershipChangeStale prevents double successor. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-064-A1

Two changes based on same expected revision produce at most one winning version. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Partner-change effectiveness versus settlement

### Ownership

This file owns authorized predecessor/successor and a separately qualified settlement view.

### Does not own

This file does not own valuation approval, finance execution or ledger posting.

### Invariants

Keep legacy settle_change response separate from protected effects: status alone verifies nothing. An approved change binds exact predecessor, successor, required approvals and effective date; a later retirement payment cannot make an unapproved change effective. On the effective view show the selected agreement revision; qualified monetary closure also needs complete scoped application evidence.

### Integration

~~~text
Approved agreement transition and settlement observations
   ↓
Partner-change effectiveness versus settlement
   ↓
Partner register and Accounting intake
~~~

### Scalability

Page by predecessor history and fixed cutoff, without using recent displayed status as source.

### Determinism

Time of approval, effective cutoff, predecessor and original operation identify the outcome independently of query order.

### Resource safety

Use guarded transition writes and append corrections; never overwrite the previous effective agreement.

### Errors

ChangeNotAuthorized, StalePredecessor, SettlementUnverified.

### Serialization

Transition and agreement revision IDs, approval reference, effective date, application receipt references.

### Testing

**Proposed; NotRun.** A payment received July 1 for an unapproved transfer does not change June or July ownership. After proper approval, effective register and monetary closure remain separately evidenced.


## Reconciled future split — documentation only (NotRun)

The pinned active flat source `rust/crates/domains/partnerships/src/changes.rs` remains the sole current module. A nested `mod.rs` is a future plan only; no parallel module or source relocation is authorized. Preserve existing exports and all predecessor bytes.

Exact owning plan: [rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md:927](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md#L927).

Inert owner-local facade preserves original partnership change, agreement edition, supplied review and historical outcome descriptors rather than ownership changes. Import changes no financial or authority state. Exact direct Rust planned child contracts: change_registry.rs, change_reference.rs, change_type.rs, change_status.rs, effective_date.rs, change_plan.rs, admission/mod.rs, retirement/mod.rs, death/mod.rs, withdrawal/mod.rs, other/mod.rs.

Exact direct child contracts: `rust/crates/domains/partnerships/src/changes/admission/mod.rs.md`, `rust/crates/domains/partnerships/src/changes/change_plan.rs.md`, `rust/crates/domains/partnerships/src/changes/change_reference.rs.md`, `rust/crates/domains/partnerships/src/changes/change_registry.rs.md`, `rust/crates/domains/partnerships/src/changes/change_status.rs.md`, `rust/crates/domains/partnerships/src/changes/change_type.rs.md`, `rust/crates/domains/partnerships/src/changes/death/mod.rs.md`, `rust/crates/domains/partnerships/src/changes/effective_date.rs.md`, `rust/crates/domains/partnerships/src/changes/other/mod.rs.md`, `rust/crates/domains/partnerships/src/changes/retirement/mod.rs.md`, `rust/crates/domains/partnerships/src/changes/withdrawal/mod.rs.md`.

Original acceptance reference: `rust/crates/domains/partnerships/PARTNERSHIPS-ACCEPTANCE-165.md#p04`. Proposed isolated fixture (NotRun): Two fictional change requests share title but distinct original case IDs and one missing outcome receipt. Reader lists both without transferring interest.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the changes module surface contract for Partnerships `changes`. The planned target `src/changes/mod.rs` appears in the [pinned master](../PARTNERSHIPS-DESIGN.md) at source line 927.

### Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

### Invariants

Receipt or valuation does not confer title; apply only the approved scope at valid time. Prior edition and pending disputes stay visible. Expose the mapped local interfaces: `admission/`, `change_plan.rs`, `change_reference.rs`, `change_registry.rs`, `change_status.rs`, `change_type.rs`, `death/`, `effective_date.rs`, `other/`, `retirement/`, `withdrawal/`. Merely importing the module performs no persistence, notification or payment. Keep the [existing flat module](changes.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved partner event and valuation references
   ↓
changes module surface
   ↓
partner registry, Accounting and successor review
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

### Scalability

No semantic limit is imposed on eligible changes module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `InterestRevisionConflict`, `ValuationUnqualified`, `SuccessionAuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `change_id`, `interest_revision`, `effective_interval`, `valuation_ref`, `affected_partner_set`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [P04](../PARTNERSHIPS-ACCEPTANCE-165.md#p04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
