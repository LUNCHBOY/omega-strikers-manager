# Warp Shot • private study

Author new original game illustration as JS canvas layers. Figure coordinates are 1024×1536. Model.svg supplies approved geometry only. Do not edit the model or any previous images. Study approved by python tools/art_stages.py EstelleWarpShot study. Use the actual supplied assets/ui/plays/estelle_goal.jpg at close scale to match paint treatment and estelle_concept.jpg for costume. Use the model.png and model.svg beside this folder for the exact pose, perspective and fastenings. No other generations, no prior submissions. Original layers are standalone plain JS scripts in this folder.

Use this structure in each file. Scope file variables within a block.
```
{
const shade='#252646';
layer('free-arm',()=>{
  const arm=path('low-sleeve');
  fill(arm,shade);
  clip(arm,()=>{
    brush('#555eb5',.25, .32, [[200,485,0],[180,530,24],[160,632,32],[112,809,1]]);
  });
  line(arm,'#1b1b39',1,.8);
});
}
```
Implement each assigned group via layer('id',()=>{…}); Registration order handled by me. Functions available in every callback

- c is CanvasRenderingContext2D. All colors CSS #rrggbb or rgba(...) with # where appropriate.
- path(id, index=0) returns SVG d string from original model path identified by id, or zero-based descendant path within named group, excluding uses. Handles only raw d, not transforms.
- fill(d,color,opacity=1), line(d,color,width=1,opacity=1), clip(d,callback), ellipse(x,y,rx,ry,color,opacity=1) use canvas Path2D. Color may be a gradient. linear(x1,y1,x2,y2,...colors), radial(cx,cy,r,...colors) take CSS colors equally spaced or [offset,color] pairs.
- brush(color,opacity,softness,points) lays a pressure-controlled raster brush mark in the given CSS color, using the diameter in pixels at each point, smooth Catmull-Rom. Points are arrays [[x,y,diameter],…]. Two points minimum, tip diameters may be zero. Softness from 0 for near-chisel to 1 for soft edge. Use 0.08 to 0.3 for real firm brushwork, .5-.85 for a softer transition. Example brush('#a5ccff',.6,.22,[[308,215,1],[337,247,16],[346,269,12],[322,296,0]]). Each stroke varies like a flat brush with individual wisps. Work LARGE under small. No global textures, no generic shiny bevels or graphic cel blocks, no uniform highlights, keep strongest accents on face and release.
- in order, groups are mantle-train, trailing-waves, free-arm, far-rose-mantle, fitted-suit, throat, receding-lock, face, crown, forelock, casting-arm, casting-hand, near-tress, near-rose-mantle, curl-end.
