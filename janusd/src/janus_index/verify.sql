-- SPDX-License-Identifier: GPL-3.0-or-later
WITH parts AS (
 SELECT first_entry,item_count,lag(first_entry+item_count,1,0) OVER (ORDER BY first_entry) expected
 FROM catalog.archive_block JOIN catalog.item_block USING(block_id)
 WHERE archive_id=$1
)
SELECT coalesce(sum(item_count),0)=$2 AND coalesce(bool_and(first_entry=expected AND item_count>0),true)
 AND EXISTS(SELECT FROM catalog.archive WHERE archive_id=$1 AND entry_count=$2::bigint)
FROM parts
