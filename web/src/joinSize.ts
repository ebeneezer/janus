// SPDX-License-Identifier: GPL-3.0-or-later
// Check image headers before allocating a decoded bitmap.
export function checkSize(width:number,height:number){
 if(Math.min(width,height)<40||Math.max(width,height)>16384||width*height>50_000_000)
  throw Error()
}

export async function checkHeader(file:Blob){
 const data=new DataView(await file.arrayBuffer())
 const word=(i:number)=>data.getUint16(i)
 const byte=(i:number)=>data.getUint8(i)
 const tag=(i:number)=>data.getUint32(i)
 if(file.type==='image/png'&&tag(0)===0x89504e47&&tag(12)===0x49484452)
  return checkSize(tag(16),tag(20))
 if(file.type==='image/webp'&&tag(0)===0x52494646&&tag(8)===0x57454250){
  const size=(i:number)=>1+(data.getUint32(i,true)&0xffffff)
  switch(tag(12)){
   case 0x56503858: return checkSize(size(24),size(27)) // VP8X
   case 0x56503820: return checkSize(data.getUint16(26,true)&16383,data.getUint16(28,true)&16383)
   case 0x5650384c:{
    const bits=data.getUint32(21,true)
    return checkSize((bits&16383)+1,((bits>>>14)&16383)+1)
   }
  }
 }
 if(file.type==='image/jpeg'&&word(0)===0xffd8){
  let i=2
  while(i<data.byteLength&&byte(i++)===255){
   while(byte(i)===255)i++
   const marker=byte(i++)
   if(marker>=0xc0&&marker<=0xc2)return checkSize(word(i+5),word(i+3))
   if(marker===0xda||marker===0xd9||word(i)<2)break
   i+=word(i)
  }
 }
 throw Error()
}
