"use strict";
const model=new DOMParser().parseFromString(document.getElementById('paths').textContent,'image/svg+xml');
const order=['mantle-train','trailing-waves','free-arm','far-rose-mantle','fitted-suit','throat','receding-lock','face','crown','forelock','casting-arm','casting-hand','near-tress','near-rose-mantle','curl-end'];
const strokes=new Map();
function layer(id,paint) {
  if(!order.includes(id)||strokes.has(id)) throw Error('Unexpected layer '+id);
  strokes.set(id,paint);
}
function path(id,index=0) {
  const g=model.getElementById(id);
  const d=(g?.localName==='path'?g:g?.querySelectorAll('path')[index])?.getAttribute('d');
  if(!d) throw Error("No contour "+id+" offset "+index);
  return d;
}
const paper=document.createElement('canvas'), cell=document.createElement('canvas');
paper.width=cell.width=1024;paper.height=cell.height=1536;
const c=cell.getContext('2d'), flat=paper.getContext('2d');
function mark(color,alpha,draw) {
  const a=c.globalAlpha;
  c.globalAlpha=a*alpha;
  c.fillStyle=color;
  draw();
  c.globalAlpha=a;
}
function shape(d) {return typeof d==='string'?new Path2D(d):d}
function fill(d,color,opacity=1){mark(color,opacity,()=>c.fill(shape(d)))}
function line(d,color,width=1,opacity=1){
  mark(color,opacity,()=>{c.strokeStyle=color;c.lineWidth=width;c.stroke(shape(d))});
}
function ellipse(x,y,rx,ry,color,opacity=1){
  mark(color,opacity,()=>{c.beginPath();c.ellipse(x,y,rx,ry,0,0,2*Math.PI);c.fill()});
}
function clip(d,fn){c.save();try {c.clip(shape(d));fn()} finally {c.restore()}}
function palette(g,colors){
  colors.forEach((v,i)=>g.addColorStop(...(Array.isArray(v)?v:[i/(colors.length-1),v])));
  return g;
}
function linear(x1,y1,x2,y2,...colors){return palette(c.createLinearGradient(x1,y1,x2,y2),colors)}
function radial(cx,cy,r,...colors){return palette(c.createRadialGradient(cx,cy,0,cx,cy,r),colors)}

// Interpolate a pressure track. The two rails come from the moving normal.
// A stroke is painted in ribbons so tight turns never acquire a chain of dark dots.
function spline(a,b,d,e,t) {
  return b+.5*t*((d-a)+t*((2*a-5*b+4*d-e)+t*(3*(b-d)+e-a)));
}
function brush(color,opacity,softness,points) {
  if(points.length<2 || points.some(p=>p.length!==3||!p.every(Number.isFinite))) throw Error("Invalid pressure: "+JSON.stringify(points));
  const track=[];
  let span=0;
  for(let i=0;i<points.length-1;i++){
    const a=points[Math.max(0,i-1)],b=points[i],d=points[i+1],e=points[Math.min(points.length-1,i+2)];
    const steps=Math.max(5,Math.ceil(Math.hypot(b[0]-d[0],b[1]-d[1])/2.4));
    for(let j=0;j<steps;j++)track.push(b.map((v,k)=>spline(a[k],v,d[k],e[k],j/steps)));
    span=Math.max(span,b[2],d[2]);
  }
  track.push(points.at(-1));
  if(!span)return;
  let travel=0;
  const seed=track[0][0]*.412+track[0][1]*.885;
  const rails=track.map(([x,y,w],i)=>{
    const a=track[Math.max(0,i-1)],b=track[Math.min(i+1,track.length-1)];
    const dx=b[0]-a[0],dy=b[1]-a[1],r=Math.max(w,0)*.5;
    const k=r/(Math.hypot(dx,dy)||1);
    travel+=Math.hypot(x-a[0],y-a[1]);
    const flex=Math.min(1,r/6)*(.025*Math.sin(travel*.097+seed)+.012*Math.sin(travel*.317-seed));
    return [x,y,-dy*k,dx*k,flex];
  });
  function ribbon(left,right,strength,start=0,end=rails.length){
    if(end-start<2)return;
    c.beginPath();
    for(let i=start;i<end;i++){
      const [x,y,u,v,q]=rails[i],m=left+q;
      c.lineTo(x+u*m,y+v*m);
    }
    for(let i=end-1;i>=start;i--){
      const [x,y,u,v,q]=rails[i],m=right+q*.67;
      c.lineTo(x+u*m,y+v*m);
    }
    c.closePath();c.globalAlpha=strength;c.fill();
  }
  const alpha=Math.max(0,Math.min(1,c.globalAlpha*opacity));
  const feather=Math.max(.012,Math.min(1,softness)),count=Math.min(24,Math.max(2,Math.ceil(span*feather*.65)));
  c.save();
  c.fillStyle=color;
  let applied=0;
  for(let n=0;n<count;n++){
    const t=(n+.5)/count,w=1+(.26-t)*feather;
    const q=(n+1)/count,desired=alpha*(q*q*(3-2*q))*(span>=7?.964:1);
    ribbon(-w,w,(desired-applied)/(1-applied));
    applied=desired;
  }
  if(span>=7){
    const n=Math.min(15,Math.ceil(span*.34));
    for(let j=0;j<n;j++){
      const a=.5+.5*Math.sin(127.45*j+seed),b=.5+.5*Math.cos(43.29*j-seed);
      const edge=(j%2?1:-1)*(.29+.72*a)*(1-.44*feather);
      const begin=Math.floor(.28*b*rails.length),end=Math.ceil((.70+.30*a)*rails.length);
      ribbon(edge-.009-b*.035,edge+.008,alpha*(.035+.075*b),begin,end);
    }
  }
  c.restore();
}
function develop(selection) {
  flat.fillStyle='#fff';flat.fillRect(0,0,1024,1536);
  for(const id of order) {
    if(!strokes.has(id)) {if(selection==='all')throw Error('Missing '+id);continue}
    if(selection!=='all'&&selection!=='preview'&&!selection.split(',').includes(id))continue;
    c.reset();
    c.lineJoin=c.lineCap='round';
    try {strokes.get(id)()} catch(e){throw Error(id+' '+e.stack)}
    flat.drawImage(cell,0,0);
  }
  const out=document.createElement('pre');
  out.id='exported';
  out.textContent=paper.toDataURL('image/png').split(',')[1];
  document.body.appendChild(out);
}
