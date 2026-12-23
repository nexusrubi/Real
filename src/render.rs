//! OpenGL viewport renderer. Runs inside an egui paint callback.
use crate::{camera::Camera, mesh::*, scene::*};
use egui_glow::glow::{self, HasContext};
use glam::{Mat4, Vec3};
use std::{collections::HashMap, sync::Arc};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shading { Wire, Solid, Material }

/// CPU-side geometry, ready to upload.
#[derive(Default)]
pub struct Geo { pub tri: Vec<f32>, pub batches: Vec<(u16, i32, i32)>, pub lines: Vec<f32> }
const STRIDE: usize = 9; // pos3 normal3 uv2 mask1

pub fn geo(m: &Mesh, angle: f32, mask: Option<&[f32]>, lines: bool) -> Geo {
    let cn = corner_normals(m, angle);
    let mut g = Geo { tri: Vec::with_capacity(m.tri_count() * 3 * STRIDE), ..Default::default() };
    let mut order: Vec<usize> = (0..m.faces.len()).collect();
    order.sort_by_key(|i| m.faces[*i].mat);
    for i in order {
        let f = &m.faces[i];
        let start = (g.tri.len() / STRIDE) as i32;
        for t in m.triangulate_face(f) {
            for c in t {
                let v = f.v[c] as usize;
                let (p, n, u) = (m.pos[v], cn[i][c], f.uv[c]);
                g.tri.extend([p.x, p.y, p.z, n.x, n.y, n.z, u.x, u.y, mask.map_or(0.0, |k| k.get(v).copied().unwrap_or(0.0))]);
            }
        }
        let n = (g.tri.len() / STRIDE) as i32 - start;
        match g.batches.last_mut() {
            Some(b) if b.0 == f.mat => b.2 += n,
            _ => g.batches.push((f.mat, start, n)),
        }
    }
    if !lines { return g; }
    for e in m.edges() {
        for v in e {
            g.lines.extend(m.pos[v as usize].to_array());
        }
    }
    g
}

pub struct DrawObj {
    pub id: u64,
    pub ver: u64,
    pub model: Mat4,
    pub geo: Option<Arc<Geo>>,
    pub mats: Vec<Material>,
    pub selected: bool,
    pub active: bool,
    pub wire: bool,
}
/// Coloured primitives in world space: pos3 rgba4.
#[derive(Default)]
pub struct Overlay { pub tris: Vec<f32>, pub lines: Vec<f32>, pub points: Vec<f32> }
impl Overlay {
    pub fn v(b: &mut Vec<f32>, p: Vec3, c: [f32; 4]) { b.extend([p.x, p.y, p.z, c[0], c[1], c[2], c[3]]); }
}

pub struct Frame {
    pub cam: Camera,
    pub objs: Vec<DrawObj>,
    pub overlay: Arc<Overlay>,
    pub shading: Shading,
    pub xray: bool,
    pub grid: bool,
    pub checker: bool,
    pub point_size: f32,
    pub outline: bool,
    /// Particles, see `vfx::quads`.
    pub fx: Vec<f32>,
}

struct Gpu { ver: u64, vao: glow::VertexArray, vbo: glow::Buffer, lvao: glow::VertexArray, lvbo: glow::Buffer, batches: Vec<(u16, i32, i32)>, lines: i32 }

pub struct Renderer {
    lit: glow::Program,
    flat: glow::Program,
    col: glow::Program,
    grid: glow::Program,
    edge: glow::Program,
    blit: glow::Program,
    objs: HashMap<u64, Gpu>,
    tex: HashMap<u64, Option<glow::Texture>>,
    dyn_vao: glow::VertexArray,
    dyn_vbo: glow::Buffer,
    fx: glow::Program,
    fx_vao: glow::VertexArray,
    fx_vbo: glow::Buffer,
    empty: glow::VertexArray,
    mask: Option<(glow::Framebuffer, glow::Texture, i32, i32)>,
    ms: Option<Ms>,
}
/// Our own antialiased target, so the window itself needs no special pixel format.
struct Ms { fb: glow::Framebuffer, col: glow::Renderbuffer, dep: glow::Renderbuffer, rfb: glow::Framebuffer, tex: glow::Texture, w: i32, h: i32 }

