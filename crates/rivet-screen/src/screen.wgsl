// Shows a game's picture in a window, plain or as on an old television. The
// PC player runs this as it is; the web player runs a translation to GLSL.

struct Screen {
    // The size of the window, and 1 in `z` for the television.
    window: vec4f,
    // Where the picture goes: left, top, width and height in window pixels.
    place: vec4f,
    // The size of the picture in its own pixels.
    picture: vec4f,
}

@group(0) @binding(0) var<uniform> screen: Screen;
@group(0) @binding(1) var picture: texture_2d<f32>;

struct Corner {
    @builtin(position) at: vec4f,
    // The place in the window, from (0, 0) at the top left to (1, 1).
    @location(0) spot: vec2f,
}

// One triangle that is larger than the window.
@vertex
fn corner(@builtin(vertex_index) index: u32) -> Corner {
    let x = f32(index & 1u) * 4.0 - 1.0;
    let y = f32(index >> 1u) * 4.0 - 1.0;
    return Corner(vec4f(x, y, 0.0, 1.0), vec2f(x + 1.0, 1.0 - y) * 0.5);
}

@fragment
fn pixel(in: Corner) -> @location(0) vec4f {
    let at = in.spot * screen.window.xy;
    let spot = (at - screen.place.xy) / screen.place.zw;
    if screen.window.z > 0.5 {
        return vec4f(television(spot, at), 1.0);
    }
    if outside(spot) {
        return vec4f(0.0, 0.0, 0.0, 1.0);
    }
    return vec4f(sharp(spot), 1.0);
}

fn outside(spot: vec2f) -> bool {
    return any(spot < vec2f(0.0)) || any(spot >= vec2f(1.0));
}

// A pixel of the picture; beyond the border it is the one at the border.
fn texel(at: vec2f) -> vec3f {
    let last = screen.picture.xy - 1.0;
    return textureLoad(picture, vec2i(clamp(at, vec2f(0.0), last)), 0).rgb;
}

// Hard pixels. When their borders fall inside a window pixel, only that one is
// blended, so that all look equally wide at any size.
fn sharp(spot: vec2f) -> vec3f {
    let scale = screen.place.zw / screen.picture.xy;
    let at = spot * screen.picture.xy - 0.5;
    let first = floor(at);
    let mix_by = clamp((at - first - 0.5) * scale + 0.5, vec2f(0.0), vec2f(1.0));
    let above = mix(texel(first), texel(first + vec2f(1.0, 0.0)), mix_by.x);
    let below = mix(texel(first + vec2f(0.0, 1.0)), texel(first + 1.0), mix_by.x);
    return mix(above, below, mix_by.y);
}

// ---- The television ----

// How far the glass bulges, horizontally and vertically.
const BULGE = vec2f(0.018, 0.026);
// How soft pixels are along a line, and how far lines stand apart.
const BEAM = 2.6;
const LINES = 5.0;
// How dark the phosphor stripes of the other colours are.
const STRIPES = 0.78;
const GAMMA = 2.3;

fn television(spot: vec2f, at: vec2f) -> vec3f {
    let centred = spot * 2.0 - 1.0;
    let bent = centred * (1.0 + BULGE * centred.yx * centred.yx);
    let on_glass = bent * 0.5 + 0.5;
    let scale = screen.place.w / screen.picture.y;
    let light = beam(on_glass, scale) * stripes(at.x, scale) * corners(bent);
    return pow(light, vec3f(1.0 / GAMMA));
}

// The light of the two lines next to a place. A bright line is wider than a
// dark one, as on a real tube.
fn beam(spot: vec2f, scale: f32) -> vec3f {
    let at = spot * screen.picture.xy - 0.5;
    let line = floor(at.y);
    let below = at.y - line;
    // Lines need some window pixels to stand apart.
    let apart = LINES * clamp((scale - 1.0) * 0.5, 0.0, 1.0);
    let first = along(at.x, line);
    let second = along(at.x, line + 1.0);
    let one = first * exp(-apart * below * below * (1.6 - first));
    let two = second * exp(-apart * (1.0 - below) * (1.0 - below) * (1.6 - second));
    let sum = one + two;
    // Without a gap both lines count half.
    return mix(mix(first, second, below), sum, clamp(scale - 1.0, 0.0, 1.0));
}

// The light at a place of one line, softened over its neighbours.
fn along(x: f32, line: f32) -> vec3f {
    let first = floor(x);
    var light = vec3f(0.0);
    var weights = 0.0;
    for (var i = -1; i <= 2; i++) {
        let column = first + f32(i);
        let away = x - column;
        let weight = exp(-BEAM * away * away);
        light += weight * pow(texel(vec2f(column, line)), vec3f(GAMMA));
        weights += weight;
    }
    return light / weights;
}

// Red, green and blue phosphor, one window pixel each, and as much brighter as
// the stripes take away.
fn stripes(x: f32, scale: f32) -> vec3f {
    let dark = mix(1.0, STRIPES, clamp((scale - 1.0) * 0.5, 0.0, 1.0));
    let stripe = i32(x) % 3;
    var light = vec3f(dark);
    if stripe == 0 {
        light.r = 1.0;
    } else if stripe == 1 {
        light.g = 1.0;
    } else {
        light.b = 1.0;
    }
    return light * 3.0 / (1.0 + 2.0 * dark);
}

// Black outside of the rounded glass, and a little darker towards its corners.
fn corners(bent: vec2f) -> f32 {
    let radius = 0.05;
    let beyond = max(abs(bent) - (1.0 - radius), vec2f(0.0));
    let edge = 1.0 - smoothstep(radius - 0.008, radius, length(beyond));
    let shade = 1.0 - 0.12 * dot(bent * bent, bent * bent);
    return edge * shade;
}
