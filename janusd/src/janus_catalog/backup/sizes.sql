-- SPDX-License-Identifier: GPL-3.0-or-later
SELECT x.raw,CASE WHEN n.folder OR x.raw='' THEN t.bytes ELSE c.bytes END AS bytes
FROM snapshot s JOIN repository r USING(repo_id,borg_id,name)
JOIN catalog_generation g USING(repo_id,manifest_id,generation_id)
JOIN origin o USING(repo_id)
CROSS JOIN unnest($3::text[]) x(raw)
CROSS JOIN LATERAL (SELECT replace(x.raw,chr(92),chr(92)||chr(92)) AS key) k
LEFT JOIN path_state n ON n.origin_id=o.origin_id AND n.path=k.key
LEFT JOIN totals t ON t.origin_id=o.origin_id AND t.path=k.key
LEFT JOIN choice c ON c.file_id=n.file_id
WHERE s.name=$1 AND o.hostname=convert_to($2,'UTF8') AND (n.path IS NOT NULL OR x.raw='')
