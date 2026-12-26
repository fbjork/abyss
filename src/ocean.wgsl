struct Frame {
 vp:mat4x4f, sun:mat4x4f, eye:vec4f, info:vec4f,
 lights:array<vec4f,4>, dirs:array<vec4f,4>,
 start:vec4f, goal:vec4f
}
@group(0) @binding(0) var<uniform> f:Frame;
@group(1) @binding(0) var depth:texture_depth_2d;
@group(1) @binding(1) var smp:sampler_comparison;
struct Vertex { @location(0) p:vec3f,@location(1) n:vec3f,@location(2) c:vec3f,@location(3) k:f32 }
struct Out { @builtin(position) pos:vec4f,@location(0) p:vec3f,@location(1) n:vec3f,@location(2) c:vec3f,@location(3) k:f32 }
@vertex fn shadow(v:Vertex)->@builtin(position) vec4f{return f.sun*vec4f(v.p,1);}
@vertex fn vs(v:Vertex)->Out{
 var o:Out;
 o.pos=f.vp*vec4f(v.p,1);
 if v.k>=10. {o.pos=vec4f(v.p.xy,0,1);}
 o.p=v.p;o.n=v.n;o.c=v.c;o.k=v.k;return o;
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
@fragment fn fs(o:Out)->@location(0) vec4f{
 if o.k>=10.{return vec4f(pow(o.c,vec3f(2.2)),o.k-10.);}
 let p=o.p;let t=f.eye.w;let eye=f.eye.xyz;let dist=distance(p,eye);let v=(eye-p)/dist;
 let uv=p.xz+p.y*vec2f(.47,.94);
 let grain=hash(floor(uv*125.));
 let a=noise(uv*1.2)*.41+noise(uv*5.)*.25+noise(uv*17.)*.21+noise(uv*40.)*.13;
 var albedo=o.c;var bump=.08;var ao=1.;
 if o.k>3.5 && o.k<4.5 { bump=.44; albedo*=.65+.36*a+.27*grain; }
 let ground=o.k>.5 && o.k<1.5;
 if ground {
 albedo=mix(vec3f(.16,.24,.2),vec3f(.82,.76,.61),smoothstep(.22,.71,a+grain*.16));
 let g=grid(p.xz);
 for(var i=0;i<4;i++){let r=distance(p.xz,f.lights[i].xz);ao*=.29+.71*smoothstep(.21,1.06,r);}
 var d=length(max(abs(g)-vec2f(.86,.61),vec2f(0)));
 d=min(d,length(max(abs(g-vec2f(4,3))-vec2f(.86,.61),vec2f(0))));
 d=min(d,length(max(abs(g+vec2f(3,4))-vec2f(.86,.61),vec2f(0))));
 ao*=.22+.78*smoothstep(0.,.86,d);
 bump=.29;
 }else if o.k>1.5 && o.k<2.5 {bump=.75;albedo*=.44+a+grain*.24;}
 else if o.k>2.5 && o.k<3.5 {
 let grime=a+grain*.15+.17*noise(uv*vec2f(16.,.82));
 albedo=mix(albedo,vec3f(.23,.14,.08),.87*smoothstep(.76,.89,grime));bump=.19;
 }
 let n=normalize(o.n+bump*(vec3f(grain,noise(uv*37.),noise(uv*22.))-.5));
 let light=normalize(vec3f(.36,1.,-.47));
 let sp=(f.sun*vec4f(p,1)).xyz;
 var vis=0.;
 for(var x=-1;x<=1;x++){for(var y=-1;y<=1;y++){
 vis+=textureSampleCompareLevel(depth,smp,sp.xy*vec2f(.5,-.5)+.5+vec2f(f32(x),f32(y))*.00054,sp.z-.00065)/9.;
 }}
 let ca=caustic(p.xz-p.y*light.xz,t);
 let lit=max(dot(n,light),0.)*vis;
 let fres=pow(1.-clamp(dot(n,v),0.,1.),4.);
 let spec=pow(max(dot(n,normalize(v+light)),0.),36.);
 let ambient=vec3f(.29,.43,.49)*(.82+.18*n.y)+vec3f(.31,.29,.22)*max(0.,dot(n,normalize(vec3f(.42,.46,.8))));
 var col=albedo*(ambient+lit*vec3f(.46,.66,.62)*(.53+ca*1.37))+(spec*vis*.56+fres*.23)*vec3f(.52,.91,1.);
 if o.k<.5 {
 col+=albedo*vec3f(.28,.19,.15)+.11*pow(max(0.,n.y),4.);
 col+=vec3f(.59,.85,1.)*pow(max(dot(n,normalize(v+light)),0.),69.)*.54;
 col*=.83+.22*grain;
 }
 if o.k>3.5 && o.k<4.5 {
 col+=albedo*(.22+.17*n.y);
 col*=.53+.47*smoothstep(.14,1.44,p.y);
 }
 if o.k>2.5 && o.k<3.5 {
 col*=.75+.23*a+.14*grain;
 col+=vec3f(.14,.22,.26)*max(n.y,0.)*vis;
 }
 col*=ao*(.77+.23*smoothstep(0.,.62,p.y+select(0.,1.,ground)));
 if o.c.r>.99 && o.c.g>.72 || o.c.b>.99 && o.c.g>.92 || (o.k>4.5 && o.c.r>.98) {col=o.c*1.4;}
 if o.k>4.5 {col+=albedo*.27+fres*vec3f(.18,.44,.6);}
 if ground {
 let near_rocks=min(length(p.xz-vec2f(4.4,1.6)),length(p.xz-vec2f(-1.42,-4.8)));
 col*=.35+.65*smoothstep(.45,1.81,near_rocks);
 col*=.77+.23*noise(uv*1.7);
 }
 let fog=1.-exp(-max(0.,dist-f.info.z+3.)*.081);
 let shaft=noise((p.xz-light.xz*p.y)*.43+t*.07);
 col=mix(col,vec3f(.012,.34,.43)*(.62+shaft*.84),fog);
 col+=vec3f(.01,.11,.135)*pow(shaft,4.)*smoothstep(0.,4.,p.y+1.);
 // Integrate each helmet beam near the closest point on the viewing ray.
 for(var i=0;i<4;i++){
 let r=p-f.lights[i].xyz;let b=f.dirs[i].xyz;
 let vb=dot(v,b);let along=clamp((dot(r,b)-dot(r,v)*vb)/max(.01,1.-vb*vb),0.,4.);
 let delta=r-b*along;let offset=delta+v*clamp(-dot(v,delta),0.,dist);
 let width=.051+along*.173;
 let glow=exp(-dot(offset,offset)/(width*width))*exp(-along*.72);
 let cone=smoothstep(.95,.995,dot(normalize(r),b))*max(dot(n,-b),0.)/(1.+dot(r,r)*.15);
 col+=vec3f(.68,.86,1.)*(glow*.91+cone*.76);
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
 // Short optical path through the sunlit water above the reef.
 var haze=0.;
 for(var step=0;step<8;step++){
 let samplePos=p+v*f32(step)*.64;
 let sheet=samplePos.xz-samplePos.y*light.xz;
 let ripple=noise(sheet*vec2f(1.6,.13)+t*.08);
 haze+=smoothstep(.46,.98,ripple)*smoothstep(-.7,4.,samplePos.y);
 }
 col+=vec3f(.002,.022,.027)*haze*(.33+shaft)*smoothstep(-3.,6.,-p.z+2.);
 let screen=o.pos.xy/f.info.xy-.5;
 col*=vec3f(.96,1.,1.026);
 col*=1.-.68*dot(screen,screen);
 return vec4f(pow(max(col,vec3f(0.)),vec3f(2.2)),1.);
}
