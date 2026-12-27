// SPDX-License-Identifier: GPL-3.0-or-later
import {noCode,upload,type QrRequest} from './joinUpload'

// Send exactly the square visible in the preview, or the entire selected image.
export function submit(canvas:HTMLCanvasElement,source:ImageBitmap|HTMLVideoElement,request:QrRequest){
 const live=source instanceof HTMLVideoElement
 const w=live?source.videoWidth:source.width
 const h=live?source.videoHeight:source.height
 const crop=Math.min(w,h)
 const scale=Math.min(1,live?1280/crop:2400/Math.max(w,h))
 const width=Math.round((live?crop:w)*scale)
 const height=Math.round((live?crop:h)*scale)
 if(Math.min(width,height)<40)throw noCode(request)
 if(canvas.width!==width)canvas.width=width
 if(canvas.height!==height)canvas.height=height
 const ctx=canvas.getContext('2d',{willReadFrequently:true})
 if(!ctx)throw Error()
 if(live)ctx.drawImage(source,(w-crop)/2,(h-crop)/2,crop,crop,0,0,width,height)
 else{
  ctx.fillStyle='white'
  ctx.fillRect(0,0,width,height)
  ctx.drawImage(source,0,0,width,height)
 }
 const rgba=ctx.getImageData(0,0,width,height).data
 const gray=new Uint8Array(width*height)
 for(let i=0,p=0;i<gray.length;i++,p+=4)
  gray[i]=(rgba[p]+2*rgba[p+1]+rgba[p+2])>>2
 return upload(canvas,gray,request)
}