const LIT_V: &str = "layout(location=0) in vec3 p; layout(location=1) in vec3 n; layout(location=2) in vec2 uv; layout(location=3) in float mk;
uniform mat4 vp, model; uniform mat3 nm; out vec3 wp, wn; out vec2 vuv; out float vmk;
void main(){ vec4 w = model*vec4(p,1.); wp=w.xyz; wn=nm*n; vuv=uv; vmk=mk; gl_Position=vp*w; }";
const LIT_F: &str = "in vec3 wp, wn; in vec2 vuv; in float vmk; out vec4 o;
uniform vec3 eye, right, up, fwd; uniform vec4 color; uniform vec3 mre; uniform int mode; uniform bool has_tex, checker, ortho; uniform sampler2D tex; uniform float alpha;
vec3 env(vec3 d, float r){ float h=d.z*.5+.5; vec3 c=mix(vec3(.055,.055,.06),vec3(.50,.53,.58),smoothstep(0.,1.,h));
  float s=mix(60.,3.,r); vec3 l1=normalize(vec3(-.5,-.6,.75)), l2=normalize(vec3(.8,.3,.35));
  c+=vec3(1.5,1.42,1.3)*pow(max(dot(d,l1),0.),s)*mix(1.6,.5,r); c+=vec3(.45,.55,.75)*pow(max(dot(d,l2),0.),s)*mix(1.2,.4,r); return c; }
