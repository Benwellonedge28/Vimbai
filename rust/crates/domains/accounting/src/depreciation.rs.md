# depreciation.rs design contract

## As built, 2026-12-27

This section describes the current code for the points listed. Everything below it is the earlier design and review history.

| Rule | Where it is tested |
| --- | --- |
| A charge of nothing, such as land, is passed over and does not stop the others | `a_charge_of_nothing_is_passed_over_and_the_rest_are_posted` |
| A Book without the two depreciation accounts has them opened by the first posting that needs them, marked provisional | `a_book_without_the_accounts_has_them_opened_once` |
| An account the caller names and the Book does not hold is refused | `a_named_account_the_book_does_not_hold_is_refused` |
| A month worked out before the Book changed its money is posted in the money it was worked out in. Lists and totals are in the present money | `an_asset_goes_on_in_the_new_money_and_an_old_month_is_posted_in_the_old` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |

`rows_for` and `is_waiting` are public so that Automation Hands can ask what still has to be posted.

**Contract:** TRUST7-041 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/depreciation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Consume Assets facts and qualified Calculations schedule under asset revision and installed policy; propose posting only.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DepreciationAssetRevisionStale blocks eligibility. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-041-A1

Disposed asset and stale in-service assumptions cannot support new proposed charge. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Post only a qualified source asset-month charge

### Ownership

This file owns Depreciation posting intent.

### Does not own

This file does not own Calculating wear or editing asset register.

### Invariants

Asset register supplies charge; original asset/month identity resolves one posting, not duplicate charge.

### Integration

~~~text
Verified asset register row
   ↓
Post only a qualified source asset-month charge
   ↓
Ledger and asset reporting
~~~

### Scalability

Process scoped asset-month sets.

### Determinism

Pin original charge and period.

### Resource safety

No fresh operation on timeout.

### Errors

MissingCharge, OutcomeUnknown.

### Serialization

Asset, month, source and journal IDs.

### Testing

**Proposed; NotRun.** Lost reply for approved USD30 charge cannot produce second journal.
