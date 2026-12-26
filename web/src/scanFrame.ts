// SPDX-License-Identifier: GPL-3.0-or-later
// Match the square, center-cropped live preview in either screen orientation.
export function frame(canvas:HTMLCanvasElement,video:HTMLVideoElement){
 const {videoWidth:w,videoHeight:h}=video
 const crop=Math.min(w,h),size=Math.min(crop,1280)
 if(size<160)throw Error()
 if(canvas.width!==size||canvas.height!==size)canvas.width=canvas.height=size
 const ctx=canvas.getContext('2d',{willReadFrequently:true})
 if(!ctx)throw Error()
 ctx.drawImage(video,(w-crop)/2,(h-crop)/2,crop,crop,0,0,size,size)
 const rgba=ctx.getImageData(0,0,size,size).data
 const gray=new Uint8Array(size*size)
 for(let i=0,p=0;i<gray.length;i++,p+=4)
  gray[i]=(rgba[p]+2*rgba[p+1]+rgba[p+2])>>2
 return gray
}
