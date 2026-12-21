# Ownership

This file owns Audit implementation acceptance for 1,734 repository-mapped planned Rust companions at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. This is a design handoff, not a completed audit.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Keep the existing Audit crate and its public interfaces. Current [sampling](src/sampling.rs) retains legacy confidence display and method behaviour; version the corrected path and use Statistics for qualified computations. Current [engagement](src/engagement.rs) marks remediation directly; preserve compatibility while requiring independent retest in the new path. Current [compliance](src/compliance.rs) has a 500-row read boundary and verifies retrieved event integrity; the new verification must separately qualify scope, evidence completeness and current authority. Do not reinterpret earlier stored results.

- `src/compliance/mod.rs` (planned; not in the current draft) must not become a second Rust module root alongside [compliance.rs](src/compliance.rs).
- `src/engagement/mod.rs` (planned; not in the current draft) must not become a second Rust module root alongside [engagement.rs](src/engagement.rs).
- `src/sampling/mod.rs` (planned; not in the current draft) must not become a second Rust module root alongside [sampling.rs](src/sampling.rs).

# Integration

```text
pinned owner evidence and isolated synthetic fixtures
   ↓
Audit qualified acceptance
   ↓
compatibility, independent review and rollout gates
```

Implement scope and authority first, then durable evidence and trails, approved methods, review and disclosure, followed by qualified migration.

# Scalability

No semantic limit is imposed on authorized audit records. Exercise complete read of at least 501 fixture records with bounded memory, and require an explicit limitation when verification runs out of resources.

# Determinism

Pin original scope, inputs, source editions, method, authority, computed coverage and specimen selection seed when applicable.

# Resource safety

Use safe Rust and controlled synthetic fixtures only. No real security probing, network target, fraud allegation in live systems, external settlement or production write.

# Errors

Record Pass, Fail, Blocked and NotRun per scenario. Existing baseline tests, checksums and formatting checks cannot qualify newly designed procedures or D4 status.

# Serialization

Evidence includes original qualified identity, exact source revision or cutoff, completeness and confidentiality status; preserve old formats behind compatibility boundaries and evidence redaction at disclosure.

# Testing

## Handoff qualification

For cases C and D, verify population membership and custody separately from record integrity. Valid evidence on eight records leaves two required records and any custody gap open; do not produce a complete coverage claim from the observed subset. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

## A

**NotRun.** An engagement under scope E1 accepts no work from E2 even when the same display name exists. Closing with missing required review returns TransitionDenied; a separately approved scope revision retains E1 history.

## B

**NotRun.** One actor performs the test and requests independent sign-off. Refuse the sign-off; only a separately eligible reviewer can approve the same revision with current authority.

## C

**NotRun.** Collect 8 of 10 expected source references and have valid integrity metadata on all eight. Completeness remains incomplete and neither two missing items nor a custody gap can be ignored.

## D

**NotRun.** Trace one valid recorded item to a source for occurrence; that evidence alone cannot support population completeness. A required skipped procedure is NotRun.

## E

**NotRun.** With 10 eligible population rows on one pinned snapshot, selecting 4 under a preapproved design records four distinct IDs, the seed and method. Reordering input preserves selection. A separate targeted sample makes no statistical inference; 0.95 renders 95%, not 9500%.

## F

**NotRun.** Two flagged items total USD 600 in the fixture, but only one USD 400 item is a supported misstatement. Report USD 400 confirmed and USD 200 unverified, not USD 600 confirmed.

## G

**NotRun.** A control design is approved but no execution was observed in three specified periods. Design may be qualified; operating effectiveness remains untested, not Passed.

## H

**NotRun.** Read a fixed history of 501 events in pages and verify the final stored sequence independently. A replay of operation 501 returns its original event; with a known gap the report is incomplete.

## J

**NotRun.** Use a synthetic timeline of 12 required entries with only 11 present. Eleven valid integrity results still produce incomplete verification. A complete snapshot from a different scope never satisfies the original request.

## K

**NotRun.** Commit evidence collection, lose response and resume from original operation. The same receipt and one evidence link return. Revoking scope before reconnect blocks finalizing later provisional work.

## L

**NotRun.** Management marks a correction complete. A subsequent independent control retest still fails, so the finding remains open; informational severity remains counted.

## M

**NotRun.** Approve edition R1, append materially different evidence for R2 and attempt issuance. R1 cannot approve R2; the draft stays blocked until qualified review.

## N

**NotRun.** Generate a report with complete local data and approve its edition. Delivery without receiver evidence stays SentUnconfirmed; a newly admitted record appears only in a later snapshot.

## P

**NotRun.** A hold prevents disposal despite expiry. A user whose grant was revoked after packaging cannot export that package or learn its protected names/counts. Use synthetic protected records.

## Q

**NotRun.** Two USD 100 journal references balance but are swapped between two accounts. Amounts agree but assertion fails; an approved adjustment without independent posting evidence is unposted.

## R

**NotRun.** An Inventory plan shows 10 dispatched and only 7 accepted; verify acceptance for 7 only. A label saying settled cannot qualify the remaining 3 or create any movement or journal.

## S

**NotRun.** A measured zero and a missing environmental reading remain distinct; a model estimate must be labelled as such and does not fill the evidence gap unless an approved method expressly authorizes that qualified treatment.

## T

**NotRun.** A request for confirmation is recorded but unanswered; no financial or fraud conclusion is qualified. Use inert synthetic controls and authorized record snapshots only.

## V

**NotRun.** A stored historic string says 9500% while the original confidence input was 95%. Demonstrate legacy replay unchanged and separately produce 95% from qualified input in the new route. Unknown inputs never receive guessed confidence.

## W

**NotRun.** Compare bounded cold/warm verification of 501 records under one frozen scope and confirm exact coverage for each completed read.
