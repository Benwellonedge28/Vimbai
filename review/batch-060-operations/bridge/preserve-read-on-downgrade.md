# Preserve read on downgrade

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-060-BOOK-ENTITLEMENTS-HANDOFF.md) · [Source trace](../../BATCH-060-SOURCE-TRACE.md).

**Scope and design owners:** [subscription-model.md](../../../rust/crates/platform/events/docs/architecture/subscription-model.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md) · [INVOICING-DESIGN.md](../../../rust/crates/domains/invoicing/INVOICING-DESIGN.md)

**Typed input / prestate:** Expired paid B1 and valid enrolled data authority, stored artifact

**Decision / exact output:** Authorized read or raw export under approved rules

**Qualification and no-effect condition:** No new premium execution and no offline disclosure to revoked users

**Legacy compatibility:** Do not delete old artifact or remove local decryption

## Acceptance cases

### B060-bridge-preserve-read-on-downgrade-01: control

Run the exact declared operation against its scoped policy cut and independently inspect the state of its owner.

### B060-bridge-preserve-read-on-downgrade-02: wrong-book-or-tenancy

Substitute another profile, Book, member, device or provider environment with the same displayed label. Verify no added access or disclosure.

### B060-bridge-preserve-read-on-downgrade-03: missing-proof

Substitute a visible offer, preview, provider notice, gateway header, transport ACK or cached UI state for required owner evidence. No privilege expansion.

### B060-bridge-preserve-read-on-downgrade-04: boundary

Probe just before and exactly at expiry or policy transition; use mismatched amount only for monetary inputs. Record optional data missing separately from denial.

### B060-bridge-preserve-read-on-downgrade-05: replay

Replay one qualified action then change digest under the same key; no duplicate term, grant, managed operation or case.

### B060-bridge-preserve-read-on-downgrade-06: conflicting-cuts

Process reordered cancellation, renewal, access removal and expiry as applicable; preserve published cuts and require qualified precedence.

### B060-bridge-preserve-read-on-downgrade-07: outage

Simulate offline/owner unavailable and recovery; validate known-local access separately from unauthorized or unknown managed service.

### B060-bridge-preserve-read-on-downgrade-08: compatibility

Capture pinned legacy DTOs and alias behavior; older labels and price previews are not commercial or entitlement authority.

### B060-bridge-preserve-read-on-downgrade-09: non-destructive

Confirm no record deletion, encryption-key revocation, transfer, unrequested billing, or paid feature exposure due solely to an entitlement decision.
