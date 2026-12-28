# fx_balances.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| What a foreign document is carried at recorded before a change of the Book's money are read in the present one | No test of its own yet; the reading is tested through `ledger_book.rs` |

What is still owed on a foreign document, and what a part payment clears, are rounded to the places of the Book's currency, which the caller passes. Tested by `a_debt_in_a_yen_book_is_cleared_in_whole_yen_and_in_a_dinar_book_to_three_places`.

**Contract:** TRUST6-030 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/fx_balances.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Preserve exact native and functional balances per Account/Currency under one verified cut.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CurrencyBasisMismatch prevents nominal cross-currency aggregation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-030-A1

USD 100 and EUR 100 never present as a homogeneous 200. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Outstanding native amounts retain scoped settlement provenance

### Ownership

This file owns Foreign document exposure projection.

### Does not own

This file does not own Approving conversion or releasing AP/AR.

### Invariants

Do not substitute equal numeric amount in another currency or from different counterparty; independently verify scoped consumed settlement and cutoff.

### Integration

~~~text
Foreign document and settled evidence
   ↓
Outstanding native amounts retain scoped settlement provenance
   ↓
FX reporting
~~~

### Scalability

Page by currency, document and cut.

### Determinism

Freeze native and Book value and allocation revision.

### Resource safety

No fallback FX.

### Errors

CurrencyMismatch, AllocationUnqualified.

### Serialization

Native, carried and observed settlement evidence.

### Testing

**Proposed; NotRun.** Equal exposure totals with wrong document IDs fail.

## Part payments, as built on 2026-12-26

`cleared_by` gives the carrying value one payment clears: the balance before it less the balance after it. Parts therefore add back to the whole. Covered by unit tests in the Rust file.
