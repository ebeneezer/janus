-- SPDX-License-Identifier: GPL-3.0-or-later
DELETE FROM path_state n USING scope s WHERE n.origin_id=s.origin_id AND n.path=s.path;
INSERT INTO path_state(origin_id,file_id,folder,leaf,generations,path,parent,label)
 SELECT origin_id,file_id,coalesce(n.folder,false) OR b.path IS NOT NULL,
 coalesce(leaf,false),coalesce(generations,0),path,
 CASE WHEN strpos(path,'/')>0 THEN left(path,length(path)-strpos(reverse(path),'/')) ELSE '' END,
 right(path,strpos(reverse(path)||'/','/')-1)
 FROM current_nodes n FULL JOIN branches b USING(origin_id,path);
DELETE FROM folders f USING scope s WHERE f.origin_id=s.origin_id AND f.path=s.path;
INSERT INTO folders SELECT file_id,origin_id,path,fold(label) FROM path_state JOIN scope USING(origin_id,path) WHERE folder;
CREATE TEMP TABLE updated ON COMMIT DROP AS
 SELECT n.*,coalesce(l.bytes,0) bytes FROM path_state n JOIN scope USING(origin_id,path) LEFT JOIN choice l USING(file_id);
ANALYZE updated;
CREATE TEMP TABLE diffs ON COMMIT DROP AS
 SELECT origin_id,path,sum((NOT folder)::int*sign) AS files,sum(folder::int*sign) AS dirs,
 sum(CASE WHEN folder THEN 0 ELSE bytes*sign END) AS bytes
 FROM (
 SELECT origin_id,path,folder,bytes,-1 AS sign FROM prior_nodes
 UNION ALL SELECT origin_id,path,folder,bytes,1 FROM updated
 ) changes GROUP BY origin_id,path;
