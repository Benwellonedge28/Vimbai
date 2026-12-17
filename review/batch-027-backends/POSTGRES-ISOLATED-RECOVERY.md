# POSTGRES-ISOLATED-RECOVERY

**Status:** Proposed / NotRun. [Verified declaration](../batch-027-api/database/postgres_isolated_recovery--publish--L35.md).

## Independent qualification

Use an isolated synthetic destination and compare exact staged manifest and verified readback with the original cut before expecting a committed recovery receipt.

## Refusal or hold

Refused readback leaves destination unpublished; an uncertain commit resolves against the original destination and receipt.

Record the exact candidate revision, provider/profile, admission evidence, source cut, observed target state and independent reviewer; a fixture definition is not a result. No physical production operation is requested.
