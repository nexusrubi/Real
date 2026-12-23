//! Boolean operations with BSP trees over convex polygons, in double precision.
use crate::{mesh::*, modifiers::BoolOp};
use glam::{DVec3, Vec2};

const EPS: f64 = 1e-6;
#[derive(Clone)]
struct Poly { v: Vec<(DVec3, Vec2)>, n: DVec3, w: f64, mat: u16, smooth: bool }
impl Poly {
    fn flip(&mut self) { self.v.reverse(); self.n = -self.n; self.w = -self.w; }
}
struct Node { n: DVec3, w: f64, front: Option<usize>, back: Option<usize>, polys: Vec<Poly> }
/// Nodes live in a flat list and traversal uses explicit stacks, so deep trees cannot overflow.
struct Bsp { nodes: Vec<Node> }

fn split(n: DVec3, w: f64, p: Poly, cf: &mut Vec<Poly>, cb: &mut Vec<Poly>, f: &mut Vec<Poly>, b: &mut Vec<Poly>) {
    let side: Vec<i8> = p.v.iter().map(|v| { let t = n.dot(v.0) - w; if t < -EPS { 2 } else if t > EPS { 1 } else { 0 } }).collect();
    match side.iter().fold(0, |a, s| a | s) {
        0 => if n.dot(p.n) > 0.0 { cf.push(p) } else { cb.push(p) },
        1 => f.push(p),
        2 => b.push(p),
        _ => {
            let (mut fv, mut bv) = (vec![], vec![]);
            for i in 0..p.v.len() {
                let j = (i + 1) % p.v.len();
                if side[i] != 2 { fv.push(p.v[i]); }
                if side[i] != 1 { bv.push(p.v[i]); }
                if side[i] | side[j] == 3 {
                    let (a, c) = (p.v[i], p.v[j]);
                    let t = (w - n.dot(a.0)) / n.dot(c.0 - a.0);
                    let x = (a.0.lerp(c.0, t), a.1.lerp(c.1, t as f32));
                    fv.push(x);
                    bv.push(x);
                }
            }
            if fv.len() > 2 { f.push(Poly { v: fv, ..p.clone() }); }
            if bv.len() > 2 { b.push(Poly { v: bv, ..p }); }
        }
    }
}

impl Bsp {
    fn new(polys: Vec<Poly>) -> Bsp { let mut b = Bsp { nodes: vec![] }; b.insert(polys); b }
    fn insert(&mut self, polys: Vec<Poly>) {
        if polys.is_empty() { return; }
        let mut stack = vec![(0usize, polys)];
        while let Some((i, polys)) = stack.pop() {
            if i == self.nodes.len() {
                // A middle polygon tends to divide better than the first.
                let p = &polys[polys.len() / 2];
                self.nodes.push(Node { n: p.n, w: p.w, front: None, back: None, polys: vec![] });
            }
            let (n, w) = (self.nodes[i].n, self.nodes[i].w);
            let (mut c, mut f, mut b) = (vec![], vec![], vec![]);
            for p in polys { let mut c2 = vec![]; split(n, w, p, &mut c, &mut c2, &mut f, &mut b); c.append(&mut c2); }
            self.nodes[i].polys.append(&mut c);
            for (l, front) in [(f, true), (b, false)] {
                if l.is_empty() { continue; }
                let k = if front { self.nodes[i].front } else { self.nodes[i].back };
                let k = k.unwrap_or_else(|| {
                    let p = &l[l.len() / 2];
                    self.nodes.push(Node { n: p.n, w: p.w, front: None, back: None, polys: vec![] });
                    let k = self.nodes.len() - 1;
                    if front { self.nodes[i].front = Some(k) } else { self.nodes[i].back = Some(k) }
                    k
                });
                stack.push((k, l));
            }
        }
    }
    fn invert(&mut self) {
        for n in &mut self.nodes { n.n = -n.n; n.w = -n.w; std::mem::swap(&mut n.front, &mut n.back); n.polys.iter_mut().for_each(|p| p.flip()); }
    }
    fn clip(&self, polys: Vec<Poly>) -> Vec<Poly> {
        if self.nodes.is_empty() { return polys; }
        let mut out = vec![];
        let mut stack = vec![(0usize, polys)];
        while let Some((i, polys)) = stack.pop() {
            let nd = &self.nodes[i];
            let (mut f, mut b) = (vec![], vec![]);
            for p in polys { let (mut cf, mut cb) = (vec![], vec![]); split(nd.n, nd.w, p, &mut cf, &mut cb, &mut f, &mut b); f.append(&mut cf); b.append(&mut cb); }
            if !f.is_empty() { match nd.front { Some(k) => stack.push((k, f)), None => out.append(&mut f) } }
            if let (Some(k), false) = (nd.back, b.is_empty()) { stack.push((k, b)); }
        }
        out
    }
    fn clip_to(&mut self, o: &Bsp) { for n in &mut self.nodes { n.polys = o.clip(std::mem::take(&mut n.polys)); } }
    fn all(self) -> Vec<Poly> { self.nodes.into_iter().flat_map(|n| n.polys).collect() }
}

