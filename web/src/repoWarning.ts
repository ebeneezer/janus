// SPDX-License-Identifier: GPL-3.0-or-later
export type Failure={reason?:string,sqlstate?:string,rescan?:boolean}
const causes:Record<string,string>={
 borg_busy:'Borg locked the repository during the check.',
 writer_busy:'Another indexer is updating the catalog.',
 version:'The indexer supports Borg 1.4 and Borg 2.0.0b25.',
 identity:'The Borg repository ID differs from the ID in the catalog. Check the server path.',
 borg_read:'Borg could not read the archive metadata. Check access and the repository key.',
 incomplete:'The archive inventory was incomplete.',
 timeout:'The catalog update exceeded its time limit.',
 io:'The server could not read or write indexing data.',
 database:'The catalog database could not complete the update.',
 '42501':'The indexer lacks permission to update the catalog.',
 '55P03':'A database lock blocked the catalog update.',
 '57014':'The database canceled the update.',
 '53100':'The database ran out of storage space.',
 '28P01':'The database rejected the indexer credentials.'
}
export function reason(r?:Failure){
 if(r?.rescan)return 'The repository changed while it was being indexed.'
 const message=causes[r?.sqlstate??'']||causes[r?.reason??'']||'The server could not update the catalog. Check the janusd journal.'
 return message+(r?.sqlstate?' (SQLSTATE '+r.sqlstate+')':'')
}
