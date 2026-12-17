// What changes from moment to moment and from zone to zone: the wind, whoever walks through the grass, the marks
// that spells leave on the land, and each zone's greens. (Binding 0 of every painted world material.)
//
// After Small Magic by Patch (src/air.js, src/grass.js, MIT licence, version 2.2.1).

import super::air::{a_noise, a_hash};

struct PaintDyn {
    // xy: which way the wind blows, z: how hard, w: unused
    wind: vec4<f32>,
    // x: 1 if grass blades are drawn near the eye, y: how far until the ground is the grass's own colour, z: detail (0 low .. 2 high)
    params: vec4<f32>,
    // a blast going out over the land as a ring: x, z, radius now, strength
    shock: vec4<f32>,
    // up to four who bend the grass away from them: x, z, radius, strength
    push: array<vec4<f32>, 4>,
    // what spells have done to the land: x, z, radius, w = kind * 4 + strength (kind 0 fire, 1 frost, 2 overgrown)
    marks: array<vec4<f32>, 12>,
    // each zone's four greens (meadow, forest, ashen, frost): fresh, yellow, straw, lush
    greens: array<vec4<f32>, 16>,
    earth: vec4<f32>,
    sand: vec4<f32>,
    ash: vec4<f32>,
    frost: vec4<f32>,
}

// (held as a strip of texels, in the order of the struct above: wind 0, params 1, shock 2, push 3.., marks 7..,
// greens 19.., earth 35, sand 36, ash 37, frost 38, the hero 39)
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var t_dyn: texture_2d<f32>;

fn pd_at(i: i32) -> vec4<f32> {
    return textureLoad(t_dyn, vec2<i32>(i, 0), 0);
}

// What has been done to the ground at a place: r burnt, g frozen, b burning now, a overgrown. The Ashen wastes are
// burnt land with embers still alight in drifts; the Frost reach is rimed. (Its edges are ragged: it is read a little
// to one side, differently everywhere.)
fn state_at(xz: vec2<f32>, zw: vec4<f32>) -> vec4<f32> {
    let j = xz + vec2(sin(xz.y * 1.31 + sin(xz.x * 0.53) * 2.0), sin(xz.x * 1.17 + sin(xz.y * 0.61) * 2.0)) * 0.55
        + vec2(sin(xz.y * 4.3), sin(xz.x * 3.9)) * 0.16;
    var st = vec4(0.0);
    st.r = smoothstep(0.3, 0.7, zw.z);
    st.b = smoothstep(0.55, 0.9, zw.z) * smoothstep(0.72, 0.84, a_noise(j * 0.045 + 13.0) * 0.7 + a_noise(j * 0.21) * 0.3);
    st.g = smoothstep(0.3, 0.7, zw.w);
    for (var i = 0; i < 12; i++) {
        let m = pd_at(7 + i32(i));
        if m.z <= 0.0 {
            continue;
        }
        let d = distance(j, m.xy) / m.z;
        if d >= 1.0 {
            continue;
        }
        let a = 1.0 - smoothstep(0.7, 1.0, d + (a_noise(j * 0.9 + m.xy) - 0.5) * 0.25);
        let kind = floor(m.w * 0.25);
        let s = m.w - kind * 4.0;
        if kind < 0.5 {
            // (a spell's scorch is never burnt through as the Ashen wastes are: it is char of a warm umber (below 0.75,
            // see `char_col`), alight at its heart for a moment and with a rim of embers round it while it is fresh)
            st.r = max(st.r, a * min(0.7, s * 1.6));
            let rim = smoothstep(0.45, 0.72, d) * (1.0 - smoothstep(0.8, 0.97, d));
            st.b = max(st.b, a * (smoothstep(0.75, 1.0, s) * (1.0 - smoothstep(0.3, 0.6, d)) + smoothstep(0.35, 0.8, s) * rim * 0.75));
        } else if kind < 1.5 {
            st.g = max(st.g, a * min(1.0, s * 1.6));
        } else {
            st.a = max(st.a, a * min(1.0, s * 1.5));
        }
    }
    return st;
}

// The colour burnt ground is charred to: a warm umber where a spell has scorched it (st.r up to 0.7), the ash-black of
// the Ashen wastes where it is burnt through (st.r 1).
fn char_col(r: f32) -> vec3<f32> {
    return mix(vec3(0.14, 0.075, 0.035), pd_at(37).rgb, smoothstep(0.72, 0.95, r));
}

struct Meadow {
    root: vec3<f32>,
    tip: vec3<f32>,
}

