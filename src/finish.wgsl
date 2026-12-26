// Linear radiance and view depth are resolved together before this pass.
@group(0) @binding(0) var scene:texture_2d<f32>;
@group(0) @binding(1) var linear_sampler:sampler;
@vertex fn screen(@builtin(vertex_index) id:u32)->@builtin(position) vec4f{
 return vec4f(f32(id & 1u)*4.-1.,f32(id >> 1u)*4.-1.,0.,1.);
}

fn sample_scene(uv:vec2f)->vec4f{
 return textureSampleLevel(scene,linear_sampler,uv,0.);
}
fn bright(col:vec3f)->vec3f{
 return min(col,vec3f(4.))*smoothstep(.4,1.45,dot(col,vec3f(.24,.64,.12)));
}
// Compare both sides of the pixel so a sloping plane contributes no occlusion.
fn horizon(delta:f32,span:f32)->f32{
 return delta*inverseSqrt(delta*delta+span*span)*(1.-smoothstep(.04,.55,abs(delta)));
}
@fragment fn develop(@builtin(position) pixel:vec4f)->@location(0) vec4f{
 let dims=vec2f(textureDimensions(scene));
 let uv=pixel.xy/dims;
 let center=sample_scene(uv);
 let z=max(.1,center.a);
 let meters=z*.56/dims.y;
 var occlusion=0.;
 var halo=vec3f(0.);
 let angle0=6.283*fract(52.982*fract(dot(pixel.xy,vec2f(.06711056,.00583715))));
 var axis=vec2f(cos(angle0),sin(angle0));
 let rotation=mat2x2f(.36236,.93204,-.93204,.36236);
 for(var i=0;i<10;i++){
   let fraction=(f32(i)+.5)*.1;
   let radius=1.4+fraction*fraction*min(.34/meters,dims.y*.028);
   let step=axis*radius/dims;
   let front=sample_scene(uv+step);
   let back=sample_scene(uv-step);
   let angle=horizon(z-front.a,radius*meters)+horizon(z-back.a,radius*meters);
   occlusion+=clamp(angle-.095,0.,1.);
   halo+=(bright(front.rgb)+bright(back.rgb))*(1.-fraction);
   axis=rotation*axis;
 }
 let shade=exp(-.136*occlusion);
 var radiance=center.rgb*shade+halo*.016;
 // Filmic shoulder preserves colour in bright caustics and emissive lamps.
 radiance*=1.23;
 let c=radiance*(1.86*radiance+.24)/(radiance*(1.74*radiance+.79)+.225);
 let l=dot(c,vec3f(.21,.72,.07));
 let grain=fract(52.982*fract(dot(pixel.xy,vec2f(.06711056,.00583715))))-.5;
 return vec4f(max(vec3f(0.),mix(vec3f(l),c,1.045)+grain*.009*sqrt(c)),1.);
}
