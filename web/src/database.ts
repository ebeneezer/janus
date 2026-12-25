// SPDX-License-Identifier: GPL-3.0-or-later
import type {Database} from './hostEdit'

// Keep the selected adapter's fields only. A local file is never used as a server name.
export function select(db:Database,backend:Database['backend']){
 if(db.backend===backend || !backend)return
 Object.assign(db,{backend,port:backend==='postgresql'?5432:backend==='sqlite'?0:3306,
  host:'',user:'',catalog:'',state:''})
}