void main(){
  vec3 V = ortho ? -fwd : normalize(eye-wp); vec3 N=normalize(wn); bool back=!gl_FrontFacing; if(back) N=-N;
  vec4 base=color; if(has_tex) base*=texture(tex,vuv);
  if(base.a<.05) discard;
  if(checker){ vec2 c=floor(vuv*8.); float k=mod(c.x+c.y,2.); vec2 q=fract(vuv); base.rgb=mix(vec3(.16),vec3(.78),k)*mix(vec3(1.),vec3(q.x*.7+.3,q.y*.7+.3,.75),.45); }
  vec3 c;
  if(mode==0){
    vec3 n=vec3(dot(N,right),dot(N,up),-dot(N,fwd));
    float k=max(dot(n,normalize(vec3(-.45,.65,.62))),0.), f=max(dot(n,normalize(vec3(.75,-.15,.45))),0.), r=pow(1.-max(n.z,0.),3.);
    vec3 a=mix(vec3(.62),base.rgb,.75); if(has_tex||checker) a=base.rgb;
    c=a*(.16+.72*k+.20*f)+vec3(.10)*r+vec3(.10)*pow(max(dot(reflect(-vec3(0,0,1),n),normalize(vec3(-.45,.65,.62))),0.),24.);
  } else {
    vec3 a=pow(base.rgb,vec3(2.2)); float m=mre.x, r=clamp(mre.y,.04,1.); float nv=max(dot(N,V),1e-3);
    vec3 f0=mix(vec3(.04),a,m); vec3 F=f0+(max(vec3(1.-r),f0)-f0)*pow(1.-nv,5.);
    vec3 d=env(N,1.)*.75; vec3 s=env(reflect(-V,N),r);
    c=a*(1.-m)*(1.-F)*d*1.5+s*F*mix(1.,.55,r)+a*mre.z*2.;
    c=c/(1.+c*.25); c=pow(c,vec3(1./2.2));
  }
  c=mix(c,vec3(.10,.10,.11),vmk*.75);
  if(back) c*=.72;
  o=vec4(c, base.a*alpha); o.rgb*=o.a;
}";
const FLAT_V: &str = "layout(location=0) in vec3 p; uniform mat4 mvp; uniform float bias; void main(){ gl_Position=mvp*vec4(p,1.); gl_Position.z-=bias*gl_Position.w; }";
const FLAT_F: &str = "uniform vec4 color; out vec4 o; void main(){ o=vec4(color.rgb*color.a,color.a); }";
const COL_V: &str = "layout(location=0) in vec3 p; layout(location=1) in vec4 c; uniform mat4 vp; uniform float bias, ps; out vec4 vc; void main(){ gl_Position=vp*vec4(p,1.); gl_Position.z-=bias*gl_Position.w; gl_PointSize=ps; vc=c; }";
const COL_F: &str = "in vec4 vc; uniform bool pt; out vec4 o; void main(){ float a=vc.a; if(pt){ float d=length(gl_PointCoord-.5)*2.; a*=1.-smoothstep(.75,1.,d); if(a<.02) discard; } o=vec4(vc.rgb*a,a); }";
const GRID_V: &str = "uniform mat4 ivp; out vec3 a,b; vec3 u(vec2 q,float z){ vec4 r=ivp*vec4(q,z,1.); return r.xyz/r.w; }
void main(){ vec2 q=vec2(gl_VertexID==1?3.:-1., gl_VertexID==2?3.:-1.); a=u(q,-1.); b=u(q,1.); gl_Position=vec4(q,0.,1.); }";
const GRID_F: &str = "in vec3 a,b; uniform mat4 vp; uniform float cell; uniform vec3 tgt; uniform float dist; out vec4 o;
float ln(vec2 p,float s,float w){ vec2 q=p/s; vec2 d=fwidth(q); vec2 g=abs(fract(q-.5)-.5)/d; vec2 k=1.-min(g/w,1.); k*=1.-smoothstep(.25,.7,d); return max(k.x,k.y); }
void main(){ float t=-a.z/(b.z-a.z); if(t<0.||t>1.) discard; vec3 p=a+t*(b-a); vec4 c=vp*vec4(p,1.); gl_FragDepth=clamp(c.z/c.w*.5+.5+1e-6,0.,1.);
  float f=1.-smoothstep(dist*2.,dist*9.,length(p.xy-tgt.xy)); float v=max(ln(p.xy,cell,1.1)*.13, ln(p.xy,cell*10.,1.3)*.30);
  vec3 col=vec3(.75); vec2 d=fwidth(p.xy); float ax=1.-min(abs(p.y)/d.y/1.4,1.), ay=1.-min(abs(p.x)/d.x/1.4,1.);
  if(ax>0.){ col=mix(col,vec3(.93,.27,.32),ax); v=max(v,ax*.8); } if(ay>0.){ col=mix(col,vec3(.46,.78,.25),ay); v=max(v,ay*.8); }
  v*=f; if(v<.004) discard; o=vec4(col*v,v); }";
