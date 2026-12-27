// Run from the repository root with @napi-rs/canvas installed.
const {createCanvas,Path2D}=require('@napi-rs/canvas')
const fs=require('node:fs')
const out='assets/skins/bean/'
fs.mkdirSync(out,{recursive:true})
const pi=Math.PI, tau=pi*2, {sin,cos,min,max,abs}=Math
const coffee='#ffac52',teal='#20dab9',lilac='#b297ff',bg='#000000',blue='#6b9dff',green='#00eba6',white='#e5e3f6',red='#ff5979',dark='#424459',grey='#9796aa'
const digits=['M0 5A5 5 0 0 1 10 5V15A5 5 0 0 1 0 15Z','M1 5L6 0V20','M0 5A5 5 0 1 1 9 8L0 20H10','M0 0H10L3.5 8C13 6 12 20 5 20Q1 20 0 17','M8 20V0L0 14H11','M10 0H1L0 10C5 5 10 8 10 14Q10 20 5 20Q1 20 0 17','M9 0L1 11A5.3 5.3 0 1 0 10 15C10 9 4 8 1 11','M0 0H10L2 20','M5 9.4A4.7 4.7 0 1 1 5.01 9.4M5 9.4A5.3 5.3 0 1 0 5.01 9.4','M1 20L9 9A5.3 5.3 0 1 0 0 5C0 11 6 12 9 9']


