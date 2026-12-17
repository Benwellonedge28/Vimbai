# Reject attempted cross-scope migration

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-060-BOOK-ENTITLEMENTS-HANDOFF.md) · [Source trace](../../BATCH-060-SOURCE-TRACE.md).

**Scope and design owners:** [subscription-model.md](../../../rust/crates/platform/events/docs/architecture/subscription-model.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md) · [INVOICING-DESIGN.md](../../../rust/crates/domains/invoicing/INVOICING-DESIGN.md)

**Typed input / prestate:** Source Book B1, target B2, matching catalog names

**Decision / exact output:** No implicit new entitlement

**Qualification and no-effect condition:** Need explicit offer/Book binding and authority

**Legacy compatibility:** Both existing scopes survive

## Acceptance cases

### B060-bridge-reject-attempted-cross-scope-migration-01: control

Run the exact declared operation against its scoped policy cut and independently inspect the state of its owner.

### B060-bridge-reject-attempted-cross-scope-migration-02: wrong-book-or-tenancy

Substitute another profile, Book, member, device or provider environment with the same displayed label. Verify no added access or disclosure.

### B060-bridge-reject-attempted-cross-scope-migration-03: missing-proof

Substitute a visible offer, preview, provider notice, gateway header, transport ACK or cached UI state for required owner evidence. No privilege expansion.

### B060-bridge-reject-attempted-cross-scope-migration-04: boundary

Probe just before and exactly at expiry or policy transition; use mismatched amount only for monetary inputs. Record optional data missing separately from denial.

### B060-bridge-reject-attempted-cross-scope-migration-05: replay

Replay one qualified action then change digest under the same key; no duplicate term, grant, managed operation or case.

### B060-bridge-reject-attempted-cross-scope-migration-06: conflicting-cuts

Process reordered cancellation, renewal, access removal and expiry as applicable; preserve published cuts and require qualified precedence.

### B060-bridge-reject-attempted-cross-scope-migration-07: outage

Simulate offline/owner unavailable and recovery; validate known-local access separately from unauthorized or unknown managed service.

### B060-bridge-reject-attempted-cross-scope-migration-08: compatibility

Capture pinned legacy DTOs and alias behavior; older labels and price previews are not commercial or entitlement authority.

### B060-bridge-reject-attempted-cross-scope-migration-09: non-destructive

Confirm no record deletion, encryption-key revocation, transfer, unrequested billing, or paid feature exposure due solely to an entitlement decision.
