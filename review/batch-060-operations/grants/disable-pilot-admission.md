# Disable pilot admission

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-060-BOOK-ENTITLEMENTS-HANDOFF.md) · [Source trace](../../BATCH-060-SOURCE-TRACE.md).

**Scope and design owners:** [ENTITLEMENTS.md](../../../rust/apps/api-server/docs/ENTITLEMENTS.md) · [ENTITLEMENT-ENFORCEMENT.md](../../../rust/apps/api-server/specifications/ENTITLEMENT-ENFORCEMENT.md) · [ACCESS-CONTROL-DESIGN.md](../../../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md)

**Typed input / prestate:** ReleaseDecision, InFlightOutcomeIndex, Cut

**Decision / exact output:** No new writes; protected lookup remains

**Qualification and no-effect condition:** No old-route bypass or evidence deletion

**Legacy compatibility:** Re-enable checks fresh policy

## Acceptance cases

### B060-grants-disable-pilot-admission-01: control

Run the exact declared operation against its scoped policy cut and independently inspect the state of its owner.

### B060-grants-disable-pilot-admission-02: wrong-book-or-tenancy

Substitute another profile, Book, member, device or provider environment with the same displayed label. Verify no added access or disclosure.

### B060-grants-disable-pilot-admission-03: missing-proof

Substitute a visible offer, preview, provider notice, gateway header, transport ACK or cached UI state for required owner evidence. No privilege expansion.

### B060-grants-disable-pilot-admission-04: boundary

Probe just before and exactly at expiry or policy transition; use mismatched amount only for monetary inputs. Record optional data missing separately from denial.

### B060-grants-disable-pilot-admission-05: replay

Replay one qualified action then change digest under the same key; no duplicate term, grant, managed operation or case.

### B060-grants-disable-pilot-admission-06: conflicting-cuts

Process reordered cancellation, renewal, access removal and expiry as applicable; preserve published cuts and require qualified precedence.

### B060-grants-disable-pilot-admission-07: outage

Simulate offline/owner unavailable and recovery; validate known-local access separately from unauthorized or unknown managed service.

### B060-grants-disable-pilot-admission-08: compatibility

Capture pinned legacy DTOs and alias behavior; older labels and price previews are not commercial or entitlement authority.

### B060-grants-disable-pilot-admission-09: non-destructive

Confirm no record deletion, encryption-key revocation, transfer, unrequested billing, or paid feature exposure due solely to an entitlement decision.
