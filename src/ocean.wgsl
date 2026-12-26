struct Frame {
 vp:mat4x4f, sun:mat4x4f, eye:vec4f, info:vec4f,
 lights:array<vec4f,4>, dirs:array<vec4f,4>,
 start:vec4f, goal:vec4f
}
@group(0) @binding(0) var<uniform> f:Frame;
@group(1) @binding(0) var depth:texture_depth_2d;
@group(1) @binding(1) var smp:sampler_comparison;
struct Vertex { @location(0) p:vec3f,@location(1) n:vec3f,@location(2) c:vec3f,@location(3) k:f32,@location(4) skin:vec2f }
struct Out { @builtin(position) pos:vec4f,@location(0) p:vec3f,@location(1) n:vec3f,@location(2) c:vec3f,@location(3) k:f32,@location(4) skin:vec2f }
@vertex fn shadow(v:Vertex)->@builtin(position) vec4f{return f.sun*vec4f(v.p,1);}
@vertex fn vs(v:Vertex)->Out{
 var o:Out;
 o.pos=f.vp*vec4f(v.p,1);
 if v.k>=10. {o.pos=vec4f(v.p.xy,0,1);}
 o.p=v.p;o.n=v.n;o.c=v.c;o.k=v.k;o.skin=v.skin;return o;
}
fn hash(a:vec2f)->f32{
 var p=fract(a.xyx*vec3f(.1031,.103,.0973));p+=dot(p,p.yzx+33.33);return fract((p.x+p.y)*p.z);
}
fn noise(p:vec2f)->f32{
 let i=floor(p);let s=fract(p);let u=s*s*(3.-2.*s);
 return mix(mix(hash(i),hash(i+vec2f(1,0)),u.x),mix(hash(i+vec2f(0,1)),hash(i+vec2f(1)),u.x),u.y);
}
fn caustic(p:vec2f,t:f32)->f32{
 var q=p*.97;
 q+=.26*sin(3.*q.yx+t)+.1*sin(6.*q.yx-t*.7);
 var d=vec2f(9.);
 for(var i=-1;i<=1;i++){for(var j=-1;j<=1;j++){
 let g=vec2f(f32(i),f32(j));let b=g+0.5+.39*sin(6.28*vec2f(hash(floor(q)+g),hash(floor(q)+g+41.))+t*.58)-fract(q);
 let a=dot(b,b);d=vec2f(min(d.x,a),min(d.y,max(d.x,a)));
 }}
 return exp(-22.*abs(d.x-d.y))*(.24+noise(p*2.-t)*1.2);
}
fn grid(p:vec2f)->vec2f{return vec2f(dot(p,vec2f(.8,.6)),dot(p,vec2f(-.6,.8)));}
@group(1) @binding(2) var maps:texture_2d_array<f32>;
@group(1) @binding(3) var repeat_smp:sampler;

struct Surface { color:vec4f, detail:vec4f }
fn sample_map(id:i32,uv:vec2f,footprint:f32)->Surface{
 let mip=max(0.,log2(footprint*1024.)-.55);
 return Surface(textureSampleLevel(maps,repeat_smp,uv,id*2,mip),
                textureSampleLevel(maps,repeat_smp,uv,id*2+1,mip));
}
fn daylight(p:vec3f)->f32{
 let sp=(f.sun*vec4f(p,1)).xyz;
 var vis=0.;
 for(var x=-1;x<=1;x++){for(var y=-1;y<=1;y++){
 let offset=vec2f(f32(x),f32(y))*.00054;
 vis+=textureSampleCompareLevel(depth,smp,sp.xy*vec2f(.5,-.5)+.5+offset,sp.z-.00047)/9.;
 }}
 return vis;
}
fn luminance(c:vec3f)->f32{return dot(c,vec3f(.26,.63,.11));}
@fragment fn ui(o:Out)->@location(0) vec4f{
 // Bathymetry for the operations chart, in local panel coordinates.
 let coords=o.pos.xy/f.info.xy;
 let p=(coords-.5)*f.info.xy/min(f.info.x/1.77778,f.info.y);
 let q=p*4.;
 let ridge=abs(q.x+.9-.41*sin(q.y*2.6)-.38*noise(q*2.1));
 let z=.46*noise(q)+.24*noise(q*2.)+.13*noise(q*5.)+.056*noise(q*11.)+.02*noise(q*24.)+.21*min(ridge,1.);
 let levels=z*31.;
 let aa=max(.035,fwidth(levels));
 let contour=1.-smoothstep(.013,.013+aa,abs(fract(levels)-.5));
 if o.k>11.5{
    let gridline=1.-smoothstep(.0,.014,min(abs(fract(p.x*10.)-.5),abs(fract(p.y*10.)-.5)));
    let chart=mix(vec3f(.003,.014,.033),vec3f(.015,.14,.163),smoothstep(.24,.92,z));
    return vec4f(chart+vec3f(.025,.108,.116)*(contour+.27*gridline),1.);
 }
 return vec4f(pow(o.c,vec3f(2.2)),o.k-10.);}
