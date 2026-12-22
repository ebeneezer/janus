-- SPDX-License-Identifier: GPL-3.0-or-later
CREATE TABLE node AS
 SELECT origin_id,file_id,folder,leaf,generations,path,
 CASE WHEN strpos(path,'/')>0 THEN left(path,length(path)-strpos(reverse(path),'/')) ELSE '' END AS parent,
 right(path,strpos(reverse(path)||'/','/')-1) AS label
 FROM (SELECT origin_id,file_id,folder,leaf,generations,display_bytes(path_bytes) path
       FROM file_path JOIN occurrences USING(file_id) OFFSET 0) p;
CREATE UNIQUE INDEX by_path ON node(origin_id,path);
ANALYZE node;
CREATE TEMP TABLE parents ON COMMIT DROP AS
 WITH RECURSIVE dirs(origin_id,path) AS (
   SELECT DISTINCT origin_id,parent FROM node WHERE parent<>''
   UNION
   SELECT origin_id,left(path,length(path)-strpos(reverse(path),'/')) FROM dirs
   WHERE strpos(path,'/')>0
 )
 SELECT origin_id,path FROM dirs WHERE path<>'';
UPDATE node SET folder=true FROM parents p
 WHERE node.origin_id=p.origin_id AND node.path=p.path AND NOT node.folder;
INSERT INTO node
 SELECT p.origin_id,NULL,true,false,0,p.path,
 CASE WHEN strpos(path,'/')>0 THEN left(path,length(path)-strpos(reverse(path),'/')) ELSE '' END,
 right(path,strpos(reverse(path)||'/','/')-1)
 FROM parents p WHERE NOT EXISTS
 (SELECT FROM node n WHERE n.origin_id=p.origin_id AND n.path=p.path);
CREATE INDEX children ON node(origin_id,parent,folder DESC,label);
CREATE UNIQUE INDEX by_file ON node(file_id) WHERE file_id IS NOT NULL;
ANALYZE node;
COMMIT;