const c=createCanvas(320,240).getContext('2d')
function frame(mode,i){
 const p=(i%19)/2, f=p/5, g=i, t=i>=19?3:0
 c.save()
 c.fillStyle=bg;c.fillRect(0,0,320,240);c.lineJoin='round';c.lineCap='round'
 function ink(path,color,width=1,fill=null){if(fill){c.fillStyle=fill;c.fill(path)}if(width){c.lineWidth=width;c.strokeStyle=color;c.stroke(path)}}
 const path=(a,...args)=>ink(new Path2D(a),...args)
 function line(a,...args){let q=new Path2D();for(let [x,y] of a)q.lineTo(x,y);ink(q,...args)}
 function oval(x,y,w,h,col=white,l=1,fill=null,a=0,b=tau){let q=new Path2D();q.ellipse(x,y,w,h,0,a,b);ink(q,col,l,fill)}
 const dot=(x,y,r,col)=>oval(x,y,r,r,col,0,col)
 function tr(x,y,a,fn){c.save();c.translate(x,y);c.rotate(a);fn();c.restore()}
 const seq=(n,fn)=>Array.from({length:n},(_,i)=>fn(i))
 const letters={
  A:'M0 9L3 0L6 9M1 6H5',B:'M0 0V9H3Q6 9 6 6.6Q6 4.5 3 4.5H0H3Q5.5 4.5 5.5 2.2Q5.5 0 3 0Z',
  R:'M0 9V0H3Q6 0 6 2.5Q6 5 3 5H0M3 5L6 9',S:'M5.7 1.5C5 -1 0 -.3 0 2.1C0 5.5 6 3.2 6 6.8C6 9.6 1 10 0 7.4',
  G:'M6 2Q5 0 3 0Q0 0 0 3V6Q0 9 3 9Q6 9 6 6V5H3', '/':'M0 10L5 -1', E:'M6 0H0V9H6M0 4.5H5', C:'M6 2Q5 0 3 0Q0 0 0 3V6Q0 9 3 9Q5 9 6 7',T:'M0 0H6M3 0V9',M:'M0 9V0L3 5L6 0V9', I:'M3 0V9', L:'M0 0V9H6', O:'M0 3A3 3 0 0 1 6 3V6A3 3 0 0 1 0 6Z',W:'M0 0L1 9L3 4L5 9L6 0',F:'M6 0H0V9M0 4H5'
 }
 function label(x,y,a,col){tr(x,y,0,()=>{for(let k of a){path(letters[k],col,1.1);c.translate(8.6,0)}})}
 function readout(x,y,value,col,unit,right=false,h=27){

  const xx=right?x-8.6*unit.length+3:x
  label(xx,y,unit,col)
  const u=right?xx-10:xx+8.6*unit.length+7
  if(unit==='SEC'){oval(u,y+5,4.5,4.5,col);line([[u,y+2],[u,y+5],[u+2,y+6]],col)}
  if(unit==='BAR'){oval(u,y+7,5,5,col,1,null,pi,tau)}
  if(unit==='G/S'){tr(u+2,y,0,()=>path('M-7 5Q-4 -3 -1 5T5 5',col,1.3))}
  if(unit==='G'){oval(u,y+2,2,2,col);line([[u-3,y+4],[u+3,y+4],[u+5,y+10],[u-5,y+10],[u-3,y+4]],col)}
 }


 function tiny(x,y,str,col=grey,align='center'){
   c.font='500 10px Arial, sans-serif';c.fillStyle=col;c.textBaseline='middle';c.textAlign=align;c.fillText(str,x,y)
 }
 function dashed(x,y,toX,toY,color,step=3){
  c.save();c.setLineDash([1,step]);line([[x,y],[toX,toY]],color,.82);c.restore()
 }

 function grid(){
   const left=19,right=196,hair='#414559'
   for(let k=0;k<=7;k++){
     const x=left+(right-left)*k/7
     for(let y=13;y<=153;y+=5)dot(x,y,.56,hair)
     line([[x,154],[x,157]],grey,.85)
   }
   function axis(top,base,ticks,limit,col,side){
  const Y=v=>base-v/limit*(base-top)
  for(const v of ticks){
   const y=Y(v)
   if(side<0){
    if(!v)line([[left,y],[right,y]],hair,.9)
    else dashed(left,y,right,y,hair,4)
   }
   const x=side<0?left:right
   line([[x,y],[x+side*3,y]],col,.9)
   tiny(x+side*6,y+.3,v,col,side<0?'right':'left')
  }

   }
   axis(14,110,[0,3,6,9,12],12,blue,-1)
   axis(14,110,[0,10,20,30,40],40,coffee,1)
   axis(121,153,[0,2],2,green,-1)
   for(const [x,col,unit] of [[10,white,'SEC'],[91,blue,'BAR'],[169,coffee,'G'],[250,green,'G/S']])
     readout(x,183,0,col,unit)
 }
 function cup(){
  // Keep the liquid parallel to the tapered glass, with room for both strokes.
  const level=grams=>165-28*grams/40
  const radius=y=>20+(168-y)*11/42-3
  const surface=level(g),r=radius(surface)
  path('M27 129C57 117 50 154 23 156M28 134C49 125 44 149 24 151',white,1.05)
  oval(0,168,20,5,white,1.25,bg,0,pi)
  path('M-31 126L-20 168M31 126L20 168',white,1.3)
  oval(0,126,31,8,white,1.1,bg)
  if(g>.02){
   const bottom=level(0),base=radius(bottom),h=r*.26
   const body=new Path2D()
   body.moveTo(-r,surface)
   body.lineTo(-base,bottom)
   body.ellipse(0,bottom,base,base*.26,0,pi,0,true)
   body.lineTo(r,surface)
   ink(body,coffee,.75,'#58270f')
   oval(0,surface,r,h,coffee,1.15,'#ae541c')
   oval(0,surface,r-1.4,h-1.25,'#ffb961',.85,'#71300e')
  }
  return surface
 }


 function bean(){
  const load=p/9
    // Two cuffs and four curled fingers per hand cradle a single bean.
    const squeeze=load*.85+f*.08
    const w=1.1-.16*squeeze, h=1.11+.12*squeeze
    tr(0,45,.06-.12*squeeze,()=>{
      c.scale(w,h)
      path('M-3 -30 C18 -33 28 -14 24 6 C21 24 5 35 -11 29 C-27 23 -28 5 -23 -10 Q-18 -27 -3 -30Z',coffee,1.5,bg)
      path('M3 -30 C-9 -17 -3 -8 1 0 C5 9 9 18 -4 31 M7 -29 C-5 -16 1 -7 4 -1 C9 11 11 19 0 31',coffee,1.05)
      for(let a of [-1,1]){
        const x=10*a
        if(p>5 || (t+1)%4<.15)line([[x+a*3,-11],[x-a*2,-8],[x+a*3,-5]],white,1.5)
        else{oval(x,-8,3.3,4.7,white,1.05,bg);dot(x-a,-6,1.75,white)}
        for(let n=0;n<3;n++)line([[x-2+n*2.5,-1],[x-3+n*2.5,2]],red,1)
      }
    })
    for(let a of [-1,1]){
      c.save();c.scale(a*.68,1);c.translate(17-squeeze*6,3)
      const hand=white
      path('M44 42L54 41L55 58L45 59Z',blue,1.1,bg)
      path('M45 42Q40 38 36 33L29 25C25 21 20 24 22 29L25 34L17 33C11 32 10 40 15 41C9 42 9 49 15 50C10 51 11 58 17 58C13 61 16 66 21 65L34 63Q40 62 45 58Z',hand,1.25,bg)
      path('M15 41L25 42Q30 42 29 38Q29 35 25 34 M15 50H24Q30 50 29 46Q29 42 25 42 M17 58L24 57Q29 56 27 52L24 50 M24 57Q30 59 25 64',hand,1.12)
      line([[48,44],[49,56]],blue,1);dot(52,54,1.1,blue)
      if(p>3)for(let k=0;k<3;k++){
        let angle=-1.15+.4*k
        line([[32+10*cos(angle),23+10*sin(angle)],[32+(12+4*load)*cos(angle),23+(12+4*load)*sin(angle)]],red,1.2)
      }
      c.restore()
    }

 }
 if(mode==='grid')grid()
 if(mode==='bean')tr(264,0,0,bean)
 if(mode==='cup')tr(264,0,0,cup)
 if(mode==='digits'){
   const col=[white,blue,coffee,green][Math.floor(i/12)], k=i%12
   tr(2,2,0,()=>{
     c.scale(1.4,1.4)
     if(k===10)dot(.5,19.5,1.05,col)
     else path(k===11?'M1 10H9':digits[k],col,1.58/1.4)
   })
 }
 c.restore()
}
function atlas(mode,count,x,y,w,h){
 const buf=Buffer.alloc(count*w*h*2)
 let offset=0
 for(let i=0;i<count;i++){
   frame(mode,i)
   const pixels=c.getImageData(x,y,w,h).data
   for(let j=0;j<pixels.length;j+=4){
     const rgb=(pixels[j]>>3)<<11|(pixels[j+1]>>2)<<5|(pixels[j+2]>>3)
     // Frame zero is the empty glass. Its antialiased rim stays in front.
     const glass=mode==='cup' && i>0 ? buf.readUInt16LE(j/2) : 0
     buf.writeUInt16LE(glass || rgb,offset)
     offset+=2
   }
 }
 fs.writeFileSync(out+mode+'.rgb565',buf)
}
atlas('grid',1,0,0,320,196)
atlas('bean',30,213,0,102,84)
atlas('cup',41,230,116,84,60)
atlas('digits',48,0,0,19,32)
