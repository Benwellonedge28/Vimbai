# measures.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The figures a business chose to follow.

| Rule | Where it is tested |
| --- | --- |
| A figure of another report that cannot be read is an error; it is not shown as zero | The error itself is not tested here. The figures are, by the tests of this file |

**Contract:** TRUST7-048 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/measures.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Preserve exact unit, amount and rounding context; compatible aggregation separate from display formatting.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

MeasureUnitsIncompatible refuses sums across unit types. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-048-A1

Item count and Money cannot become dimensionless total. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Derived profit with completeness evidence

### Ownership

This file owns financial measure definition and completeness-aware derivation.

### Does not own

This file does not own creating ledger transactions or approving costs.

### Invariants

Legacy default measures define profit as revenue less costs. Under qualification revenue and cost inputs must cover the same scope and as-of cut; unknown cost is not zero. Use exact Money and report verified-zero inputs explicitly. A defined formula without qualified input coverage does not produce an actionable financial measure.

### Integration

~~~text
Frozen recognized amounts and cost-coverage evidence
   ↓
Derived profit with completeness evidence
   ↓
Measures report and dashboard
~~~

### Scalability

Stream complete source aggregates without hiding omitted partitions.

### Determinism

Freeze measure definition and source revisions; a later cost input creates a different view edition.

### Resource safety

Keep source permission constraints and avoid integer or float truncation of exact amounts.

### Errors

CostCoverageMissing, CurrencyMismatch, MeasureInputsInconsistent.

### Serialization

Measure/revision, exact operands, cut, coverage and qualified result or reason.

### Testing

**Proposed; NotRun.** USD 100 revenue and missing cost leaves profit unresolved; checked cost USD 0 produces USD 100 profit at the identified cut.


---

## Candidate 111: planned canonical flat-root migration design

# Ownership

This file owns the planned `src/measures/mod.rs` responsibility in the [Accounting design](../ACCOUNTING-DESIGN.md). Provide Accounting-owned statement measures without acting as authoritative posting or report rendering.

The Rust file is not present at the pinned baseline.

Future planned module rust/crates/domains/accounting/src/measures/mod.rs represented here in existing flat source companion; no parallel root or runtime migration. [Pinned master](../ACCOUNTING-DESIGN.md) line 1516.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Provide Accounting-owned statement measures without acting as authoritative posting or report rendering. Inputs carry the relevant `MeasureKind, LedgerCut, PolicyRevision, CoverageState, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: The facade projects qualified measures at a declared accounting cut and preserves provisional indicators separately. Exact direct child designs: `accounting_aggregates.rs.md`, `carrying_amounts.rs.md`, `gross_profit.rs.md`, `net_profit.rs.md`, `recognised_amounts.rs.md`, `working_capital_components.rs.md`.

# Integration

```text
Qualified journal and statement evidence
   ↓
Accounting measures/mod
   ↓
Versioned accounting measure
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Mismatched accounting bases or incomplete inputs. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `MeasureKind, LedgerCut, PolicyRevision, CoverageState, Money` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic source cuts and different currencies remain separate; incomplete cost coverage marks profit measure incomplete.

Run [ACC105-04](../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-04) plus a module-specific test for the following rule: Provide Accounting-owned statement measures without acting as authoritative posting or report rendering. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.
