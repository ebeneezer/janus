-- SPDX-License-Identifier: GPL-3.0-or-later
DELETE FROM criteria c USING touched t WHERE c.file_id=t.file_id;
INSERT INTO criteria
 SELECT n.origin_id,n.file_id,v.version_id,v.attr_id,n.generations,fold(n.label),
 fold(n.path),v.size,f.mtime_ns,v.kind FROM
 (SELECT DISTINCT version_id,file_id,attr_id,size,kind FROM live) v
 JOIN file_version f USING(version_id,file_id,attr_id)
 JOIN path_state n USING(file_id);
DELETE FROM block_files bf USING dirty i WHERE bf.block_id=i.block_id;
INSERT INTO block_files SELECT m.block_id,f.file_id FROM dirty JOIN blocks USING(block_id)
 JOIN member m USING(block_id) JOIN facts f USING(version_id);
