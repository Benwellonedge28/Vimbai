# Ownership

This file owns isolated provider acceptance scenarios for five planned Database backends and role selection.

# Does not own

This file does not own specific backend feature guarantees, production rollout approval, or authoritative financial effects.

# Invariants

Verify role, provider identity, configuration/profile and exact evidence cut independently for each fixture. Mutations must produce attributable original effects. Report missing providers or environments as NotRun, not Pass.

# Integration

```text
Scoped provider fixture and admitted contract
   ↓
Storage provider acceptance harness
   ↓
Verified behavior, capability finding or explicit NotRun
```

# Scalability

No semantic limit is imposed on scoped record history. Include paged coverage and bounded work failure in each applicable persistent provider profile.

# Determinism

Pin fixtures and provider modes. Exercise competing order, replay and deliberate known-before/unknown-after reply stages.

# Resource safety

Use isolated data and bounded subprocess lifetimes. Restrict any test listener to approved private test interfaces and avoid real credentials or records.

# Errors

Retain Pass, Failed, Blocked and NotRun separately from library test exit; report provider and phase for each exception.

# Serialization

Record fixture and version IDs, actual result evidence, exact amounts, cut and error disposition, excluding raw personal data and credentials.

# Testing

## Handoff qualification

Use independent provider-specific runs. Do not transfer fake-backend durability or restart evidence to PostgreSQL, SQLite or legacy export. Compare scoped effects after restart and verify isolated recovery input completeness before promotion. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

Baseline `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`: 102 existing test bodies exercised (Ledger Core 32, Ledger Services 20, Database 50). The existing live PostgreSQL recovery case remained NotRun: the harness lacked a live fixture, and the isolated server could not open its local socket in this environment. The scenarios below are new and were not run.

## DB109-01

**Root | NotRun.** For a hosted request with only Neo4j/location present, refuse startup. Explicit local SQLite and legacy export remain separately selectable under approved roles.

## DB109-02

**Fake | NotRun.** Simulate durable apply then lost reply once. A retry recovers the original result and one state effect, but verification records this as a simulation, not as provider durability.

## DB109-03

**File | NotRun.** Interrupt after staging and before rename; older generation stays active. Interrupt after replacement before durable directory evidence; do not certify power-loss durability merely because readback opens the file.

## DB109-04

**Neo4J | NotRun.** A legacy extract retains an edge whose endpoint was excluded. Mark export incomplete; do not drop the relationship or activate an otherwise count-matching target.

## DB109-05

**Pg General | NotRun.** A reachable PostgreSQL endpoint belongs to wrong store or has wrong schema epoch. Block all readiness requiring target identity even if connect succeeds.

## DB109-06

**Pg Transaction | NotRun.** Two concurrent writers present the same predecessor; one succeeds and the other preserves original conflict evidence. Discard reply to the winning effect and recover exactly one matching receipt.

## DB109-07

**Pg Pool | NotRun.** With active capacity 2 and idle capacity 1, a third acquisition cannot open a new client before release. Drain old leases after an epoch change and never return a tainted client.

## DB109-08

**Pg Recovery | NotRun.** Keep a healthy replica from serving an older cut when current observed source evidence is mandatory. During isolated restore remove one required archive segment; qualification must stop before promotion.

## DB109-09

**Pg Transport | NotRun.** Use a deliberately incorrect synthetic peer identity under a required TLS policy. Refuse to open a write-capable connection and do not silently fall back to an unverified mode; disclose no credentials.

## DB109-10

**Sqlite General | NotRun.** After a compatible schema change, compare exact decimal text, null/missing/zero and scoped lookup results before and after opening the same on-disk generation, including a foreign-scope lookup.

## DB109-11

**Sqlite Transaction | NotRun.** Exercise separate on-disk writer connections against one expected head, verify a single committed winner and recover it after reply loss by the original effect ID. A busy wait is not a committed effect.

## DB109-12

**Sqlite Recovery | NotRun.** Restore while committed data still needs WAL context. Refuse standalone publication until independent reopen sees the committed rows and verified profile no longer requires the missing sidecar.