const FX_V: &str = "layout(location=0) in vec3 p; layout(location=1) in vec2 q; layout(location=2) in vec4 c; layout(location=3) in vec3 k; uniform mat4 vp; out vec2 uv; out vec4 vc; flat out vec3 vk; void main(){ gl_Position=vp*vec4(p,1.); uv=q; vc=c; vk=k; }";
/// Every particle look is drawn from maths, so there are no pictures to load.
const FX_F: &str = "in vec2 uv; in vec4 vc; flat in vec3 vk; out vec4 o;
float h(vec2 p){ p=fract(p*vec2(.1031,.1030)); p+=dot(p,p.yx+33.33); return fract((p.x+p.y)*p.x); }
float n2(vec2 p){ vec2 i=floor(p), f=fract(p); f=f*f*(3.-2.*f); return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y); }
float fbm(vec2 p){ return n2(p)*.55+n2(p*2.1+7.)*.3+n2(p*4.3+19.)*.15; }
void main(){
  float r=length(uv), a=0., core=0.; int k=int(vk.x+.5); vec2 s=vec2(vk.z*83.,vk.z*47.);
  if(k==0){ a=pow(max(1.-r,0.),1.6); core=smoothstep(.45,0.,r); }
  else if(k==1){ a=pow(max(1.-r,0.),1.1); a=min(a*1.8,1.); core=smoothstep(.7,.1,r); }
  else if(k==2){ float f=fbm(uv*1.9+s); a=smoothstep(1.,.15,r+(f-.5)*.95)*(.55+.6*f); a*=smoothstep(1.,.8,r); }
  else if(k==3){ vec2 q=uv; q.x+=(fbm(vec2(uv.y*1.6,s.x))-.5)*.5; float w=mix(.72,.1,smoothstep(-.7,.95,q.y)); float d=length(vec2(q.x/w,min(q.y+.25,0.)*1.5)); a=smoothstep(1.,.1,d)*smoothstep(1.,.35,uv.y)*smoothstep(1.,.75,r); a*=.6+.6*fbm(uv*2.2+s); core=smoothstep(.6,0.,d)*smoothstep(.3,-.6,uv.y); }
  else if(k==4){ vec2 q=abs(uv); float g=max(1.-q.x*9.*(q.y+.12)-q.y,0.)+max(1.-q.y*9.*(q.x+.12)-q.x,0.); a=clamp(g*.8,0.,1.)*smoothstep(1.,.6,r); core=smoothstep(.25,0.,r); }
  else if(k==5){ a=smoothstep(.16,0.,abs(r-.8)); }
  else { vec2 q=abs(uv); a=1.-smoothstep(.92,1.,max(q.x,q.y)); }
  a=clamp(a,0.,1.)*vc.a; if(a<.003) discard;
  vec3 c=mix(vc.rgb,vec3(1.),core*.55*vk.y);
  o=vec4(c*a,a*(1.-vk.y));
}";
const EDGE_V: &str = "out vec2 uv; void main(){ vec2 q=vec2(gl_VertexID==1?3.:-1., gl_VertexID==2?3.:-1.); uv=q*.5+.5; gl_Position=vec4(q,0.,1.); }";
const EDGE_F: &str = "in vec2 uv; uniform sampler2D tex; uniform vec2 px; out vec4 o;
void main(){ vec2 c=texture(tex,uv).rg; if(c.r>.5) discard; vec2 m=vec2(0.); for(int i=0;i<16;i++){ float t=float(i)*.3927; for(int k=1;k<=2;k++) m=max(m,texture(tex,uv+vec2(cos(t),sin(t))*px*float(k)).rg/(k==1?1.:1.35)); }
  if(m.r<.05) discard; vec3 col=m.g>.4?vec3(1.,.62,.26):vec3(.93,.40,.12); o=vec4(col*m.r,m.r); }";

unsafe fn prog(gl: &glow::Context, v: &str, f: &str) -> Result<glow::Program, String> {
    let head = if gl.version().is_embedded { "#version 300 es\nprecision highp float;precision highp int;\n" } else { "#version 330 core\n" };
    let p = gl.create_program()?;
    for (k, s) in [(glow::VERTEX_SHADER, v), (glow::FRAGMENT_SHADER, f)] {
        let sh = gl.create_shader(k)?;
        gl.shader_source(sh, &format!("{head}{s}"));
        gl.compile_shader(sh);
        if !gl.get_shader_compile_status(sh) {
            return Err(gl.get_shader_info_log(sh));
        }
        gl.attach_shader(p, sh);
    }
    gl.link_program(p);
    if gl.get_program_link_status(p) { Ok(p) } else { Err(gl.get_program_info_log(p)) }
}
fn bytes(v: &[f32]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, v.len() * 4) }
}

