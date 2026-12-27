// Run from the repository root with @napi-rs/canvas installed.
const {createCanvas,Path2D}=require('@napi-rs/canvas')
const fs=require('node:fs')
const out='assets/skins/bean/'
fs.mkdirSync(out,{recursive:true})
const pi=Math.PI, tau=pi*2, {sin,cos,min,max,abs}=Math
const coffee='#ffac52',teal='#20dab9',lilac='#b297ff',bg='#000000',blue='#6b9dff',green='#00eba6',white='#e5e3f6',red='#ff5979',dark='#424459',grey='#9796aa'
const c=createCanvas(320,240).getContext('2d')
const offset=8, heights=29
function frame(mode,i){
 const chamber=mode==='chamber'
 const p=chamber?[0,6,10,12,0][Math.floor(i/heights)]:[0,2,5,8,10,0,2][i]||0
 const done=chamber?i>=4*heights:i>=7
 const t=i===5||i===6?3:0
 const y=chamber?37-(heights-1)+i%heights:15
 const load=p/9
 c.save()
 c.fillStyle=bg;c.fillRect(0,0,320,240);c.lineJoin='round';c.lineCap='round'
 function ink(path,color,width=1,fill=null){if(fill){c.fillStyle=fill;c.fill(path)}if(width){c.lineWidth=width;c.strokeStyle=color;c.stroke(path)}}
 const path=(a,...args)=>ink(new Path2D(a),...args)
 function line(a,...args){let q=new Path2D();for(let [x,y] of a)q.lineTo(x,y);ink(q,...args)}
 function oval(x,y,w,h,col=white,l=1,fill=null,a=0,b=tau){let q=new Path2D();q.ellipse(x,y,w,h,0,a,b);ink(q,col,l,fill)}
 const dot=(x,y,r,col)=>oval(x,y,r,r,col,0,col)
 function tr(x,y,a,fn){c.save();c.translate(x,y);c.rotate(a);fn();c.restore()}
 c.translate(264,offset)
    const q=min(1,load)
    const plate=p<5?'#909090':p<10?'#ffffff':p<12?'#ff871e':'#ff323c'
    const r=23
    path('M-25 45L-21 65Q-20 75 0 75Q20 75 21 65L25 45Z',white,1.35,bg)
    path('M-29 41V46C-29 51 29 51 29 46V41',white,1.2,bg)
    oval(0,41,29,4.5,white,1.2,bg)
    oval(0,42,r,2.4,coffee,1.15,bg)
    // Fixed metal chamber, shown in cutaway behind the moving piston.
    path('M-25.5 5C-25.5 0 25.5 0 25.5 5','#596279',.9)
    for(const side of [-1,1]){
      const x=side*25.5
      line([[x,5],[x,40.5]],'#9198b0',1.1)
      line([[x,6],[x,13]],white)
      line([[x,35],[x,40]],white)
    }
    path('M-25.5 5Q-25.5 6.5 -19 7M25.5 5Q25.5 6.5 19 7',white,1)
    if(!done && y<36.9){
      const top=y+4, h=42-top
      const tint=c.createLinearGradient(-23,0,23,0)
      for(const [u,a] of [[0,.42],[.12,.26],[.52,.13],[.89,.23],[1,.39]])tint.addColorStop(u,'rgba(64,181,255,'+a+')')
      path('M-23 '+top+'H23V42C23 45.2 -23 45.2 -23 42Z',null,0,tint)
      for(let side of [-1,1])line([[side*23,top],[side*23,41.5]],'#79cbef',.95)
      if(h>6){
        line([[-20,top+2],[-20,top+h*.63]],'#96dfff',1)
        line([[20,top+h*.56],[20,40]],'#69bfe8',.8)

      }
    }
    for(let x of [-13,0,13])tr(x,y-7,0,()=>{
      line([[0,12-offset-y],[0,0]],plate,1.15)
      path('M-2.5 -2.5L0 0L2.5 -2.5',plate,1.15)
    })
    tr(0,y,0,()=>{
      oval(0,4,r,2.4,plate,1.15,bg)
      c.fillStyle=bg;c.fillRect(-r,0,r*2,4)
      for(let a of [-1,1])line([[r*a,0],[r*a,4]],plate,1.15)
      oval(0,0,r,3.8,plate,1.15,bg)
      oval(0,0,14,2,plate,1)
    })
    if(done){
      path('M-4 62Q0 67 4 62',white,1.35)
      tr(35,54+(i-8),.22,()=>path('M0 4C-10 -3 -3 -7 0 -3C3 -7 10 -3 0 4Z',red,.8,red))
    }
    else if(p>9)path('M-5 67Q0 56 5 67Q0 65 -5 67Z',white,1.35,bg)
    else if(p>=7){
      path('M-2.5 62C-3 70 3 70 2.5 62Z','#ff7494',.8,'#ff7494')
      path('M-4.5 60Q-2.5 64 0 60Q2.5 64 4.5 60',white,1.4)
    }
    else path('M-4 61Q-2 65 0 61Q2 65 4 61',white,1.4)
    tr(0,66,0,()=>{
      for(let a of [-1,1]){
        const x=10*a
        if(done)tr(x,-8,0,()=>path('M-4 -1Q0 3 4 -1',white,1.5))
        else if(p>=7){
          c.save();c.scale(a,1)
          if(p>9)path('M14 -12L7 -8L14 -6 M7 -8L15 -9',white,1.55)
          else {
            path('M7 -7Q10 -13 14 -7',white,1.7)
            path('M8 -3L7 1 M11 -3L10 1 M14 -3L13 1',red,1.4)
          }
          if(p>9)tr(13,-5,0,()=>{
            c.scale(1,1.25)
            path('M0 0C-1 2 -3 4 -1.5 5.5Q0 7 1.5 5.5C3 4 1 2 0 0Z','#63caff',.6,'#63caff')
          })
          c.restore()
        }
        else if(p>=4 || (t+1)%4<.15)line([[x+a*3,-11],[x-a*2,-8],[x+a*3,-5]],white,1.5)
        else{oval(x,-8,3.3,4.7,white,1.05,bg);dot(x-a,-6,1.75,white)}
        if(done || (p>=1 && p<7))for(let n=0;n<3;n++)line([[x-2+n*2.5,-1],[x-3+n*2.5,2]],red,1)
      }
    })
    if(p>=4)for(let s of [-1,1])tr(31*s,53,0,()=>{
      c.scale(s,1)
      for(let k=-1;k<=1;k++)line([[2,4*k],[4+4*q,6*k]],red,1.2)
    })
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
     buf.writeUInt16LE(rgb,offset)
     offset+=2
   }
 }
 fs.writeFileSync(out+mode+'.rgb565',buf)
}
// Four piston colours and a dry return stroke.
atlas('chamber',5*heights,233,0,62,46+offset)
// Five expressions, two blinks and three heart positions.
atlas('puck',10,221,46+offset,86,31)
