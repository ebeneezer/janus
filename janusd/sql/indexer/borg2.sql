-- SPDX-License-Identifier: GPL-3.0-or-later
-- Borg 2 extents have no compressed size. Preserve every existing measurement.
BEGIN;
SET LOCAL lock_timeout='3s';
SET LOCAL statement_timeout='30s';
SELECT pg_advisory_xact_lock(656908733);
ALTER TABLE catalog.payload ALTER COLUMN compressed_bytes DROP NOT NULL;
ALTER TABLE catalog.chunk ALTER COLUMN compressed_bytes DROP NOT NULL;
COMMIT;