impl Renderer {
    pub fn new(gl: &glow::Context) -> Result<Self, String> {
        unsafe {
            let (dyn_vao, dyn_vbo) = (gl.create_vertex_array()?, gl.create_buffer()?);
            gl.bind_vertex_array(Some(dyn_vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(dyn_vbo));
            attr(gl, &[3, 4]);
            let (fx_vao, fx_vbo) = (gl.create_vertex_array()?, gl.create_buffer()?);
            gl.bind_vertex_array(Some(fx_vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(fx_vbo));
            attr(gl, &[3, 2, 4, 3]);
            gl.bind_vertex_array(None);
            Ok(Renderer {
                lit: prog(gl, LIT_V, LIT_F)?, flat: prog(gl, FLAT_V, FLAT_F)?, col: prog(gl, COL_V, COL_F)?, grid: prog(gl, GRID_V, GRID_F)?, edge: prog(gl, EDGE_V, EDGE_F)?,
                objs: HashMap::new(), tex: HashMap::new(), dyn_vao, dyn_vbo, fx: prog(gl, FX_V, FX_F)?, fx_vao, fx_vbo, empty: gl.create_vertex_array()?, mask: None, ms: None, blit: prog(gl, EDGE_V, "in vec2 uv; uniform sampler2D tex; out vec4 o; void main(){ o=texture(tex,uv); }")?,
            })
        }
    }

    fn upload(&mut self, gl: &glow::Context, f: &Frame) {
        unsafe {
            for o in &f.objs {
                for t in o.mats.iter().filter_map(|m| m.tex.as_ref()) {
                    self.tex.entry(t.id).or_insert_with(|| {
                        let im = image::load_from_memory(&t.bytes).ok()?;
                        let im = if im.width().max(im.height()) > 2048 { im.thumbnail(2048, 2048) } else { im }.to_rgba8();
                        let id = gl.create_texture().ok()?;
                        gl.bind_texture(glow::TEXTURE_2D, Some(id));
                        // Row 0 is V=0 at the bottom.
                        let im = image::imageops::flip_vertical(&im);
                        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, im.width() as i32, im.height() as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&im)));
                        gl.generate_mipmap(glow::TEXTURE_2D);
                        for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::REPEAT), (glow::TEXTURE_WRAP_T, glow::REPEAT)] { gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32); }
                        Some(id)
                    });
                }
                let Some(g) = &o.geo else { continue };
                if self.objs.get(&o.id).is_some_and(|x| x.ver == o.ver) { continue; }
                if !self.objs.contains_key(&o.id) {
                    let mk = |a: &[i32]| -> Option<(glow::VertexArray, glow::Buffer)> { let (v, b) = (gl.create_vertex_array().ok()?, gl.create_buffer().ok()?); gl.bind_vertex_array(Some(v)); gl.bind_buffer(glow::ARRAY_BUFFER, Some(b)); attr(gl, a); Some((v, b)) };
                    let (Some((vao, vbo)), Some((lvao, lvbo))) = (mk(&[3, 3, 2, 1]), mk(&[3])) else { continue };
                    self.objs.insert(o.id, Gpu { ver: 0, vao, vbo, lvao, lvbo, batches: vec![], lines: 0 });
                }
                let x = self.objs.get_mut(&o.id).unwrap();
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(x.vbo));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&g.tri), glow::DYNAMIC_DRAW);
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(x.lvbo));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&g.lines), glow::DYNAMIC_DRAW);
                x.batches = g.batches.clone();
                x.lines = g.lines.len() as i32 / 3;
                x.ver = o.ver;
            }
            let live: std::collections::HashSet<u64> = f.objs.iter().map(|o| o.id).collect();
            self.objs.retain(|k, x| {
                let keep = live.contains(k);
                if !keep { gl.delete_vertex_array(x.vao); gl.delete_vertex_array(x.lvao); gl.delete_buffer(x.vbo); gl.delete_buffer(x.lvbo); }
                keep
            });
        }
    }

    unsafe fn target(&mut self, gl: &glow::Context, w: i32, h: i32) {
        if self.ms.as_ref().is_some_and(|m| (m.w, m.h) == (w, h)) { return; }
        if let Some(m) = self.ms.take() { gl.delete_framebuffer(m.fb); gl.delete_framebuffer(m.rfb); gl.delete_renderbuffer(m.col); gl.delete_renderbuffer(m.dep); gl.delete_texture(m.tex); }
        let n = gl.get_parameter_i32(glow::MAX_SAMPLES).min(4);
        self.ms = (|| -> Result<Ms, String> {
            let m = Ms { fb: gl.create_framebuffer()?, col: gl.create_renderbuffer()?, dep: gl.create_renderbuffer()?, rfb: gl.create_framebuffer()?, tex: gl.create_texture()?, w, h };
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(m.fb));
            for (r, f, a) in [(m.col, glow::RGBA8, glow::COLOR_ATTACHMENT0), (m.dep, glow::DEPTH_COMPONENT24, glow::DEPTH_ATTACHMENT)] {
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(r));
                gl.renderbuffer_storage_multisample(glow::RENDERBUFFER, n, f, w, h);
                gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, a, glow::RENDERBUFFER, Some(r));
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(m.rfb));
            gl.bind_texture(glow::TEXTURE_2D, Some(m.tex));
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
            for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::NEAREST), (glow::TEXTURE_MAG_FILTER, glow::NEAREST)] { gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32); }
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(m.tex), 0);
            Ok(m)
        })().ok();
    }

    /// `vp`: viewport in pixels from the bottom-left. `target`: framebuffer to return to.
    pub fn paint(&mut self, gl: &glow::Context, f: &Frame, vp: [i32; 4], target: Option<glow::Framebuffer>) {
        let [x, y, w, h] = vp;
        if w < 2 || h < 2 { return; }
        self.upload(gl, f);
        let m = f.cam.view_proj(w as f32 / h as f32);
        let mf = m.to_cols_array();
        unsafe {
            let u = |p, n: &str| gl.get_uniform_location(p, n);
            // Selection mask
            let sel = f.outline && f.objs.iter().any(|o| o.selected);
            if sel {
                if self.mask.map_or(true, |k| (k.2, k.3) != (w, h)) {
                    if let Some(k) = self.mask.take() { gl.delete_framebuffer(k.0); gl.delete_texture(k.1); }
                    if let (Ok(fb), Ok(t)) = (gl.create_framebuffer(), gl.create_texture()) {
                        gl.bind_texture(glow::TEXTURE_2D, Some(t));
                        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
                        for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] { gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32); }
                        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
                        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(t), 0);
                        self.mask = Some((fb, t, w, h));
                    }
                }
                if let Some(k) = self.mask {
                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(k.0));
                    gl.disable(glow::SCISSOR_TEST);
                    gl.disable(glow::BLEND);
                    gl.disable(glow::DEPTH_TEST);
                    gl.disable(glow::CULL_FACE);
                    gl.viewport(0, 0, w, h);
                    gl.clear_color(0., 0., 0., 0.);
                    gl.clear(glow::COLOR_BUFFER_BIT);
                    gl.use_program(Some(self.flat));
                    gl.uniform_1_f32(u(self.flat, "bias").as_ref(), 0.0);
                    for pass in [false, true] {
                        for o in f.objs.iter().filter(|o| o.selected && o.active == pass) {
                            let Some(g) = self.objs.get(&o.id) else { continue };
                            gl.uniform_matrix_4_f32_slice(u(self.flat, "mvp").as_ref(), false, &(m * o.model).to_cols_array());
                            gl.uniform_4_f32(u(self.flat, "color").as_ref(), 1.0, if pass { 1.0 } else { 0.0 }, 0.0, 1.0);
                            gl.bind_vertex_array(Some(g.vao));
                            gl.draw_arrays(glow::TRIANGLES, 0, g.batches.iter().map(|b| b.2).sum());
                            gl.bind_vertex_array(Some(g.lvao));
                            gl.draw_arrays(glow::LINES, 0, g.lines);
                        }
                    }
                }
            }
            self.target(gl, w, h);
            gl.bind_framebuffer(glow::FRAMEBUFFER, self.ms.as_ref().map(|m| m.fb));
            gl.disable(glow::SCISSOR_TEST);
            gl.viewport(0, 0, w, h);
            gl.clear_color(0., 0., 0., 0.);
            gl.clear(glow::COLOR_BUFFER_BIT);
            gl.depth_mask(true);
            gl.clear_depth_f32(1.0);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            if !gl.version().is_embedded { gl.enable(glow::PROGRAM_POINT_SIZE); }
            if f.shading != Shading::Wire {
                let p = self.lit;
                gl.use_program(Some(p));
                gl.uniform_matrix_4_f32_slice(u(p, "vp").as_ref(), false, &mf);
                let (e, r, up, fw) = (f.cam.eye(), f.cam.right(), f.cam.up(), f.cam.forward());
                for (n, v) in [("eye", e), ("right", r), ("up", up), ("fwd", fw)] { gl.uniform_3_f32(u(p, n).as_ref(), v.x, v.y, v.z); }
                gl.uniform_1_i32(u(p, "mode").as_ref(), (f.shading == Shading::Material) as i32);
                gl.uniform_1_i32(u(p, "checker").as_ref(), f.checker as i32);
                gl.uniform_1_i32(u(p, "ortho").as_ref(), f.cam.ortho as i32);
                gl.uniform_1_i32(u(p, "tex").as_ref(), 0);
                gl.uniform_1_f32(u(p, "alpha").as_ref(), if f.xray { 0.45 } else { 1.0 });
                let (ul, un, uc, um, ut) = (u(p, "model"), u(p, "nm"), u(p, "color"), u(p, "mre"), u(p, "has_tex"));
                gl.active_texture(glow::TEXTURE0);
                // Solid things first, then see-through ones.
                let def = Material::default();
                for pass in [false, true] {
                    gl.depth_mask(!pass && !f.xray);
                    for o in &f.objs {
                        let Some(g) = self.objs.get(&o.id) else { continue };
                        let mut bound = false;
                        for b in &g.batches {
                            let mt = o.mats.get(b.0 as usize).or(o.mats.last()).unwrap_or(&def);
                            if (mt.color[3] < 0.999) != pass { continue; }
                            if !bound {
                                gl.uniform_matrix_4_f32_slice(ul.as_ref(), false, &o.model.to_cols_array());
                                let nm = glam::Mat3::from_mat4(o.model).inverse().transpose();
                                gl.uniform_matrix_3_f32_slice(un.as_ref(), false, &nm.to_cols_array());
                                gl.bind_vertex_array(Some(g.vao));
                                gl.front_face(if o.model.determinant() < 0.0 { glow::CW } else { glow::CCW });
                                bound = true;
                            }
                            let t = mt.tex.as_ref().and_then(|t| self.tex.get(&t.id).copied().flatten());
                            gl.bind_texture(glow::TEXTURE_2D, t);
                            gl.uniform_1_i32(ut.as_ref(), t.is_some() as i32);
                            gl.uniform_4_f32(uc.as_ref(), mt.color[0], mt.color[1], mt.color[2], mt.color[3]);
                            gl.uniform_3_f32(um.as_ref(), mt.metallic, mt.roughness, mt.emission);
                            gl.draw_arrays(glow::TRIANGLES, b.1, b.2);
                        }
                    }
                }
                gl.front_face(glow::CCW);
                gl.depth_mask(true);
            }
            if f.grid {
                gl.use_program(Some(self.grid));
                gl.uniform_matrix_4_f32_slice(u(self.grid, "vp").as_ref(), false, &mf);
                gl.uniform_matrix_4_f32_slice(u(self.grid, "ivp").as_ref(), false, &m.inverse().to_cols_array());
                let cell = 10f32.powf((f.cam.dist * 0.12).log10().floor());
                gl.uniform_1_f32(u(self.grid, "cell").as_ref(), cell);
                gl.uniform_1_f32(u(self.grid, "dist").as_ref(), f.cam.dist.max(1.0) * 1.5);
                let t = f.cam.target;
                gl.uniform_3_f32(u(self.grid, "tgt").as_ref(), t.x, t.y, t.z);
                gl.depth_mask(false);
                gl.bind_vertex_array(Some(self.empty));
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
                gl.depth_mask(true);
            }
            gl.use_program(Some(self.flat));
            for o in &f.objs {
                let Some(g) = self.objs.get(&o.id) else { continue };
                let loose = g.batches.is_empty();
                if !(o.wire || loose || f.shading == Shading::Wire) { continue; }
                gl.uniform_matrix_4_f32_slice(u(self.flat, "mvp").as_ref(), false, &(m * o.model).to_cols_array());
                gl.uniform_1_f32(u(self.flat, "bias").as_ref(), 1.5e-5);
                let c = if o.selected && f.outline { [1.0, 0.55, 0.2, 0.9] } else if f.shading == Shading::Wire || loose { [0.75, 0.75, 0.78, 0.55] } else { [0.0, 0.0, 0.0, 0.45] };
                gl.uniform_4_f32(u(self.flat, "color").as_ref(), c[0], c[1], c[2], c[3]);
                gl.bind_vertex_array(Some(g.lvao));
                gl.draw_arrays(glow::LINES, 0, g.lines);
            }
            if !f.fx.is_empty() {
                gl.use_program(Some(self.fx));
                gl.uniform_matrix_4_f32_slice(u(self.fx, "vp").as_ref(), false, &mf);
                gl.depth_mask(false);
                gl.bind_vertex_array(Some(self.fx_vao));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.fx_vbo));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&f.fx), glow::STREAM_DRAW);
                gl.draw_arrays(glow::TRIANGLES, 0, (f.fx.len() / crate::vfx::STRIDE) as i32);
                gl.depth_mask(true);
            }
            // Edit overlay
            if f.xray || f.shading == Shading::Wire { gl.disable(glow::DEPTH_TEST); }
            gl.depth_mask(false);
            gl.use_program(Some(self.col));
            gl.uniform_matrix_4_f32_slice(u(self.col, "vp").as_ref(), false, &mf);
            gl.uniform_1_f32(u(self.col, "ps").as_ref(), f.point_size);
            gl.bind_vertex_array(Some(self.dyn_vao));
            for (b, k, bias) in [(&f.overlay.tris, glow::TRIANGLES, 1e-5), (&f.overlay.lines, glow::LINES, 4e-5), (&f.overlay.points, glow::POINTS, 8e-5)] {
                if b.is_empty() { continue; }
                gl.uniform_1_f32(u(self.col, "bias").as_ref(), bias);
                gl.uniform_1_i32(u(self.col, "pt").as_ref(), (k == glow::POINTS) as i32);
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.dyn_vbo));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(b), glow::STREAM_DRAW);
                gl.draw_arrays(k, 0, b.len() as i32 / 7);
            }
            gl.disable(glow::DEPTH_TEST);
            if let (true, Some(k)) = (sel, self.mask) {
                gl.use_program(Some(self.edge));
                gl.bind_texture(glow::TEXTURE_2D, Some(k.1));
                gl.uniform_1_i32(u(self.edge, "tex").as_ref(), 0);
                gl.uniform_2_f32(u(self.edge, "px").as_ref(), 1.0 / w as f32, 1.0 / h as f32);
                gl.bind_vertex_array(Some(self.empty));
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
            }
            gl.depth_mask(true);
            if let Some(ms) = &self.ms {
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(ms.fb));
                gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(ms.rfb));
                gl.blit_framebuffer(0, 0, w, h, 0, 0, w, h, glow::COLOR_BUFFER_BIT, glow::NEAREST);
                gl.bind_framebuffer(glow::FRAMEBUFFER, target);
                gl.viewport(x, y, w, h);
                gl.enable(glow::SCISSOR_TEST);
                gl.scissor(x, y, w, h);
                gl.use_program(Some(self.blit));
                gl.bind_texture(glow::TEXTURE_2D, Some(ms.tex));
                gl.uniform_1_i32(u(self.blit, "tex").as_ref(), 0);
                gl.bind_vertex_array(Some(self.empty));
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
            }
            gl.bind_vertex_array(None);
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
    }
}

unsafe fn attr(gl: &glow::Context, sizes: &[i32]) {
    let st = sizes.iter().sum::<i32>() * 4;
    let mut o = 0;
    for (i, s) in sizes.iter().enumerate() {
        gl.enable_vertex_attrib_array(i as u32);
        gl.vertex_attrib_pointer_f32(i as u32, *s, glow::FLOAT, false, st, o);
        o += s * 4;
    }
}