// the land's colour at a place: at the foot of its grass, and at the tips (each zone has its own four greens)
fn meadow_old(xz: vec2<f32>, zw: vec4<f32>) -> Meadow {
    let a = a_noise(xz * 0.03 + 3.0) * 0.65 + a_noise(xz * 0.09 + 31.0) * 0.35;
    let lush = a_noise(xz * 0.07 + 17.0);
    let dry = a_noise(xz * 0.016 + 40.0);
    var tip = vec3(0.0);
    var sum = 0.0;
    for (var z = 0; z < 4; z++) {
        let w = zw[z];
        if w < 0.002 {
            continue;
        }
        var t = mix(pd_at(19 + i32(z * 4)).rgb, pd_at(19 + i32(z * 4 + 1)).rgb, smoothstep(0.3, 0.72, a));
        t = mix(t, pd_at(19 + i32(z * 4 + 2)).rgb, smoothstep(0.6, 0.86, dry) * 0.45);
        t = mix(t, pd_at(19 + i32(z * 4 + 3)).rgb, smoothstep(0.58, 0.9, lush) * 0.6);
        tip += t * w;
        sum += w;
    }
    tip /= max(sum, 1e-3);
    // (the shadow moor, east beyond the old island: tussock grass, olive and rust-brown, with dark heather between)
    let moor = smoothstep(440.0, 500.0, xz.x) * (1.0 - smoothstep(300.0, 360.0, abs(xz.y)));
    if moor > 0.0 {
        let l = dot(tip, vec3(0.3, 0.59, 0.11));
        var m = mix(vec3(l * 0.95, l * 0.92, l * 0.32), vec3(l * 1.1, l * 0.62, l * 0.3), smoothstep(0.45, 0.8, dry));
        m = mix(m, vec3(l * 0.62, l * 0.4, l * 0.52), smoothstep(0.62, 0.88, lush) * 0.7);
        tip = mix(tip, m * 0.85, moor * 0.8);
    }
    // (the new lands beyond the necks of land: north-west the amber steppe, north-east the dragon ridge's scorched
    // turf, south-west the jungle's deep green, south-east the desert's sand)
    let north = smoothstep(-520.0, -600.0, xz.y);
    let south = smoothstep(520.0, 600.0, xz.y);
    let east = smoothstep(-25.0, 25.0, xz.x);
    if north + south > 0.0 {
        let l = dot(tip, vec3(0.3, 0.59, 0.11));
        let steppe = north * (1.0 - east);
        let ridge = north * east;
        let jungle = south * (1.0 - east);
        let desert = south * east;
        // amber grass, paler where it is driest, a little green left in the hollows
        let amber = mix(vec3(0.56, 0.4, 0.13), vec3(0.74, 0.58, 0.24), smoothstep(0.35, 0.85, dry)) * (0.85 + 0.3 * a);
        tip = mix(tip, mix(amber, tip, smoothstep(0.7, 0.95, lush) * 0.35), steppe * 0.9);
        // scorched: olive-black and rust, ash-grey in drifts
        let burnt = mix(vec3(l * 0.62, l * 0.5, l * 0.4), vec3(l * 0.85, l * 0.55, l * 0.36), smoothstep(0.4, 0.8, dry));
        tip = mix(tip, mix(burnt, vec3(0.2, 0.19, 0.18), smoothstep(0.65, 0.9, a) * 0.5), ridge * 0.88);
        // the jungle: deeper, bluer green
        tip = mix(tip, tip * vec3(0.72, 1.08, 0.86), jungle * 0.8);
        // the desert: sand, warm and pale, in dunes of lighter and darker
        let sand = mix(vec3(0.78, 0.56, 0.3), vec3(0.96, 0.76, 0.46), smoothstep(0.25, 0.8, a)) * (0.9 + 0.2 * dry);
        tip = mix(tip, sand, desert * 0.95);
        // (between the blades: the same colour in shade, not the meadow's cool green-blue; in the desert, sand)
        let root = mix(tip * vec3(0.2, 0.42, 0.5), tip * mix(0.55, 0.82, desert), clamp(steppe + ridge * 0.7 + desert, 0.0, 1.0));
        return Meadow(root, tip);
    }
    return Meadow(tip * vec3(0.2, 0.42, 0.5), tip);
}

