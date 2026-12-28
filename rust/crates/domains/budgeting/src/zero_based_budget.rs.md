# zero_based_budget.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A budget built from nothing each time.

| Rule | Where it is tested |
| --- | --- |
| The summary adds up every package | Not tested in this file; the reading itself is tested in the database part |
| An item whose amount cannot be read is an error | `an_item_whose_amount_cannot_be_read_is_an_error` |
| Amounts are read and changed in the money the Book keeps now | No test of its own yet; tested in `rust/crates/platform/books/src/configuration/figures.rs` |

**Contract:** TRUST8-057 · **Owner lane:** Budgeting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/zero_based_budget.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Start new plan with no implicit carry-forward and require rationale and approval for each adoption.

## Boundary and compatibility

Budgeting owns plan and forecast revisions, not actual results or ledger posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BudgetJustificationMissing prevents adoption. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-057-A1

Prior-year 100 remains historic; unproposed current line has no authorized amount. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Versioned zero-based package contents

### Ownership

This file owns Versioned zero-based package contents as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Adding an item recomputes totals from the package items. The qualified package must separate draft successor and prior reviewed revision, and use source identity to suppress a replay.

### Integration

~~~text
Budgeting owner evidence
   ↓
Versioned zero-based package contents
   ↓
Versioned zero-based package contents consumer with a pinned Book scope
~~~

### Scalability

Admit bounded source rows and exact-unit work before processing; keep explicit incomplete coverage

### Determinism

Pin scope, policy version and source ordering; original source IDs survive replay

### Resource safety

Use checked arithmetic and cancellation without partial qualified publication

### Errors

Missing or mismatched evidence yields a typed unresolved state without downstream business effects

### Serialization

Version amount, currency, unit, snapshot and provenance separately from compatibility presentation

### Testing

**Proposed; NotRun.** Approved package revision 1 has USD30. Add a USD20 item to draft revision 2 and retry using original ID. New draft total stays USD50; old approved revision remains USD30 and does not approve its successor.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the zero based budget module surface contract for Budgeting `zero_based_budget`. The planned target `src/zero_based_budget/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 970.

The future planned module rust/crates/domains/budgeting/src/zero_based_budget/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 970.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Preserve exact allocation conservation per currency and explicit residual. Validate denominator units and zero basis; distinguish proposal, eligibility and approved allocation. A chosen plan does not commit stock, staff or cash. Expose declared child interfaces: `alternative_option.rs`, `decision_package.rs`, `decision_package_item.rs`, `evaluation/`, `expenditure_justification.rs`, `minimum_service_requirement.rs`, `prioritisation/`, `selection/`, `service_level.rs`, `zero_based_budget.rs`. Importing them does not authorize a mutation. Keep the [existing flat module](zero_based_budget.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: A zero-based budget facade retains supplied proposal and justification document revisions independently from any approval or actual budget amount. Existing flat module remains only active implementation root until reviewed, compatibility-tested atomic move. Direct child designs (not source): [alternative_option.rs.md](zero_based_budget/alternative_option.rs.md), [decision_package.rs.md](zero_based_budget/decision_package.rs.md), [decision_package_item.rs.md](zero_based_budget/decision_package_item.rs.md), [mod.rs.md](zero_based_budget/evaluation/mod.rs.md), [expenditure_justification.rs.md](zero_based_budget/expenditure_justification.rs.md), [minimum_service_requirement.rs.md](zero_based_budget/minimum_service_requirement.rs.md), [mod.rs.md](zero_based_budget/prioritisation/mod.rs.md), [mod.rs.md](zero_based_budget/selection/mod.rs.md), [service_level.rs.md](zero_based_budget/service_level.rs.md), [zero_based_budget.rs.md](zero_based_budget/zero_based_budget.rs.md).

# Integration

```text
qualified plan, drivers, resource limits and evaluation criteria
   ↓
zero based budget module surface
   ↓
