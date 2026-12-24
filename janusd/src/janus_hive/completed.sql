-- SPDX-License-Identifier: GPL-3.0-or-later
-- Lock only eligible definitions. A rearmed, edited or busy task survives.
WITH candidates AS (
 SELECT device,id,header->'completed_ms' AS stamp
 FROM hive.definition WHERE server=$1
 AND body->>'server'=$1 AND body#>>'{action,kind}' IN ('backup','restore')
 AND header#>>'{run,state}'='complete' AND header#>>'{run,due}' IS NULL
 AND body->>'interval_minutes' IS NULL AND body->>'calendar' IS NULL
 AND header->>'interval_minutes' IS NULL AND header->>'calendar' IS NULL
 AND (NOT (header ? 'completed_ms') OR
     (header->>'completed_ms' ~ '^[1-9][0-9]{0,17}$'
      AND header->'completed_ms' BETWEEN '1'::jsonb AND to_jsonb($3::bigint)))
 FOR UPDATE SKIP LOCKED
), dated AS (
 -- Older releases did not record completion. Start their clock on first observation.
 UPDATE hive.definition AS d SET header=d.header || jsonb_build_object('completed_ms',$2::bigint)
 FROM candidates c WHERE c.stamp IS NULL AND d.server=$1 AND d.device=c.device AND d.id=c.id
)
DELETE FROM hive.definition AS d USING candidates c
WHERE c.stamp IS NOT NULL AND d.server=$1 AND d.device=c.device AND d.id=c.id;