// the land's colour at a place: the old lands' (above), and over it the Splitterlande's own
fn meadow(xz: vec2<f32>, zw: vec4<f32>) -> Meadow {
    let m0 = meadow_old(xz, zw);
    let tip = m0.tip;
    let a = a_noise(xz * 0.03 + 3.0) * 0.65 + a_noise(xz * 0.09 + 31.0) * 0.35;
    let lush = a_noise(xz * 0.07 + 17.0);
    let dry = a_noise(xz * 0.016 + 40.0);
    // (the Splitterlande, across the sea in the four corners of the world and east beyond the moor)
    let cx = smoothstep(560.0, 640.0, abs(xz.x));
    let cz = smoothstep(420.0, 470.0, abs(xz.y));
    let corner = cx * cz;
    let astral = smoothstep(740.0, 790.0, xz.x) * (1.0 - smoothstep(400.0, 440.0, abs(xz.y)));
    // (the Dämmermark, the isles out in the western sea)
    let west = smoothstep(-770.0, -820.0, xz.x) * (1.0 - smoothstep(430.0, 470.0, abs(xz.y)));
    if corner + astral + west > 0.0 {
        let e = step(0.0, xz.x);
        let s = step(0.0, xz.y);
        let sky = corner * e * (1.0 - s);
        let primal = corner * e * s;
        let spore = corner * (1.0 - e) * s;
        let crystal = corner * (1.0 - e) * (1.0 - s);
        var t = tip;
        // the Himmelsbruch: long wind-combed grass, silver-green, pale where the wind lays it flat
        let silver = mix(vec3(0.42, 0.56, 0.4), vec3(0.78, 0.84, 0.72), smoothstep(0.3, 0.85, a)) * (0.9 + 0.2 * dry);
        t = mix(t, mix(silver, vec3(0.62, 0.6, 0.78), smoothstep(0.7, 0.95, lush) * 0.4), sky);
        // the Urzeitkessel: rank, rich green, almost yellow in the sun, with rust where the ground steams
        let rank = mix(vec3(0.16, 0.42, 0.06), vec3(0.5, 0.66, 0.1), smoothstep(0.35, 0.8, a));
        t = mix(t, mix(rank, vec3(0.52, 0.3, 0.1), smoothstep(0.7, 0.92, dry) * 0.5), primal);
        // the Sporenschlund: mould and moss, violet and teal, the odd tuft glowing
        let mould = mix(vec3(0.32, 0.16, 0.42), vec3(0.1, 0.44, 0.42), smoothstep(0.3, 0.75, a));
        t = mix(t, mould + vec3(0.1, 0.5, 0.4) * smoothstep(0.82, 0.96, lush), spore);
        // the Kristallhain: pale grass, rose and ice-blue, as if frosted with glass
        let pale = mix(vec3(0.86, 0.68, 0.78), vec3(0.62, 0.82, 0.9), smoothstep(0.3, 0.75, a)) * (0.88 + 0.2 * dry);
        t = mix(t, pale, crystal);
        // the astral isles: dusk-blue grass with a silver sheen at the tips, and star-motes in it
        let dusk = mix(vec3(0.16, 0.18, 0.46), vec3(0.42, 0.3, 0.7), smoothstep(0.3, 0.8, a)) + vec3(0.5, 0.5, 0.7) * smoothstep(0.9, 0.98, lush);
        t = mix(t, dusk, astral);
        // the Dämmermark: three bands, north to south
        let titan = west * (1.0 - smoothstep(-150.0, -110.0, xz.y));
        let gloam = west * smoothstep(110.0, 150.0, xz.y);
        let tide = west - titan - gloam;
        // the Gezeitengrund: salt grass, sea-green and sandy, bleached where the spray reaches
        let salt = mix(vec3(0.3, 0.5, 0.36), vec3(0.62, 0.66, 0.44), smoothstep(0.3, 0.8, a)) * (0.9 + 0.2 * dry);
        t = mix(t, mix(salt, vec3(0.2, 0.52, 0.5), smoothstep(0.7, 0.95, lush) * 0.5), tide);
        // the Titanengrab: cold, thin, grey-ochre grass, frost on its tips
        let cold = mix(vec3(0.44, 0.42, 0.34), vec3(0.7, 0.68, 0.6), smoothstep(0.3, 0.8, a)) * (0.88 + 0.16 * dry);
        t = mix(t, mix(cold, vec3(0.82, 0.86, 0.9), smoothstep(0.75, 0.95, lush) * 0.5), titan);
        // the Dämmerreich: deep blue-green under a violet dusk, silver tips, fireflies of light in it
        let gl = mix(vec3(0.12, 0.26, 0.3), vec3(0.42, 0.4, 0.62), smoothstep(0.3, 0.8, a)) + vec3(0.7, 0.8, 0.5) * smoothstep(0.92, 0.985, lush);
        t = mix(t, gl, gloam);
        let k = clamp(corner + astral + west, 0.0, 1.0) * 0.92;
        let tip2 = mix(tip, t, k);
        let root = mix(m0.root, tip2 * 0.5, k);
        return Meadow(root, tip2);
    }
    return m0;
}

// the zone's straw colour (the odd dry blade)
fn straw(zw: vec4<f32>) -> vec3<f32> {
    return pd_at(19 + i32(2)).rgb * zw.x + pd_at(19 + i32(6)).rgb * zw.y + pd_at(19 + i32(10)).rgb * zw.z + pd_at(19 + i32(14)).rgb * zw.w;
}