fn polys(m: &Mesh) -> Vec<Poly> {
    let mut out = vec![];
    for f in &m.faces {
        let mut add = |c: &[usize]| {
            let v: Vec<(DVec3, Vec2)> = c.iter().map(|i| (m.pos[f.v[*i] as usize].as_dvec3(), f.uv[*i])).collect();
            let n = (v[1].0 - v[0].0).cross(v[2].0 - v[0].0);
            if n.length_squared() < 1e-24 { return; }
            let n = n.normalize();
            out.push(Poly { n, w: n.dot(v[0].0), v, mat: f.mat, smooth: f.smooth });
        };
        let n = m.face_normal(f);
        let k = f.v.len();
        let p = |i: usize| m.pos[f.v[i % k] as usize];
        // Keep flat convex faces whole; split everything else.
        let whole = (0..k).all(|i| (p(i + 1) - p(i)).cross(p(i + 2) - p(i + 1)).dot(n) > 1e-9 && (p(i) - p(0)).dot(n).abs() < 1e-6);
        if whole { add(&(0..k).collect::<Vec<_>>()) } else { m.triangulate_face(f).iter().for_each(|t| add(t)) }
    }
    out
}

pub fn boolean(a: &Mesh, b: &Mesh, op: BoolOp) -> Mesh {
    let (mut x, mut y) = (Bsp::new(polys(a)), Bsp::new(polys(b)));
    match op {
        BoolOp::Union => { x.clip_to(&y); y.clip_to(&x); y.invert(); y.clip_to(&x); y.invert(); x.insert(y.all()); }
        BoolOp::Difference => { x.invert(); x.clip_to(&y); y.clip_to(&x); y.invert(); y.clip_to(&x); y.invert(); x.insert(y.all()); x.invert(); }
        BoolOp::Intersect => { x.invert(); y.clip_to(&x); y.invert(); x.clip_to(&y); y.clip_to(&x); x.insert(y.all()); x.invert(); }
    }
    let mut m = Mesh::default();
    for p in x.all() {
        let ids: Vec<u32> = p.v.iter().map(|v| m.add(v.0.as_vec3())).collect();
        let mut f = Face::new(&ids);
        f.uv = p.v.iter().map(|v| v.1).collect();
        f.mat = p.mat;
        f.smooth = p.smooth;
        m.faces.push(f);
    }
    m.weld(2e-5, None);
    heal(&mut m);
    m.compact(&|_| false);
    m
}

