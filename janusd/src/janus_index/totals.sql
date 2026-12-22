-- SPDX-License-Identifier: GPL-3.0-or-later
INSERT INTO totals(origin_id,path,files,folders,bytes)
 SELECT origin_id,'',0,0,0 FROM origin JOIN change_head USING(repo_id)
 UNION ALL SELECT origin_id,path,0,0,0 FROM updated WHERE folder
 ON CONFLICT DO NOTHING;
WITH RECURSIVE delta AS (
 SELECT origin_id,path,files,dirs,bytes FROM diffs WHERE files<>0 OR dirs<>0 OR bytes<>0
 UNION ALL
 SELECT origin_id,CASE WHEN strpos(path,'/')>0 THEN left(path,length(path)-strpos(reverse(path),'/')) ELSE '' END,
 files,dirs,bytes FROM delta WHERE path<>''
), amounts AS (
 SELECT origin_id,path,sum(files) AS f,sum(dirs) AS d,sum(bytes) AS b FROM delta GROUP BY origin_id,path
)
UPDATE totals SET files=files+f,folders=folders+d,bytes=bytes+b
 FROM amounts a WHERE totals.origin_id=a.origin_id AND totals.path=a.path;
DELETE FROM totals t USING scope s WHERE t.origin_id=s.origin_id AND t.path=s.path
 AND NOT EXISTS(SELECT FROM node n WHERE n.origin_id=s.origin_id AND n.path=s.path AND n.folder);
DO $$ BEGIN
 IF EXISTS(SELECT FROM totals JOIN scope USING(origin_id,path) WHERE files<0 OR bytes<0 OR folders<0)
 THEN RAISE EXCEPTION 'invalid folder totals';END IF;
END $$;