budgeted allocations and independent approval
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible zero based budget module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidDriver`, `UndefinedBasis`, `ConservationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AllocationId`, `DriverId`, `DriverEdition`, `MeasureUnit`, `Amount`, `Currency`, `Residual`, `ProposalState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy record B1 revision 2 references justification J1 and has no review or applied receipt. Compare existing and future facade record descriptors for B1/J1 and absent review/application, unchanged caller-facing shape and no budget mutation.


Apply [D](../BUDGETING-ACCEPTANCE-154.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/budgeting/src/zero_based_budget.rs` to the master-planned future façade `rust/crates/domains/budgeting/src/zero_based_budget/mod.rs` (master `rust/crates/domains/budgeting/BUDGETING-DESIGN.md:970`). The current flat module remains the single active implementation. Current source SHA-256: `bd39f56b0bd1c46803612a6e2e13d67a25955f384f72bcf051c6b80aa6358444`, predecessor design SHA-256: `1fbf80eb86afcea258b4cede5ce20d45fa8cd295e45ee6991bdbcfb4d374705d`. The current owner contract describes: Start new plan with no implicit carry-forward and require rationale and approval for each adoption.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 7 of 7 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `zero_based_budget.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create_package` (L91), `list_packages` (L130), `add_item` (L155), `update_status` (L182), `set_item_priority` (L220), `summary` (L269).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
zero_based_budget flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`zero_based_budget.rs.md`](zero_based_budget/zero_based_budget.rs.md) (SHA-256 `9b1063ef02528f4a2169cfc789e4b59406f91a87e1f6a708aa8b08db9f8236fc`).
- [`decision_package.rs.md`](zero_based_budget/decision_package.rs.md) (SHA-256 `96785e2b20aa3f1f3fbe47c6fdce2dd335df656ca58f4ab7188b7473b8606d42`).
- [`decision_package_item.rs.md`](zero_based_budget/decision_package_item.rs.md) (SHA-256 `100115d3762ef9f793c41185e483816f1f92dec9bc3d5ce21de3b07dd384a8a3`).
- [`expenditure_justification.rs.md`](zero_based_budget/expenditure_justification.rs.md) (SHA-256 `727102cea7980ff360afeca9cded87660d24f0a1e0f7f6bab47ef1d1458ed523`).
- [`service_level.rs.md`](zero_based_budget/service_level.rs.md) (SHA-256 `92070180a9f219b1828321c1b5b86bf6c1d647715c30af9831d881e92e794311`).
- [`alternative_option.rs.md`](zero_based_budget/alternative_option.rs.md) (SHA-256 `b4ef19050575b028390a41836e9485adc473e42f5bc784ea61b759259271a59e`).
- [`minimum_service_requirement.rs.md`](zero_based_budget/minimum_service_requirement.rs.md) (SHA-256 `ab457feb7f1a69f0bf4cf8a3cbb250522c140a2f24c4a6222857ac53c39304d3`).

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

**Proposed EXT142-FACADE-4817 (NotRun).** Compare the pinned `create_package` declaration at source line 91 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_package_starts_as_a_draft_totalled_from_its_items`, `a_package_needs_a_name_and_items_with_a_priority_between_one_and_five`, `adding_an_item_recalculates_the_total_rather_than_adding_to_it`, `an_item_added_to_a_package_the_caller_does_not_hold_is_a_miss`, `a_status_outside_the_five_is_refused`, `an_approval_records_who_reviewed_it_and_what_they_said`, `reprioritising_an_item_writes_the_package_back_and_moves_its_total_with_it`, `a_priority_outside_the_range_is_refused`, `an_item_nowhere_in_the_callers_packages_is_a_miss`, `the_summary_totals_packages_and_groups_them_two_ways`, `a_company_with_no_packages_answers_with_zeros`, `the_listing_narrows_by_department_and_status` No source migration, build, or runtime acceptance was performed.
