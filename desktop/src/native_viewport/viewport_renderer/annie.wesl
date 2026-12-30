// Camera-relative studio for the mentor only. CAD lights, exposure and the
// inspection materials on the student's part remain untouched.
import bevy_pbr::render::{forward_io::{VertexOutput, FragmentOutput}, mesh_view_bindings::view};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> studio: vec4<f32>;

fn hash(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn grain(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let d = fract(p);
    let f = d * d * (3.0 - 2.0 * d);
    return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), f.x),
               mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0)), f.x), f.y) - 0.5;
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let n = normalize((view.view_from_world * vec4<f32>(in.world_normal, 0.0)).xyz);
    let base = in.color.rgb;
    let polish = in.color.a;
    // Both frequencies follow the casting through a step. Fade the fine
    // milling marks first when a small dock cannot resolve them.
    let p = in.uv;
    let footprint = length(fwidth(p));
    let tooth = grain(p * 1.15) * (1.0 - smoothstep(0.5, 2.1, footprint));
    let mill = grain(p * vec2<f32>(0.09, 2.4)) * (1.0 - smoothstep(0.2, 1.5, footprint));
    let variation = grain(p * 0.26) * 0.15 + tooth * 0.33 + mill * 0.15;
    let key = normalize(vec3<f32>(-0.46, 0.74, 0.52));
    let bounce = max(0.0, -n.y);
    let rim = pow(max(0.0, 1.0 - abs(n.z)), 2.4);
    let soft = max(0.0, dot(n, key));
    let bronze = vec3<f32>(1.0, 0.63, 0.37);
    let sky = vec3<f32>(0.66, 0.8, 1.0);
    let light = studio.x * sky + studio.y * vec3<f32>(1.0, 0.90, 0.79) * soft
                + 0.29 * bronze * bounce;
    // A broad overhead reflector and two long strip lights pick out bevels.
    let r = reflect(vec3<f32>(0.0, 0.0, -1.0), n);
    let band = exp(-pow(abs(r.y - 0.72) * 6.3, 2.0)) * smoothstep(-0.4, 0.4, r.z);
    let edge = pow(max(0.0, dot(r, normalize(vec3<f32>(0.97, 0.18, -0.26)))), 14.0);
    let left = pow(max(0.0, dot(r, normalize(vec3<f32>(-0.94, 0.08, 0.3)))), 11.0);
    let sheen = sky * (left * 0.50 + rim * 0.32 + max(0.0, n.y) * 0.21)
                + bronze * (band * 0.45 + edge * 0.97 + rim * 0.22);
    let metal = (base * light + studio.z * sheen * polish) * (1.0 + variation);
    // An enamel eye and its painted glint need contrast even at dock size.
    let enamel = base * (0.89 + 0.25 * soft - 0.13 * bounce);
    var out: FragmentOutput;
    out.color = vec4<f32>(select(metal, enamel, polish < 0.001), 1.0);
    return out;
}
