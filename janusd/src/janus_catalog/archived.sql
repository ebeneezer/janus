-- SPDX-License-Identifier: GPL-3.0-or-later
(a.repo_id=$1 AND (($2::jsonb#>>'{criteria,archive}') IS NULL
 OR a.borg_id=decode($2#>>'{criteria,archive}','hex'))
 AND (($2#>>'{criteria,saved}') IS NULL OR a.started_at>=to_timestamp(($2#>>'{criteria,saved}')::bigint/1000.0))
 AND (($2#>>'{criteria,before}') IS NULL OR a.started_at<to_timestamp(($2#>>'{criteria,before}')::bigint/1000.0)))
