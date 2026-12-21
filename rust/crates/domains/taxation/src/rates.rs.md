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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/taxation/src/rates.rs` to the master-planned future façade `rust/crates/domains/taxation/src/rates/mod.rs` (master `rust/crates/domains/taxation/TAXATION-DESIGN.md:683`). The current flat module remains the single active implementation. Current source SHA-256: `6c2e727ff982361e7b2c5a5a76e03da2db42a7c806a5dce7a8796ea4281bcf23`, predecessor design SHA-256: `22ac84ac3936a91d6bdc5df64e237d1e65519267ed44a0fb3253847ca27d7e5e`. The current owner contract describes: Resolve qualified table revision by jurisdiction, category and effective cut, preserving source and exact rate.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 5 of 5 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `rates.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `default_rate` (L16), `applicable` (L34), `Split` (L66), `split` (L79), `percent_for` (L100).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
rates flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`rate.rs.md`](rates/rate.rs.md) (SHA-256 `8e50ce855d485ed73b53e021c71be4067f48d3f76d1b87571e87798c060e306f`).
- [`rate_registry.rs.md`](rates/rate_registry.rs.md) (SHA-256 `835a49d3a8162c70275b0f47db62504af112d13e8cb6372f15de581c8c8ad221`).
- [`rate_definition.rs.md`](rates/rate_definition.rs.md) (SHA-256 `0b9eee5260766482093a8e51c83a2c05cfcb51f029cfcbc983d3e82defdf0da1`).
- [`rate_version.rs.md`](rates/rate_version.rs.md) (SHA-256 `12259c0edc308799859a30ace3c5491adc42fb65d79107147ed01ee5ff1bb37e`).
- [`rate_provenance.rs.md`](rates/rate_provenance.rs.md) (SHA-256 `11c00ee03ea1978a5f1b83ffa0f68ee6f02c507e9782055cdb23e61a2180e8b3`).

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

**Proposed EXT142-FACADE-9423 (NotRun).** Compare the pinned `default_rate` declaration at source line 16 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_net_amount_has_the_tax_added_on`, `a_gross_amount_has_the_tax_divided_back_out`, `an_awkward_gross_still_adds_back_to_itself`, `the_default_table_answers_before_a_rate_is_registered`, `a_rate_covers_its_window_and_not_a_day_before_it`, `a_rate_that_ended_no_longer_applies`, `a_rate_switched_off_is_not_picked` No source migration, build, or runtime acceptance was performed.
