-- SPDX-License-Identifier: GPL-3.0-or-later
-- Existing definitions may predate repository summaries.
SELECT CASE WHEN header ? 'repos' THEN header ELSE
 header || jsonb_build_object('repos', CASE WHEN header->>'kind'='backup'
 THEN jsonb_build_array(body#>>'{action,repo}')
 ELSE (SELECT jsonb_agg(DISTINCT item->>'repo')
 FROM jsonb_array_elements(body#>'{action,items}') AS item) END) END
FROM hive.definition WHERE server=$1 AND device=$2 AND id>$3 ORDER BY id LIMIT 50