/// Insert vertices that sit in the middle of a neighbour's open edge, so the result is watertight.
fn heal(m: &mut Mesh) {
    for _ in 0..4 {
        let ef = m.edge_faces();
        let open: Vec<Edge> = ef.iter().filter(|(_, l)| l.len() == 1).map(|e| *e.0).collect();
        if open.is_empty() { return; }
        let mut vs: Vec<u32> = open.iter().flatten().copied().collect();
        vs.sort_unstable();
        vs.dedup();
        vs.sort_by(|a, b| m.pos[*a as usize].x.total_cmp(&m.pos[*b as usize].x));
        let mut ins: std::collections::HashMap<Edge, Vec<(f32, u32)>> = Default::default();
        for e in open {
            let (a, b) = (m.pos[e[0] as usize], m.pos[e[1] as usize]);
            let d = b - a;
            let l2 = d.length_squared().max(1e-20);
            let (lo, hi) = (a.x.min(b.x) - 1e-4, a.x.max(b.x) + 1e-4);
            let st = vs.partition_point(|v| m.pos[*v as usize].x < lo);
            for &v in &vs[st..] {
                let p = m.pos[v as usize];
                if p.x > hi { break; }
                let t = (p - a).dot(d) / l2;
                if v != e[0] && v != e[1] && t > 1e-6 && t < 1.0 - 1e-6 && p.distance_squared(a + d * t) < 1e-9 { ins.entry(e).or_default().push((t, v)); }
            }
        }
        if ins.is_empty() { return; }
        ins.values_mut().for_each(|l| l.sort_by(|a, b| a.0.total_cmp(&b.0)));
        for f in &mut m.faces {
            if !f.edges().any(|(a, b)| ins.contains_key(&ek(a, b))) { continue; }
            let mut nf = Face::like(&[], f);
            let n = f.v.len();
            for i in 0..n {
                let (a, b) = (f.v[i], f.v[(i + 1) % n]);
                nf.v.push(a);
                nf.uv.push(f.uv[i]);
                if let Some(l) = ins.get(&ek(a, b)) {
                    let mut l: Vec<(f32, u32)> = l.iter().map(|(t, v)| if a < b { (*t, *v) } else { (1.0 - t, *v) }).collect();
                    l.sort_by(|a, b| a.0.total_cmp(&b.0));
                    for (t, v) in l { if !f.v.contains(&v) { nf.v.push(v); nf.uv.push(f.uv[i].lerp(f.uv[(i + 1) % n], t)); } }
                }
            }
            *f = nf;
        }
    }
}

#[cfg(test)]
mod t {
    use super::*;
    use crate::prims::*;
    use glam::Vec3;
    #[test]
    fn boolean_volumes() {
        let a = build(Prim::Cube, &Prim::Cube.defaults());
        let mut b = a.clone();
        b.pos.iter_mut().for_each(|p| *p += Vec3::splat(1.0));
        for (op, v) in [(BoolOp::Union, 15.0), (BoolOp::Difference, 7.0), (BoolOp::Intersect, 1.0)] {
            let m = boolean(&a, &b, op);
            m.check();
            assert!((m.volume() - v).abs() < 1e-3, "{op:?} {}", m.volume());
            assert!(m.is_closed(), "{op:?} open");
        }
        // Drill a hole with a cylinder
        let mut c = build(Prim::Cylinder, &PrimOpts { size: Vec3::new(1., 1., 4.), ..Prim::Cylinder.defaults() });
        c.transform(glam::Mat4::from_rotation_z(0.1));
        let m = boolean(&a, &c, BoolOp::Difference);
        m.check();
        let want = 8.0 - c.volume() / 2.0;
        assert!((m.volume() - want).abs() < 0.01, "{} {want}", m.volume());
        assert!(m.is_closed());
        let s = build(Prim::UvSphere, &PrimOpts { size: Vec3::splat(2.6), ..Prim::UvSphere.defaults() });
        let m = boolean(&a, &s, BoolOp::Difference);
        m.check();
        assert!(m.volume() > 0.1 && m.volume() < 3.0);
    }
}
