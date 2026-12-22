// SPDX-License-Identifier: GPL-3.0-or-later
type Rate={files:number,bytes:string,files_per_second:number,mib_per_second:number}
export type Transfers={catalog:Rate|null,backup:Rate|null,restore:Rate|null}
