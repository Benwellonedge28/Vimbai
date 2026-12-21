# rates.rs design contract

**Contract:** TRUST6-106 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/src/rates.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve qualified table revision by jurisdiction, category and effective cut, preserving source and exact rate.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TaxRateUnknown refuses unsupported comparison or default. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-106-A1

Shared category name across jurisdictions uses independent approved rates, not generic fallback. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Overlapping tax rate windows

### Ownership

This file owns eligibility and ambiguity of registered rate editions.

### Does not own

This file does not own jurisdiction assignment, release approval, filing or posting.

### Invariants

Legacy applicable uses first stored match with an inclusive end and preserves its fallback separately. Qualified selection collects every approved active edition for the same regime/category/scope covering the event date. Only explicit published supersession or precedence can reduce competing candidates; incomplete scan or unresolved overlap returns no qualified rate. A valid zero rate remains distinct from unknown.

### Integration

~~~text
Scoped tax intent and complete effective-edition table
   ↓
Overlapping tax rate windows
   ↓
Assessment and variance readers
~~~

### Scalability

Page with a stable table revision and completeness marker, not a per-request row cap.

### Determinism

Event date, jurisdiction, precedence edition and ordered eligible revision IDs fix the result.

### Resource safety

Use exact decimal rates and checked date parsing; return no unqualified rate on stale source data.

### Errors

AmbiguousRate, RateWindowInvalid, UnknownRate.

### Serialization

Regime/category IDs, jurisdiction, date bounds, rule revision, exact rate and typed disposition.

### Testing

**Proposed; NotRun.** On a shared boundary day two approved rates cover the same regime; without precedence stop and list both eligible editions for authorized review. Reverse storage ordering; result unchanged.


## Reconciled future split — documentation only (NotRun)

The pinned active flat source `rust/crates/domains/taxation/src/rates.rs` remains the sole current module. A nested `mod.rs` is a future plan only; no parallel module or source relocation is authorized. Preserve existing exports and all predecessor bytes.

Exact owning plan: [rust/crates/domains/taxation/TAXATION-DESIGN.md:683](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L683).

Inert owner-local facade preserves rate registry/source observations, schedule, effective lifecycle and supplied precedence metadata independent of actual calculation or statutory rate. Import changes no financial or authority state. Exact direct Rust planned child contracts: rate.rs, rate_registry.rs, rate_definition.rs, rate_version.rs, rate_provenance.rs, models/mod.rs, schedules/mod.rs, resolution/mod.rs, lifecycle/mod.rs.

Exact direct child contracts: `rust/crates/domains/taxation/src/rates/lifecycle/mod.rs.md`, `rust/crates/domains/taxation/src/rates/models/mod.rs.md`, `rust/crates/domains/taxation/src/rates/rate.rs.md`, `rust/crates/domains/taxation/src/rates/rate_definition.rs.md`, `rust/crates/domains/taxation/src/rates/rate_provenance.rs.md`, `rust/crates/domains/taxation/src/rates/rate_registry.rs.md`, `rust/crates/domains/taxation/src/rates/rate_version.rs.md`, `rust/crates/domains/taxation/src/rates/resolution/mod.rs.md`, `rust/crates/domains/taxation/src/rates/schedules/mod.rs.md`.

Original acceptance reference: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#b`. Proposed isolated fixture (NotRun): Two mock rate records share label but differ source edition and missing precedence basis. Reader reports unresolved applicability without using a default.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the rates module surface contract for Taxation `rates`. The planned target `src/rates/mod.rs` appears in the [pinned master](../TAXATION-DESIGN.md) at source line 683.

### Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

### Invariants

Evaluate approved, versioned rule exercise only, using exact typed bases and declared rounding. Zero rate, exemption, missing rate and out-of-scope are distinct. No arbitrary expression execution or current-rate fallback. A calculation returns a candidate, not filing or payment. Expose mapped local interfaces: `lifecycle/`, `models/`, `rate.rs`, `rate_definition.rs`, `rate_provenance.rs`, `rate_registry.rs`, `rate_version.rs`, `resolution/`, `schedules/`. Importing them does not activate policy or perform an external action. Keep the [existing flat module](rates.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified monetary and nonmonetary taxable facts and approved rule package
   ↓
rates module surface
   ↓
exact tax determination and review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

### Scalability

No semantic limit is imposed on eligible rates module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `RateUnavailable`, `BasisInvalid`, `AmbiguousRule`, `UnsupportedPrecision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `FactId`, `TaxBase`, `Unit`, `Currency`, `RateEdition`, `PolicyEdition`, `ExactTax`, `Residual`, `RuleEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [B](../TAXATION-ACCEPTANCE-162.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