@fragment fn fs(o:Out)->@location(0) vec4f{
 let p=o.p;
 let footprint=max(length(dpdx(p)),length(dpdy(p)));

 let t=f.eye.w;
 let eye=f.eye.xyz;
 let dist=distance(p,eye);
 let v=(eye-p)/dist;
 // Suspended sediment. Fade particles near the lens and at the horizon.
 if o.k>8.35 && o.k<8.5 {
    let normal=normalize(o.n);
    let facing=abs(dot(normal,v));
    let sparkle=pow(max(0.,dot(normal,normalize(v+vec3f(.34,.84,-.3)))),22.);
    let bubble=vec3f(.022,.16,.21)+vec3f(.71,.92,1.)*(pow(1.-facing,3.)+sparkle*2.);
    return vec4f(bubble,1./o.pos.w);
 }
 if o.k>8.2 && o.k<8.35 {
    let radius=length(o.n.xy);
    if radius>.98 || dist<1.8 {discard;}
    let glint=(1.-radius*radius)*smoothstep(1.8,4.,dist)*exp(-dist*.083);
    return vec4f(vec3f(.005,.06,.085)+vec3f(.95,1.2,1.3)*glint*glint,1./o.pos.w);
 }
 if o.k>8.5 && f.info.z<0. {
    // Orthographic Earth, in the same 1600 x 900 coordinates as the base markers.
    let pixel=(o.pos.xy-.5*f.info.xy)/min(f.info.x/1600.,f.info.y/900.)+vec2f(800.,450.);
    let disk=(pixel-f.goal.xy)/f.goal.z;
    let radius=length(disk);
    let cell=pixel/4.;
    let seed=hash(floor(cell));
    let stars=smoothstep(.98,1.,seed)*exp(-95.*dot(fract(cell)-.5,fract(cell)-.5));
    let sun=normalize(vec3f(-.76,.67,.24));
    let light=clamp(dot(vec3f(disk.x,-disk.y,0.),sun)*.5+.52,.05,1.);
    let halo=vec3f(.045,.47,1.)*light*light;
    var color=vec3f(.0006,.003,.009)+stars*vec3f(.56,.79,1.)
       +halo*(.22*exp(-8.*abs(radius-1.))+1.3*exp(-78.*abs(radius-1.)));
    if radius<1. {
       let n=vec3f(disk.x,-disk.y,sqrt(max(0.,1.-radius*radius)));
       let uv=vec2f(fract(.5+(atan2(n.x,n.z)+f.goal.w)/6.2831853),.5-asin(n.y)/3.14159265);
       let texel=textureSampleLevel(maps,repeat_smp,vec2f(fract(uv.x*2.),uv.y),8+i32(uv.x*2.),0.);
       let daylight=max(0.,dot(n,sun));
       let ocean=smoothstep(.012,.062,texel.b-texel.r);
       let water=vec3f(.004,.075,.16)*(.45+texel.b*3.);
       let land=pow(texel.rgb,vec3f(2.1))*vec3f(.7,.91,.98);
       let albedo=mix(land,water,ocean);
       let cloud=clamp(texel.a*1.85,0.,1.);
       let shine=pow(max(dot(n,normalize(sun+vec3f(0.,0.,1.))),0.),48.);
       color=mix(albedo,vec3f(.61,.8,1.),cloud)*(.044+daylight*1.4)
          +vec3f(.37,.7,.85)*shine*ocean*(1.-cloud)
          +halo*pow(1.-n.z,2.)*1.9+vec3f(.001,.004,.012);
       let grid=abs(fract(uv*vec2f(24.,12.)+.5)-.5);
       color+=vec3f(.002,.015,.021)*(1.-smoothstep(.0,.012,min(grid.x,grid.y)));
    }
    return vec4f(color,50.);
 }
 if o.k>8.5 {
    let d=-v;
    let q=d.xz*2.6/max(.053,d.y+.105);
    let w=q+vec2f(noise(q*1.4+t*.24),noise(q*2.2-t*.19))*.47;
    let ripple=noise(w*3.-t*.3)*.44+noise(w*8.+t*.5)*.34+noise(w*21.)*.22;
    let alignment=dot(d,normalize(vec3f(.61,.32,-.73)));
    let glare=pow(max(0.,alignment),38.);
    let rays=noise(vec2f(atan2(d.z,d.x)*36.+t*.15,d.y*2.));
    let brightness=smoothstep(.04,.35,d.y);
    let wave=pow(1.7*ripple,4.)+.45*caustic(w*1.6,t);
    var sky=vec3f(.003,.036,.057)+vec3f(.005,.08,.106)*rays;
    sky+=brightness*(.2+glare*2.)*(.26+wave)*vec3f(.08,.69,.8);
    return vec4f(sky,60.);
 }
 let shoulder=f.info.z<8.;

 let uv=p.xz+p.y*vec2f(.47,.94);
 let grain=hash(floor(uv*651.));
 let a=noise(uv*1.2)*.41+noise(uv*5.)*.25+noise(uv*17.)*.21+noise(uv*40.)*.13;
 var albedo=o.c;
 var n=normalize(o.n+vec3f(0.,.0001,0.));
 var rough=.57;
 var ao=1.;
 let ground=o.k>.5 && o.k<1.5;
 let rock=o.k>1.5 && o.k<2.5;
 let hull=o.k>2.5 && o.k<3.5;
 let reef=o.k>3.5 && o.k<4.5;
 let alien=o.k>4.5 && o.k<5.5;
 let suit=o.k>5.5 && o.k<7.5;
 if ground {
 let sand=sample_map(0,p.xz/6.,footprint/6.);
 let gravel=sample_map(1,p.xz/8.,footprint/8.);
 let mixture=smoothstep(.48,.78,a+.08*(noise(p.xz*.39)-.5));
 let base=mix(sand.color,gravel.color,mixture);
 let surface=mix(sand.detail,gravel.detail,mixture);
 let ripple=cos(13.*p.z+2.*sin(p.x*2.)+noise(p.xz)*6.);
 albedo=mix(vec3f(luminance(base.xyz)),base.xyz,.34)*vec3f(.97,1.16,1.12);
 albedo*=1.09+.077*ripple*(1.-mixture);
 n=normalize(vec3f((surface.x-.5)*1.04,1.,(.5-surface.y)*1.04+.09*ripple));
 rough=surface.w;
 ao=.38+.62*base.a;
 let g=grid(p.xz);
 for(var i=0;i<4;i++){if f.lights[i].w<.5 {continue;}let r=distance(p.xz,f.lights[i].xz-f.dirs[i].xz*.44);ao*=.24+.76*smoothstep(.14,.87,r);}
 var d=length(max(abs(g)-vec2f(.86,.61),vec2f(0)));
 d=min(d,length(max(abs(g-vec2f(4,3))-vec2f(.86,.61),vec2f(0))));
 d=min(d,length(max(abs(g+vec2f(3,4))-vec2f(.86,.61),vec2f(0))));
 ao*=.19+.81*smoothstep(0.,.75,d);
 ao*=smoothstep(3.22,4.44,length(p.xz-vec2f(-8.2,-4.)));
 let near_rocks=min(length(p.xz-vec2f(4.4,1.6)),length(p.xz-vec2f(-1.42,-4.8)));
 ao*=.28+.72*smoothstep(.45,1.81,near_rocks);
 }else if rock || hull {
 // World-space triplanar projection keeps texel density across the curved hull.
 let scale=select(.68,.25,hull);
 let id=select(2,3,hull);
 let q=p*scale;
 let wx=pow(abs(n),vec3f(5.));
 let w=wx/max(.001,wx.x+wx.y+wx.z);
 let x=sample_map(id,vec2f(q.z,-q.y),footprint*scale);
 let y=sample_map(id,q.xz,footprint*scale);
 let z=sample_map(id,vec2f(q.x,-q.y),footprint*scale);
 let base=x.color*w.x+y.color*w.y+z.color*w.z;
 let surface=x.detail*w.x+y.detail*w.y+z.detail*w.z;
 let d=surface.xy-.5;
 let perturb=vec3f(0.,d.y,d.x)*w.x+vec3f(d.x,0.,-d.y)*w.y+vec3f(d.x,d.y,0.)*w.z;
 n=normalize(n+perturb*select(2.3,1.4,hull));
 rough=surface.w;
 ao=.38+.62*base.a;
 if rock {
 albedo=base.rgb*(.32+.38*a+.12*grain)+o.c*.19;
 ao*=.55+.45*smoothstep(.04,.48,p.y);
 }else{
 let rust=1.-smoothstep(.19,.39,base.r+.22*(a-.5)+.09*(grain-.5));
 albedo=mix(o.c*(.46+base.r*1.05),vec3f(.23,.125,.065),rust*.93);
 albedo*=.75+.27*a+.16*grain;
 rough=clamp(rough*.82+rust*.28,.21,1.);
 ao*=.61+.39*smoothstep(.04,.8,p.y);
 }
 }else if suit {
 // High-frequency pitting, scuffed enamel and exposed metal.
 let plane=select(p.xy,p.zy,abs(n.x)>abs(n.z));
 let wear=sample_map(3,select(plane,p.xz,abs(n.y)>.82)*1.64,footprint*1.64);
 let chips=1.-smoothstep(.15,.26,wear.color.r+.19*(grain-.5));
 let brushed=noise(uv*vec2f(85.,1200.));
 rough=select(.32+.22*brushed,.09,o.k>6.5);
 let scratches=smoothstep(.79,.91,brushed*.59+grain*.41);
 albedo=mix(albedo,vec3f(.31,.34,.33),chips*.78);
 albedo*=.63+.22*grain+.29*wear.color.r;
 albedo+=.16*scratches;
 n=normalize(n+vec3f(wear.detail.xy-.5,grain-.5)*.115);
 }else if reef{
 let fleck=noise(uv*58.);
 albedo*=.43+.35*a+.34*grain+.31*fleck;
 if o.c.g>.5 {
    albedo*=.71+.37*noise(uv*22.)+.13*sin(54.*p.y);
    albedo+=vec3f(.21,.12,.04)*smoothstep(.8,.95,fleck);
 }
 n=normalize(n+vec3f(grain-.5,a-.5,.5-grain)*.33);
 ao=.58+.42*smoothstep(.09,1.5,p.y);
 }
 let light=normalize(vec3f(.36,1.,-.47));
 let vis=daylight(p);
 let projected=p.xz-p.y*vec2f(.36,-.47);
 let ca=caustic(projected*.81,t);
 let sunField=noise(projected*.38+vec2f(.1,.04)*t);
 let sunlit=vis*(.51+.66*smoothstep(.18,.76,sunField));
 let lit=max(dot(n,light),0.)*sunlit;
 let fres=pow(1.-clamp(dot(n,v),0.,1.),3.);
 let spec=pow(max(dot(n,normalize(v+light)),0.),mix(136.,12.,rough));
 let ambient=vec3f(.15,.32,.39)*(.76+.24*n.y)+vec3f(.32,.33,.28)*max(0.,dot(n,normalize(vec3f(.42,.46,.8))));
 var col=albedo*(ambient+lit*vec3f(.51,.78,.78)*(.68+ca*1.64));
 col+=vec3f(.67,.94,1.)*(spec*sunlit*pow(1.-rough,2.)*1.65+fres*(.055+.18*max(0.,n.y)));
 if suit || reef {
 col+=albedo*vec3f(.35,.19,.13)*(.78+.32*n.y);
 }
 if suit {
 let rim=pow(max(dot(n,normalize(vec3f(-.22,.84,-.44))),0.),4.);
 col+=vec3f(.61,.86,1.)*(rim*.34+.10*fres+.28*pow(max(n.y,0.),12.));
 if o.k>6.5 {
 let reflected=reflect(-v,n);
 col+=vec3f(.22,.59,.65)*smoothstep(.1,.81,reflected.y)+vec3f(.7,.95,1.)*smoothstep(.97,1.,dot(reflected,light));
 }
 }
 if hull {col+=vec3f(.1,.17,.2)*max(n.y,0.)*vis;}
 col*=ao;
 if o.c.r>.99 && o.c.g>.78 || o.c.b>.99 && o.c.g>.92 || (alien && o.c.r>.98) {col=o.c*1.54;}
 if alien && o.k>=5.15 {
    let facets=noise(uv*67.)+.47*noise(uv*141.);
    n=normalize(n+vec3f(facets-.75,grain-.5,.5-grain)*.12);
    let rim=pow(1.-abs(dot(n,v)),2.);
    let key=normalize(vec3f(-.54,.73,.33));
    let edge=max(dot(n,key),0.);
    let gloss=pow(max(dot(n,normalize(key+v)),0.),37.);
    let back=pow(max(dot(n,normalize(vec3f(.85,.53,.05))),0.),6.);
    col=albedo*(.21+.7*edge)*(.46+.55*facets)+vec3f(.29,.78,.92)*(rim*.42+gloss*.92+back*.38);
    if o.c.r>.98 || o.c.b>.99 {col=o.c*(1.86+.35*sin(4.*t+p.y*5.));}
 }

 if alien && o.k<5.15 {
    // Diffuse skin with soft transmitted light at the gill edges.
    let skin=o.skin;
    let folds=noise(skin*12.);
    let freckle=noise(skin*43.+folds*1.6);
    let hide=noise(skin*5.9+vec2f(folds,.38*freckle));
    let pores=noise(skin*132.);
    let bands=smoothstep(.53,.81,hide+.2*freckle);
    let spots=smoothstep(.675,.85,freckle+.11*pores);
    albedo*=mix(vec3f(1.07,1.04,.94),vec3f(.36,.53,.57),bands);
    albedo*=1.-.48*spots+.17*(pores-.5);
    albedo+=vec3f(.29,.23,.11)*smoothstep(.81,.92,pores)*smoothstep(.53,.81,folds);
    let sunward=normalize(vec3f(-.47,.81,.38));
    let facing=clamp(dot(n,sunward)*.63+.46,0.,1.);
    let rim=pow(1.-abs(dot(n,v)),2.);
    let soft=pow(max(0.,dot(n,normalize(sunward+v))),9.);
    col=albedo*(.41+.72*facing+.16*ca)*vec3f(1.23,1.,.88)
        +albedo*rim*vec3f(.46,.27,.18)+vec3f(.046,.059,.048)*soft;
    if o.c.r>.98 || o.c.b>.99 {col=o.c*1.81;}
 }
 if ground {
 let pool=exp(-dot(p.xz-vec2f(-2.4,2.),p.xz-vec2f(-2.4,2.))*.043);
 col+=vec3f(.83,.89,.72)*ca*vis*(.17+.46*sunField+.49*pool)*ao;
 col+=vec3f(.093,.16,.143)*pool*ao*vis;
 }
 if hull {
 col+=albedo*vec3f(.39,.23,.106)*max(0.,n.z+.24);
 col+=vec3f(.034,.077,.092)*max(n.y,0.);
 if p.x>4. && p.z< -2. { col+=vec3f(.36,.28,.19)*albedo*smoothstep(0.,.65,n.z); }
 }
 let path=max(0.,dist-f.info.z+4.);
 let transmission=exp(-vec3f(.076,.049,.041)*path*select(1.,.44,suit || hull || alien));
 let haze=vec3f(.008,.293,.371)*(.74+.7*sunField);
 col=mix(haze,col,transmission);
 if alien && o.c.r>.98 {col+=vec3f(.38,.034,.01);}
 // Integrate the illuminated water column along the view ray.
 var shafts=0.;
 for(var j=0;j<10;j++){
 let point=p+v*(f32(j)*.56);
 let sheet=point.xz-point.y*vec2f(.36,-.47);
 let beam=noise(sheet*vec2f(1.8,.17)+t*.076);
 shafts+=smoothstep(.43,.94,beam)*smoothstep(.12,4.,point.y)*noise(sheet*.42+t*.086);
 }
 col+=vec3f(.002,.047,.052)*shafts*smoothstep(-2.,8.,path+p.y);
 // Closest approach to each helmet light, clipped at the opaque surface.
 for(var i=0;i<4;i++){
 if f.lights[i].w<.5 {continue;}
 let r=p-f.lights[i].xyz;let b=f.dirs[i].xyz;
 let vb=dot(v,b);let along=clamp((dot(r,b)-dot(r,v)*vb)/max(.01,1.-vb*vb),0.,4.);
 let delta=r-b*along;let offset=delta+v*clamp(-dot(v,delta),0.,dist);
 let width=.064+along*.27;
 let glow=exp(-dot(offset,offset)/(width*width))*exp(-along*1.28);
 let cone=smoothstep(.95,.995,dot(normalize(r),b))*max(dot(n,-b),0.)/(1.+dot(r,r)*.3);
 col+=vec3f(.75,.9,1.)*(glow*select(1.04,.55,shoulder)+cone*.48);
 }
 // Broad patches of direct light through gaps between waves.
 if !shoulder {
    let window=projected-vec2f(-1.6,.4);
    let band=dot(window,vec2f(.85,-.53))+.43*sin(projected.x+t*.36);
    let pool=exp(-.34*band*band)+.67*exp(-.8*(band-4.)*(band-4.));
    let beam=pool*(.64+noise(projected*.52+t*.063));
    if ground || rock || reef {
        col*=.68+.39*beam+.21*sunField;
        col+=vec3f(.18,.21,.18)*vis*beam*ao*(.48+ca);
    }
    if suit {
        col+=vec3f(.37,.56,.64)*pow(max(0.,dot(n,light)),5.)*vis;
    }
    col+=vec3f(.046,.14,.16)*beam*shafts*.18;
 }
 if ground && f.info.w>0. {
 let g=grid(p.xz);let d=abs(fract(g)-.5);
 let edge=min(d.x,d.y);
 let fade=1.-smoothstep(3.5,4.5,max(abs(g.x),abs(g.y)));
 let ring=abs(length(p.xz-f.start.xz)-.67);
 let goal=abs(max(abs(g.x-f.goal.x),abs(g.y-f.goal.y))-.31);
 let ui=max(1.-smoothstep(.006,.021,edge),.08)*fade*.56;
 let marker=1.-smoothstep(.018,.055,select(min(ring,goal),ring,distance(p.xz,f.start.xz)<.85));
 col=mix(col,vec3f(.24,1.,1.),max(ui,marker));
 }
 // Local spill from recessed work lamps.
 let local=p.xz+vec2f(0.,9.);
 let pipe=vec2f(dot(local,vec2f(.978,-.208)),dot(local,vec2f(.208,.978)));
 let band=vec3f((fract((pipe.x+1.6)/3.2)-.25)*3.2,p.y-2.42,pipe.y-1.57);
 let lightDist=length(band);
 if hull && p.x<4.8 && lightDist<.32 && abs(band.y)<.11 && abs(band.x)<.25 {col=vec3f(1.58,1.12,.68);}
 if hull && o.c.r>.99 && o.c.g>.78 {col=vec3f(1.48,.91,.53);}
 col+=vec3f(.78,.34,.085)*exp(-lightDist*3.95);
 if shoulder {
 let column=vec2f(atan2(v.z,v.x)*20.,v.y*2.1);
 let scatter=noise(column+t*.09)*.7+.3*noise(column*3.-t*.22);
 col+=vec3f(.024,.23,.29)*scatter*scatter*smoothstep(1.,12.,dist);
 if suit && dist<2. {
 col*=.82+grain*.2;
 col+=vec3f(.11,.18,.21)*fres;
 }
 }
 // Light falls off rapidly beyond the damaged hatch seal.
 let inside=dot(p.xz-vec2f(6.94,-4.9),vec2f(.497,-.868));
 if hull && p.x>4. && p.z< -3. && o.c.g<.78 {
    col*=1.-.81*smoothstep(.1,2.8,inside);
 }
 if shoulder {
    let ray=-v;
    let u=(ray.z+.76)/(max(.04,.41-ray.y));
    let beams=.55*noise(vec2f(u*9.+.15*t,ray.y))+.3*noise(vec2f(u*27.-.1*t,ray.y))+.15*noise(vec2f(u*92.,t*.2));
    col+=vec3f(.29,.69,.79)*pow(beams,3.)*smoothstep(1.6,11.,dist)*smoothstep(-.18,.32,ray.y);
 }
 if o.k>7.5 {col=o.c*1.55;}
 if alien && (o.k<4.95 || (o.k>5.15 && o.k<5.25)) {col+=f.goal.w*vec3f(1.,.4,.18);}
 // Distinct water conditions around the wreck, hot vents and deep shelter.
 if f.start.w==1. {col*=vec3f(.73,.88,1.08);}
 if f.start.w==2. {col*=vec3f(1.13,1.,.79);}
 if f.start.w==3. {col*=vec3f(.85,.69,.94);}
 let screen=o.pos.xy/f.info.xy-.5;
 col*=1.-.61*dot(screen,screen);
 return vec4f(pow(max(col,vec3f(0.)),vec3f(2.2)),1./o.pos.w);
}
