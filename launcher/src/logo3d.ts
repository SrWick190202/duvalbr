/**
 * The DUVALBR wordmark as solid chrome, drawn with plain WebGL2.
 *
 * The outlines at the end of this file are
 * swept along a bevel profile (lip, chamfer, fillet,
 * wall) into a real solid, set in a dark studio with a soft light of dusk behind
 * it, and orbited by a camera whose last position is the one the picture was drawn
 * from. The film can therefore end exactly on top of the flat logo of the page,
 * without a visible cut.
 *
 * Nothing is downloaded and nothing stays behind: `destroy()` stops the loop,
 * gives every buffer, texture and program back and drops the context.
 */

export interface LogoFilmHooks {
  /** Box of the flat logo the solid one has to land on, in viewport pixels. */
  landing(): DOMRect | null
  /** The first picture is on screen. */
  onStart(): void
  /** The solid logo leaves the middle, the page starts to show through. */
  onLanding(): void
  /** The solid logo covers the flat one. */
  onEnd(): void
  /** Shaders refused, context lost, or a machine that cannot keep up. */
  onFail(): void
}

export interface LogoFilm {
  /** Stops on the current picture. */
  freeze(): void
  /** Stops and gives everything back to the graphics card. */
  destroy(): void
}

/** Size of the flat logo. World units are its pixels, centred, y up. */
const LOGO_W = 560
const LOGO_H = 276
/** Width of the bevel around the letters. */
const TRIM = 3.25
/** Thickness of the letters in the flat logo. */
const DEPTH = 24
/** Where the flat logo was drawn from. */
const REST_YAW = 0.0405
const REST_PITCH = -0.2182
const REST_DIST = 1154
/** Seconds: the camera settles, the logo leaves the middle, it has landed. */
const SETTLED = 2
const LEAVE = 2.3
const LANDED = 2.9

/* ------------------------------------------------------------------ solid */

/**
 * Cross section of the letters, from the face outwards: distance to the outline,
 * height, tilt of the surface in degrees (0 faces the viewer, 90 faces out) and
 * band (0 lip, 1 chamfer, 2 fillet, 3 to 4 wall).
 */
const PROFILE: readonly (readonly [number, number, number, number])[] = [
  [-TRIM, 0, -48, 0],
  [-2.95, 0.34, -14, 0],
  [-2.62, 0.34, 20, 0],
  [-2.3, 0.1, 36, 1],
  [-0.8, -1.3, 50, 1],
  [-0.45, -1.62, 44, 2],
  [-0.12, -2, 66, 2],
  [0, -2.3, 90, 3],
  [0, 1 - DEPTH, 90, 4],
  [-1, -DEPTH, 140, 4],
]
const STRIDE = 20

interface Solid {
  /** Position (3 floats), then normal and band (4 signed shorts). */
  vertices: ArrayBuffer
  indices: Uint16Array
  /** First ring and number of rings of each outline. */
  loops: [number, number][]
  /** Slopes of the pillow shape of the faces, one pair per point of the sheet. */
  slopes: Float32Array
}

function readOutlines(): Float32Array[] {
  const digits = '0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz-_'
  return OUTLINES.split('.').map(code => {
    const at = (i: number): number => digits.indexOf(code[i])
    const points = new Float32Array((code.length - 2) / 2)
    let x = at(0) * 4096 + at(1) * 64 + at(2)
    let y = at(3) * 4096 + at(4) * 64 + at(5)
    let n = 0
    points[n++] = x / 64
    points[n++] = y / 64
    for (let i = 6; i < code.length; i += 4) {
      x += at(i) * 64 + at(i + 1) - 2048
      y += at(i + 2) * 64 + at(i + 3) - 2048
      points[n++] = x / 64
      points[n++] = y / 64
    }
    return points
  })
}

function buildSolid(): Solid {
  const outlines = readOutlines()
  // Two rings per control point, and two numbers per control point.
  const rings = outlines.reduce((sum, points) => sum + points.length, 0)
  const px = new Float32Array(rings)
  const py = new Float32Array(rings)
  const nx = new Float32Array(rings)
  const ny = new Float32Array(rings)
  const loops: [number, number][] = []

  // Points of the closed cubic B-splines, and their outward normals.
  let ring = 0
  for (const points of outlines) {
    const count = points.length
    loops.push([ring, count])
    for (let i = 0; i < count; i += 2) {
      const a = (i + count - 2) % count
      const c = (i + 2) % count
      const d = (i + 4) % count
      const sum = (axis: number, wa: number, wb: number, wc: number, wd: number): number =>
        points[a + axis] * wa + points[i + axis] * wb + points[c + axis] * wc + points[d + axis] * wd
      for (let half = 0; half < 2; half++, ring++) {
        const at: [number, number, number, number] = half ? [1 / 48, 23 / 48, 23 / 48, 1 / 48] : [1 / 6, 4 / 6, 1 / 6, 0]
        const along: [number, number, number, number] = half ? [-0.125, -0.625, 0.625, 0.125] : [-0.5, 0, 0.5, 0]
        px[ring] = sum(0, ...at) - LOGO_W / 2
        py[ring] = LOGO_H / 2 - sum(1, ...at)
        const tx = sum(0, ...along)
        const ty = sum(1, ...along)
        const length = Math.hypot(tx, ty) || 1
        nx[ring] = -ty / length
        ny[ring] = -tx / length
      }
    }
  }

  // The bevel gets thinner where a letter is too narrow for it: the radius of
  // the largest disc that touches the outline there and stays inside the letter.
  const cell = (v: number): number => (v + 512) >> 3
  const grid = new Map<number, number[]>()
  for (let i = 0; i < rings; i++) {
    const key = cell(px[i]) * 256 + cell(py[i])
    const list = grid.get(key)
    if (list) list.push(i)
    else grid.set(key, [i])
  }
  const room = new Float32Array(rings).fill(1)
  for (let i = 0; i < rings; i++) {
    let radius = 99
    for (let gx = -1; gx < 2; gx++) {
      for (let gy = -1; gy < 2; gy++) {
        for (const j of grid.get((cell(px[i]) + gx) * 256 + cell(py[i]) + gy) ?? []) {
          const dx = px[j] - px[i]
          const dy = py[j] - py[i]
          const inwards = -(dx * nx[i] + dy * ny[i])
          if (inwards > 0.001) radius = Math.min(radius, (dx * dx + dy * dy) / (2 * inwards))
        }
      }
    }
    room[i] = Math.min(1, (radius * 0.86) / TRIM)
  }

  const steps = PROFILE.length
  const vertices = new ArrayBuffer(rings * steps * STRIDE)
  const floats = new Float32Array(vertices)
  const shorts = new Int16Array(vertices)
  const indices = new Uint16Array(rings * (steps - 1) * 6)
  let quad = 0
  for (const [first, count] of loops) {
    for (let i = 0; i < count; i++) {
      const r = first + i
      const before = first + ((i + count - 1) % count)
      const after = first + ((i + 1) % count)
      const width = (Math.min(room[r], room[before], room[after]) + room[before] + room[r] + room[after]) / 4
      const narrow = Math.min(width, room[r])
      for (let s = 0; s < steps; s++) {
        const [offset, height, tilt, band] = PROFILE[s]
        const front = band < 4
        const out = front ? offset * narrow : offset
        const at = (r * steps + s) * STRIDE
        floats[at / 4] = px[r] + nx[r] * out
        floats[at / 4 + 1] = py[r] + ny[r] * out
        floats[at / 4 + 2] = front && band < 3 ? height * narrow : height
        const angle = (tilt * Math.PI) / 180
        shorts[at / 2 + 6] = nx[r] * Math.sin(angle) * 32767
        shorts[at / 2 + 7] = ny[r] * Math.sin(angle) * 32767
        shorts[at / 2 + 8] = Math.cos(angle) * 32767
        shorts[at / 2 + 9] = (band / 4) * 32767
        if (s === steps - 1) continue
        const v = r * steps + s
        const w = after * steps + s
        indices.set([v, w, v + 1, v + 1, w, w + 1], quad)
        quad += 6
      }
    }
  }
  return { vertices, indices, loops, slopes: pillow(floats, loops) }
}

/** Logo pixels per point of the sheet below, and its size. */
const MESH = 2
const SHEET_W = LOGO_W / MESH
const SHEET_H = LOGO_H / MESH

/** The faces swell a little: slopes of a soap film stretched over the letters. */
function pillow(vertices: Float32Array, loops: [number, number][]): Float32Array {
  const slopes = new Float32Array(SHEET_W * SHEET_H * 2)
  const sheet = document.createElement('canvas')
  sheet.width = SHEET_W
  sheet.height = SHEET_H
  const ink = sheet.getContext('2d', { willReadFrequently: true })
  if (!ink) return slopes
  const stride = (PROFILE.length * STRIDE) / 4
  ink.beginPath()
  for (const [first, count] of loops) {
    for (let i = 0; i < count; i++) {
      const at = (first + i) * stride
      const x = (vertices[at] + LOGO_W / 2) / MESH
      const y = (LOGO_H / 2 - vertices[at + 1]) / MESH
      if (i === 0) ink.moveTo(x, y)
      else ink.lineTo(x, y)
    }
    ink.closePath()
  }
  ink.fill('evenodd')
  const pixels = ink.getImageData(0, 0, SHEET_W, SHEET_H).data
  const last = SHEET_W * (SHEET_H - 1)
  const inside: number[] = []
  for (let i = SHEET_W; i < last; i++) if (pixels[i * 4 + 3] > 127) inside.push(i)

  const film = new Float32Array(SHEET_W * SHEET_H)
  for (let pass = 0; pass < 18; pass++) {
    for (const i of inside) {
      const level = (film[i - 1] + film[i + 1] + film[i - SHEET_W] + film[i + SHEET_W] + MESH * MESH) / 4
      film[i] += 1.55 * (level - film[i])
    }
    inside.reverse()
  }
  const known = new Uint8Array(SHEET_W * SHEET_H)
  for (const i of inside) {
    known[i] = 1
    slopes[i * 2] = (film[i + 1] - film[i - 1]) / (18 * MESH)
    slopes[i * 2 + 1] = (film[i - SHEET_W] - film[i + SHEET_W]) / (18 * MESH)
  }

  // Carry the slopes a little over the edge, where the texture is still read...
  const around = [-1, 1, -SHEET_W, SHEET_W, -SHEET_W - 1, -SHEET_W + 1, SHEET_W - 1, SHEET_W + 1]
  const wide = inside.slice()
  let edge = inside
  for (let pass = 0; pass < 3; pass++) {
    const next: number[] = []
    for (const i of edge) {
      for (let side = 0; side < 4; side++) {
        const j = i + around[side]
        if (known[j] || j < SHEET_W || j >= last) continue
        known[j] = 2
        next.push(j)
      }
    }
    for (const j of next) {
      let sx = 0
      let sy = 0
      let n = 0
      for (const side of around) {
        const k = j + side
        if (known[k] !== 1) continue
        sx += slopes[k * 2]
        sy += slopes[k * 2 + 1]
        n++
      }
      slopes[j * 2] = sx / n
      slopes[j * 2 + 1] = sy / n
    }
    for (const j of next) {
      known[j] = 1
      wide.push(j)
    }
    edge = next
  }
  // ...and blur them: the sheet is made of squares, the chrome is not.
  for (let pass = 0; pass < 4; pass++) {
    const step = pass % 2 ? SHEET_W : 1
    const rough = slopes.slice()
    for (const i of wide) {
      if (!known[i - step] || !known[i + step]) continue
      for (let axis = 0; axis < 2; axis++) {
        slopes[i * 2 + axis] = (rough[(i - step) * 2 + axis] + 2 * rough[i * 2 + axis] + rough[(i + step) * 2 + axis]) / 4
      }
    }
  }
  return slopes
}

/** How far from the skyline the reflections go; the picture shows the first 96. */
const RAMP = 240

/** Reflection seen in the faces: colours by distance to the skyline. */
function skyRamp(): Uint8Array {
  const above: [number, number][] = [
    [0, 0xfff6e4], [6, 0xfff0d2], [14, 0xffe0ae], [24, 0xffc88a], [36, 0xffab74], [50, 0xff8a78], [64, 0xff6c8e],
    [78, 0xe855a4], [92, 0xb848b8], [112, 0x7a38b0], [146, 0x3e2080], [186, 0x1e1250], [RAMP, 0x0f0a2c],
  ]
  const below: [number, number][] = [
    [0, 0x35104e], [4, 0x35104e], [9, 0x501a78], [15, 0x7428a4], [22, 0x9c44c4], [31, 0xc26ad2], [42, 0xe092d6],
    [54, 0xf4b8d8], [68, 0xffd6dc], [84, 0xffeae4], [104, 0xf0c8e8], [134, 0xa064cc], [168, 0x4c2690], [200, 0x22124e], [RAMP, 0x140a30],
  ]
  const data = new Uint8Array(256 * 2 * 4)
  ;[above, below].forEach((stops, row) => {
    for (let i = 0; i < 256; i++) {
      const d = (i / 255) * RAMP
      let s = 0
      while (s < stops.length - 2 && stops[s + 1][0] < d) s++
      const [from, a] = stops[s]
      const [to, b] = stops[s + 1]
      const f = clamp((d - from) / (to - from))
      for (let c = 0; c < 3; c++) {
        const shift = 16 - c * 8
        data[(row * 256 + i) * 4 + c] = Math.round(mix((a >> shift) & 255, (b >> shift) & 255, f))
      }
      data[(row * 256 + i) * 4 + 3] = 255
    }
  })
  return data
}

/* ---------------------------------------------------------------- shaders */

// Pictures between two passes hold square roots, halved: 8 bits are then enough
// for the darks, and highlights may be twice as bright as white.
const COMMON = `#version 300 es
precision highp float;
vec3 pack(vec3 c) { return sqrt(clamp(c, 0., 2.) * .5); }
vec3 unpack(vec3 c) { return c * c * 2.; }
float hash(vec2 p) {
  vec3 q = fract(p.xyx * .1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3. - 2. * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
`

const SOLID_VS = `#version 300 es
layout(location = 0) in vec3 aPlace;
layout(location = 1) in vec4 aNormal;
uniform mat4 uCamera;
uniform float uDeep, uFace;
out vec3 vPlace;
centroid out vec4 vNormal;
void main() {
  vec3 p = aPlace;
  if (uFace > .5) p = vec3(vec2(gl_VertexID & 1, gl_VertexID >> 1) * vec2(576, 292) - vec2(288, 146), 0);
  else if (p.z < -2.4) p.z = (p.z + 2.3) * uDeep - 2.3;
  vPlace = p;
  vNormal = aNormal;
  gl_Position = uCamera * vec4(p, 1);
}`

const MASK_FS = `#version 300 es
precision mediump float;
out vec4 oColor;
void main() { oColor = vec4(0); }`

const CHROME_FS = `${COMMON}
in vec3 vPlace;
centroid in vec4 vNormal;
uniform vec3 uEye;
uniform float uFace, uDeep, uFront, uSweep, uDusk;
uniform vec2 uPillow;
uniform sampler2D uRamp, uSlopes;
out vec4 oColor;
const vec3 REST = vec3(45.7, -249.9, 1126.);
const vec3 KEY = vec3(-.6275, .7735, -.09);

vec3 sky(float w) {
  float soft = max(fwidth(w), .35) * .8;
  float x = clamp(abs(w) / 240., .002, .998);
  return mix(texture(uRamp, vec2(x, .75)).rgb, texture(uRamp, vec2(x, .25)).rgb, smoothstep(-soft, soft, w));
}

// What the bevel and the walls see: a large soft light on the upper left, night
// below, a rose light on the right and a blue one on the left.
vec3 studio(vec3 r) {
  vec3 c = mix(vec3(.016, .010, .040), vec3(.10, .045, .17), smoothstep(-.35, -1., r.y));
  c = mix(c, vec3(.40, .18, .32), smoothstep(.12, .75, r.y));
  c = mix(c, vec3(1.1, 1.07, 1.12), smoothstep(.12, .5, dot(r, KEY)));
  c += uDusk * vec3(1.45, .42, .28) * pow(max(dot(r, vec3(.94, -.1, .32)), 0.), 4.);
  c += uDusk * vec3(.62, .22, 1.15) * pow(max(dot(r, vec3(-.83, -.45, .33)), 0.), 4.);
  return c;
}

void main() {
  vec3 view = normalize(vPlace - uEye);
  float across = vPlace.x - .35 * vPlace.y;
  float band = vNormal.w * 4.;
  float shine;
  vec3 c;
  if (uFace > .5) {
    vec2 slope = texture(uSlopes, vec2(.5 + vPlace.x / 560., .5 - vPlace.y / 276.)).xy;
    slope *= uPillow.x + uPillow.y * min(dot(slope, slope), 1.6);
    vec3 r = reflect(view, normalize(vec3(-slope, 1)));
    // Seen from the resting place, a flat face shows the picture itself.
    vec2 turn = r.xy - normalize(vPlace - REST).xy;
    c = sky(vPlace.y - .2 * vPlace.x - 21. + 260. * (turn.y - .2 * turn.x));
    shine = .7;
  } else {
    vec3 n = normalize(vNormal.xyz);
    vec3 r = reflect(view, n);
    vec2 side = normalize(vNormal.xy + 1e-4);
    float upper = dot(side, vec2(-.62, .785));
    if (band < 2.6) {
      c = studio(r);
      c = mix(c, vec3(1., .95, 1.), smoothstep(.7, .15, band) * .82);
      vec3 rim = mix(vec3(.76, .62, .74), vec3(.24, .12, .32), smoothstep(-.1, .6, upper));
      c = mix(c, rim, smoothstep(1.25, 1.8, band) * .85);
      shine = 1.;
    } else {
      float depth = clamp((-2.3 - vPlace.z) / (21.7 * uDeep), 0., 1.);
      // Bent walls show the light as upright bars, straight ones a single tone.
      float turn = atan(side.y, side.x);
      float bars = .5 + .28 * sin(turn * 9. + 1.2) + .22 * sin(turn * 17. + depth * 1.5);
      c = mix(vec3(.013, .006, .030), vec3(.21, .09, .29), smoothstep(.04, .95, depth) * (.45 + .75 * bars));
      c += vec3(.44, .28, .42) * bars * bars * bars * bars * smoothstep(.1, .8, depth) * .55;
      c += studio(r) * uDusk * .3 * (.3 + .7 * depth);
      float graze = pow(1. - abs(dot(view, n)), 2.5);
      c += uDusk * graze * mix(vec3(.46, .16, .95), vec3(1., .34, .30), smoothstep(-.5, .5, n.x)) * .55;
      shine = .5;
    }
  }
  // The light runs over the letters from left to right: night before, lit behind.
  float ahead = uFront - across;
  float lit = smoothstep(0., 120., ahead);
  float crest = exp(-ahead * ahead / 900.);
  vec3 night = c * vec3(.016, .02, .045) + (1. - uFace) * uDusk * vec3(.02, .055, .11) * smoothstep(2.4, .3, band);
  c = mix(night, c, lit) + crest * shine * (c * vec3(1.25, .85, .9) + vec3(.2, .08, .1));
  // Then a narrow glint follows.
  float glint = (uSweep - across) / 15.;
  float second = (uSweep - 40. - across) / 5.;
  c += (exp(-glint * glint) * vec3(.85, .9, 1.) * .75 + exp(-second * second) * vec3(.2, .26, .35)) * shine;
  oColor = vec4(pack(c) + (hash(gl_FragCoord.xy) - .5) / 255., 1);
}`

const SCREEN_VS = `#version 300 es
out vec2 vAt;
void main() {
  vAt = vec2(gl_VertexID << 1 & 2, gl_VertexID & 2);
  gl_Position = vec4(vAt * 2. - 1., 0, 1);
}`

const SPRITE_VS = `#version 300 es
layout(location = 0) in vec4 aBox;
layout(location = 1) in vec4 aInk;
out vec2 vAt;
flat out vec4 vInk;
void main() {
  vAt = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2. - 1.;
  vInk = aInk;
  gl_Position = vec4(aBox.xy + vAt * aBox.zw, 0, 1);
}`

const SPRITE_FS = `#version 300 es
precision highp float;
in vec2 vAt;
flat in vec4 vInk;
out vec4 oColor;
void main() {
  float r = length(vAt);
  float light;
  if (vInk.a < 0.) {
    vec2 a = abs(vAt), b = abs(vec2(vAt.x + vAt.y, vAt.x - vAt.y)) * .7071;
    float rays = exp(-a.x * 85.) * exp(-a.y * 3.6) + exp(-a.y * 85.) * exp(-a.x * 4.4)
      + .5 * (exp(-b.x * 110.) * exp(-b.y * 10.) + exp(-b.y * 110.) * exp(-b.x * 10.));
    light = (rays + exp(-r * r * 420.) * 1.6 + exp(-r * 13.) * .3) * pow(max(1. - r, 0.), 1.5);
  } else {
    light = smoothstep(1., 1. - vInk.a, r) * (.62 + .38 * smoothstep(.35, .95, r));
  }
  oColor = vec4(vInk.rgb * light, 0);
}`

const GLOW_FS = `#version 300 es
precision highp float;
in vec2 vAt;
uniform sampler2D uFrom;
uniform vec2 uStep;
uniform float uMode;
out vec4 oColor;
vec4 at(float x, float y) { return texture(uFrom, vAt + uStep * vec2(x, y)); }
void main() {
  if (uMode > 1.5) {
    oColor = (at(-1., 0.) + at(1., 0.) + at(0., -1.) + at(0., 1.) + 2. * (at(-.5, -.5) + at(.5, -.5) + at(-.5, .5) + at(.5, .5))) / 12.;
    return;
  }
  vec4 c = (4. * at(0., 0.) + at(-.5, -.5) + at(.5, -.5) + at(-.5, .5) + at(.5, .5)) / 8.;
  if (uMode < .5) c.rgb = max(c.rgb - .60, 0.) * 1.9;
  oColor = c;
}`

const FINAL_FS = `${COMMON}
in vec2 vAt;
uniform sampler2D uLogo, uLights, uGlow;
uniform vec2 uHeart;
uniform float uAspect, uTime, uDawn, uOpen, uShine;
out vec4 oColor;

vec3 srgb(vec3 c) { return mix(c * 12.92, 1.055 * pow(max(c, 1e-5), vec3(1. / 2.4)) - .055, step(.0031308, c)); }

// The studio: night blue that darkens towards the edges, and the last light of
// dusk as a haze behind the logo, rose at its heart and violet around it.
vec3 studio(vec2 at) {
  vec2 p = (at - uHeart) * vec2(uAspect, 1);
  vec3 c = mix(vec3(.0060, .0044, .0176), vec3(.0021, .0024, .0040), smoothstep(0., 1., length(p * vec2(.66, 1.))));
  float haze = noise(p * 1.7 + vec2(uTime * .09, 4.)) * .65 + noise(p * 3.6 - vec2(uTime * .07, 0)) * .35;
  vec2 violet = (p + vec2(.14, -.02)) * vec2(.62, 1.05);
  vec2 rose = (p - vec2(.13, .01)) * vec2(.70, 1.35);
  c += vec3(.013, .0045, .036) * exp(-dot(violet, violet) * 6.5) * uDawn;
  c += vec3(.088, .009, .040) * exp(-dot(rose, rose) * 10.) * (.70 + .60 * haze) * uDawn;
  return c;
}

void main() {
  vec4 e = texture(uLogo, vAt);
  vec3 c = e.a > .003 ? unpack(e.rgb / e.a) * e.a : vec3(0);
  float open = (1. - e.a) * uOpen;
  if (open > .002) c += (studio(vAt) + unpack(texture(uLights, vAt).rgb)) * open;
  float a = e.a + open;
  vec3 glow = unpack(texture(uGlow, vAt).rgb) * uShine;
  c = (a > .002 ? c / a : vec3(0)) + glow;
  c = mix(c, .9 + .1 * (1. - exp(-(c - .9) / .1)), step(.9, c));
  c = srgb(c) * a + srgb(min(glow, 1.)) * (1. - a);
  c += (hash(gl_FragCoord.xy + fract(uTime) * 61.) + hash(gl_FragCoord.yx + 17.) - 1.) * (1.6 / 255.) * uOpen;
  oColor = vec4(max(c, 0.), a);
}`

/* ------------------------------------------------------------------- film */

const clamp = (v: number, low = 0, high = 1): number => Math.min(high, Math.max(low, v))
const mix = (a: number, b: number, f: number): number => a + (b - a) * f
const ramp = (from: number, to: number, v: number): number => clamp((v - from) / (to - from))
const smooth = (from: number, to: number, v: number): number => {
  const f = ramp(from, to, v)
  return f * f * (3 - 2 * f)
}

/** Where the camera is, and where the middle of the logo lands on the screen. */
interface Pose {
  yaw: number
  pitch: number
  roll: number
  dist: number
  /** 0: the camera looks at the logo; 1: it looks straight ahead, like the picture. */
  shift: number
  /** Middle of the logo in pixels, y up, and pixels per world unit. */
  x: number
  y: number
  scale: number
}

/** Fills the column-major camera matrix and the position of the eye. */
function aim(pose: Pose, width: number, height: number, camera: Float32Array, eye: Float32Array): void {
  eye[0] = pose.dist * Math.sin(pose.yaw) * Math.cos(pose.pitch)
  eye[1] = pose.dist * Math.sin(pose.pitch)
  eye[2] = pose.dist * Math.cos(pose.yaw) * Math.cos(pose.pitch)
  const yaw = pose.yaw * (1 - pose.shift)
  const pitch = pose.pitch * (1 - pose.shift)
  const sy = Math.sin(yaw)
  const cy = Math.cos(yaw)
  const sp = Math.sin(pitch)
  const cp = Math.cos(pitch)
  const sr = Math.sin(pose.roll)
  const cr = Math.cos(pose.roll)
  const right = [cy * cr - sy * sp * sr, cp * sr, -sy * cr - cy * sp * sr]
  const up = [-sy * sp * cr - cy * sr, cp * cr, -cy * sp * cr + sy * sr]
  const back = [sy * cp, sp, cy * cp]
  const dot = (v: number[]): number => v[0] * eye[0] + v[1] * eye[1] + v[2] * eye[2]
  const depth = dot(back)
  const moveX = -dot(right)
  const moveY = -dot(up)
  const zoomX = (2 * pose.scale * depth) / width
  const zoomY = (2 * pose.scale * depth) / height
  const offX = (2 * (pose.x - pose.scale * moveX)) / width - 1
  const offY = (2 * (pose.y - pose.scale * moveY)) / height - 1
  const near = Math.max(20, depth - 700)
  const far = depth + 900
  const za = (far + near) / (far - near)
  const zb = (-2 * far * near) / (far - near)
  for (let i = 0; i < 3; i++) {
    camera[i * 4] = zoomX * right[i] - offX * back[i]
    camera[i * 4 + 1] = zoomY * up[i] - offY * back[i]
    camera[i * 4 + 2] = -za * back[i]
    camera[i * 4 + 3] = -back[i]
  }
  camera[12] = zoomX * moveX + offX * depth
  camera[13] = zoomY * moveY + offY * depth
  camera[14] = za * depth + zb
  camera[15] = depth
}

interface Target {
  frame: WebGLFramebuffer
  texture: WebGLTexture
  width: number
  height: number
}

interface Program {
  use: WebGLProgram
  at(name: string): WebGLUniformLocation | null
}

/**
 * A few lights far out of focus around the logo: place from its middle and radius
 * in heights of the window, how far they slide while the camera comes round
 * (behind the logo with it, close to the lens against it), strength, colour.
 */
const DISCS: readonly (readonly [number, number, number, number, number, number])[] = [
  [-0.74, 0.25, 0.046, 0.34, 0.17, 1], [-0.6, -0.3, 0.026, 0.3, 0.2, 2], [-0.52, 0.36, 0.017, 0.26, 0.2, 0],
  [0.62, 0.3, 0.03, 0.3, 0.2, 0], [0.77, 0.03, 0.042, 0.36, 0.16, 0], [0.57, -0.34, 0.021, 0.26, 0.2, 1],
  [0.18, -0.41, 0.015, 0.22, 0.18, 2],
  [-0.87, -0.12, 0.085, -0.22, 0.08, 2], [0.88, -0.25, 0.1, -0.26, 0.08, 1],
]
const DISC_INKS = [[1, 0.5, 0.55], [0.7, 0.4, 1], [1, 0.68, 0.36]]
/** The stars of the picture: place on the logo, size, turn, when they flash. */
const STARS: readonly (readonly [number, number, number, number])[] = [
  [-226, 31, 0.72, 1.28],
  [41, 90, 0.66, 1.46],
  [232, 117, 1, 1.72],
]

/** Pixels the film may fill: more would not show, and would cost memory. */
const SCREEN_LIMIT = 2560 * 1440
const LOGO_LIMIT = 2560 * 1440
const GLOW_LEVELS = 4

export function playLogoFilm(canvas: HTMLCanvasElement, hooks: LogoFilmHooks): LogoFilm | null {
  const found = canvas.getContext('webgl2', {
    alpha: true,
    premultipliedAlpha: true,
    antialias: false,
    depth: false,
    stencil: false,
    powerPreference: 'default',
    failIfMajorPerformanceCaveat: true,
  })
  if (!found) return null
  const gl: WebGL2RenderingContext = found

  /* Everything created on the graphics card is written down here, and given back. */
  const bin: (() => void)[] = []
  let screenBin: (() => void)[] = []
  let loop = 0
  let over = false

  const parallel = gl.getExtension('KHR_parallel_shader_compile') as { COMPLETION_STATUS_KHR: number } | null
  const programs: WebGLProgram[] = []

  function program(vertex: string, fragment: string): Program {
    const use = gl.createProgram()
    for (const [kind, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]] as const) {
      const shader = gl.createShader(kind)
      if (!shader) continue
      gl.shaderSource(shader, source)
      gl.compileShader(shader)
      gl.attachShader(use, shader)
      bin.push(() => gl.deleteShader(shader))
    }
    gl.linkProgram(use)
    programs.push(use)
    bin.push(() => gl.deleteProgram(use))
    const places = new Map<string, WebGLUniformLocation | null>()
    return {
      use,
      at(name) {
        let place = places.get(name)
        if (place === undefined) {
          place = gl.getUniformLocation(use, name)
          places.set(name, place)
        }
        return place
      },
    }
  }

  const mask = program(SOLID_VS, MASK_FS)
  const chrome = program(SOLID_VS, CHROME_FS)
  const sprite = program(SPRITE_VS, SPRITE_FS)
  const glow = program(SCREEN_VS, GLOW_FS)
  const final = program(SCREEN_VS, FINAL_FS)

  function texture(filter: number, into: (() => void)[]): WebGLTexture {
    const made = gl.createTexture()
    into.push(() => gl.deleteTexture(made))
    gl.bindTexture(gl.TEXTURE_2D, made)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE)
    return made
  }

  function target(width: number, height: number, levels = 1): Target {
    const picture = texture(levels > 1 ? gl.LINEAR_MIPMAP_LINEAR : gl.LINEAR, screenBin)
    gl.texStorage2D(gl.TEXTURE_2D, levels, gl.RGBA8, width, height)
    const frame = gl.createFramebuffer()
    screenBin.push(() => gl.deleteFramebuffer(frame))
    gl.bindFramebuffer(gl.FRAMEBUFFER, frame)
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, picture, 0)
    return { frame, texture: picture, width, height }
  }

  /* ---- geometry and fixed pictures */

  let solid: { all: WebGLVertexArrayObject; faces: WebGLVertexArrayObject; none: WebGLVertexArrayObject; sprites: WebGLVertexArrayObject } | null = null
  let spriteStore: WebGLBuffer | null = null
  let loops: [number, number][] = []
  let count = 0
  let slopes: WebGLTexture | null = null
  let reflections: WebGLTexture | null = null
  const sprites = new Float32Array(24 * 8)

  function vertexArray(): WebGLVertexArrayObject {
    const made = gl.createVertexArray()
    bin.push(() => gl.deleteVertexArray(made))
    gl.bindVertexArray(made)
    return made
  }

  function store(kind: number, data: ArrayBufferView | ArrayBuffer | number, usage: number): WebGLBuffer {
    const made = gl.createBuffer()
    bin.push(() => gl.deleteBuffer(made))
    gl.bindBuffer(kind, made)
    if (typeof data === 'number') gl.bufferData(kind, data, usage)
    else gl.bufferData(kind, data as ArrayBuffer, usage)
    return made
  }

  function build(shape: Solid): void {
    loops = shape.loops
    count = shape.indices.length

    const all = vertexArray()
    const vertices = store(gl.ARRAY_BUFFER, shape.vertices, gl.STATIC_DRAW)
    store(gl.ELEMENT_ARRAY_BUFFER, shape.indices, gl.STATIC_DRAW)
    gl.enableVertexAttribArray(0)
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, STRIDE, 0)
    gl.enableVertexAttribArray(1)
    gl.vertexAttribPointer(1, 4, gl.SHORT, true, STRIDE, 12)

    // The rim of the faces is the first point of every ring.
    const faces = vertexArray()
    gl.bindBuffer(gl.ARRAY_BUFFER, vertices)
    gl.enableVertexAttribArray(0)
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, STRIDE * PROFILE.length, 0)

    const discs = vertexArray()
    spriteStore = store(gl.ARRAY_BUFFER, sprites.byteLength, gl.DYNAMIC_DRAW)
    for (const place of [0, 1]) {
      gl.enableVertexAttribArray(place)
      gl.vertexAttribPointer(place, 4, gl.FLOAT, false, 32, place * 16)
      gl.vertexAttribDivisor(place, 1)
    }
    solid = { all, faces, none: vertexArray(), sprites: discs }

    slopes = texture(gl.LINEAR, bin)
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RG16F, SHEET_W, SHEET_H, 0, gl.RG, gl.FLOAT, shape.slopes)
    reflections = texture(gl.LINEAR, bin)
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.SRGB8_ALPHA8, 256, 2, 0, gl.RGBA, gl.UNSIGNED_BYTE, skyRamp())
  }

  /* ---- pictures the size of the window */

  let detail = 1
  let width = 0
  let height = 0
  let logo: Target | null = null
  let lights: Target | null = null
  let halo: Target[] = []
  let solidFrame: WebGLFramebuffer | null = null

  function fit(): void {
    const ratio = window.devicePixelRatio || 1
    const fullW = Math.max(16, canvas.clientWidth * ratio)
    const fullH = Math.max(16, canvas.clientHeight * ratio)
    const shrink = Math.min(1, Math.sqrt(SCREEN_LIMIT / (fullW * fullH))) * detail
    const w = Math.round(fullW * shrink)
    const h = Math.round(fullH * shrink)
    if (logo && w === width && h === height) return
    dropScreen()
    width = w
    height = h
    canvas.width = w
    canvas.height = h

    // The logo is drawn larger than the screen when there is room for it.
    const extra = clamp(Math.sqrt((LOGO_LIMIT * detail) / (w * h)), 1, 2)
    const logoW = Math.round(w * extra)
    const logoH = Math.round(h * extra)
    logo = target(logoW, logoH, 1 + Math.floor(Math.log2(Math.max(logoW, logoH))))
    const samples = Math.min(4, gl.getParameter(gl.MAX_SAMPLES) as number)
    solidFrame = gl.createFramebuffer()
    const frame = solidFrame
    screenBin.push(() => gl.deleteFramebuffer(frame))
    gl.bindFramebuffer(gl.FRAMEBUFFER, frame)
    for (const [format, slot] of [[gl.RGBA8, gl.COLOR_ATTACHMENT0], [gl.DEPTH24_STENCIL8, gl.DEPTH_STENCIL_ATTACHMENT]] as const) {
      const layer = gl.createRenderbuffer()
      screenBin.push(() => gl.deleteRenderbuffer(layer))
      gl.bindRenderbuffer(gl.RENDERBUFFER, layer)
      gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, format, logoW, logoH)
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, slot, gl.RENDERBUFFER, layer)
    }
    lights = target(Math.ceil(w / 2), Math.ceil(h / 2))
    halo = []
    for (let i = 0; i < GLOW_LEVELS; i++) halo.push(target(Math.max(2, w >> (i + 2)), Math.max(2, h >> (i + 2))))
  }

  function dropScreen(): void {
    for (const drop of screenBin) drop()
    screenBin = []
    logo = null
    lights = null
    halo = []
    solidFrame = null
  }

  /* ---- one picture */

  const camera = new Float32Array(16)
  const eye = new Float32Array(3)
  const pose: Pose = { yaw: 0, pitch: 0, roll: 0, dist: REST_DIST, shift: 1, x: 0, y: 0, scale: 1 }

  /** Clip space position of a point of the logo. */
  function project(x: number, y: number, z: number): [number, number] {
    const w = camera[3] * x + camera[7] * y + camera[11] * z + camera[15]
    return [
      (camera[0] * x + camera[4] * y + camera[8] * z + camera[12]) / w,
      (camera[1] * x + camera[5] * y + camera[9] * z + camera[13]) / w,
    ]
  }

  function bind(unit: number, picture: WebGLTexture | null): void {
    gl.activeTexture(gl.TEXTURE0 + unit)
    gl.bindTexture(gl.TEXTURE_2D, picture)
  }

  function drawSprites(amount: number): void {
    if (!solid || !amount) return
    gl.bindVertexArray(solid.sprites)
    gl.bindBuffer(gl.ARRAY_BUFFER, spriteStore)
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, sprites, 0, amount * 8)
    gl.useProgram(sprite.use)
    gl.enable(gl.BLEND)
    gl.blendFunc(gl.ONE, gl.ONE)
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, amount)
    gl.disable(gl.BLEND)
  }

  function draw(time: number): void {
    fit()
    if (!solid || !logo || !lights) return

    /* The camera comes round from the left while it steps back, then stands still. */
    const x = ramp(0, SETTLED, time)
    const settle = mix(x * x * (3 - 2 * x), 1 - Math.pow(1 - x, 3), 0.3)
    const leave = ramp(LEAVE, LANDED, time)
    const fly = leave * leave * leave * (leave * (leave * 6 - 15) + 10)
    const middle = Math.min((width * 0.52) / LOGO_W, (height * 0.46) / LOGO_H)
    pose.yaw = mix(-0.66, REST_YAW, settle)
    pose.pitch = mix(-0.045, REST_PITCH, smooth(0.1, 1, x))
    pose.roll = mix(-0.075, 0, settle)
    pose.dist = mix(760, REST_DIST, settle)
    pose.shift = smooth(0.35, 1, x)
    pose.scale = middle * mix(1.24, 1, settle)
    pose.x = width * mix(0.535, 0.5, settle)
    pose.y = height * mix(0.53, 0.575, settle)
    const heartX = pose.x / width
    const heartY = pose.y / height

    if (leave > 0) {
      const box = hooks.landing()
      if (box && box.width > 1) {
        const view = canvas.getBoundingClientRect()
        const unit = width / Math.max(1, view.width)
        pose.scale = Math.exp(mix(Math.log(pose.scale), Math.log(Math.min(box.width / LOGO_W, box.height / LOGO_H) * unit), fly))
        pose.x = mix(pose.x, (box.left + box.width / 2 - view.left) * unit, fly)
        pose.y = mix(pose.y, height - (box.top + box.height / 2 - view.top) * unit, fly)
      }
    }
    aim(pose, width, height, camera, eye)

    const dawn = smooth(0, 1.5, time)
    const aspect = width / height
    const open = 1 - smooth(LEAVE + 0.06, LANDED - 0.04, time)
    const rest = smooth(SETTLED - 0.5, SETTLED + 0.1, time)

    /* 1. the solid logo */
    gl.bindFramebuffer(gl.FRAMEBUFFER, solidFrame)
    gl.viewport(0, 0, logo.width, logo.height)
    gl.clearColor(0, 0, 0, 0)
    gl.clearStencil(0)
    gl.clearDepth(1)
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT | gl.STENCIL_BUFFER_BIT)
    const deep = mix(1.7, 1, smooth(0.2, 1, x))
    gl.useProgram(chrome.use)
    bind(0, reflections)
    bind(1, slopes)
    gl.uniform1i(chrome.at('uRamp'), 0)
    gl.uniform1i(chrome.at('uSlopes'), 1)
    gl.uniformMatrix4fv(chrome.at('uCamera'), false, camera)
    gl.uniform3fv(chrome.at('uEye'), eye)
    gl.uniform1f(chrome.at('uDeep'), deep)
    gl.uniform2f(chrome.at('uPillow'), mix(0.07, -0.006, rest), mix(0.08, 0.042, rest))
    gl.uniform1f(chrome.at('uFront'), mix(-430, 560, smooth(0.05, 1.2, time)))
    gl.uniform1f(chrome.at('uSweep'), mix(-420, 460, smooth(1.3, 2.15, time)))
    gl.uniform1f(chrome.at('uDusk'), 1 - rest * 0.85)
    gl.enable(gl.DEPTH_TEST)
    gl.depthFunc(gl.LEQUAL)
    gl.bindVertexArray(solid.all)
    gl.uniform1f(chrome.at('uFace'), 0)
    gl.drawElements(gl.TRIANGLES, count, gl.UNSIGNED_SHORT, 0)

    // Faces: every outline flips the pixels it goes round, what is left odd is ink.
    gl.disable(gl.DEPTH_TEST)
    gl.enable(gl.STENCIL_TEST)
    gl.colorMask(false, false, false, false)
    gl.stencilFunc(gl.ALWAYS, 0, 1)
    gl.stencilOp(gl.INVERT, gl.INVERT, gl.INVERT)
    gl.useProgram(mask.use)
    gl.uniformMatrix4fv(mask.at('uCamera'), false, camera)
    gl.uniform1f(mask.at('uFace'), 0)
    gl.uniform1f(mask.at('uDeep'), 1)
    gl.bindVertexArray(solid.faces)
    for (const [first, points] of loops) gl.drawArrays(gl.TRIANGLE_FAN, first, points)
    gl.colorMask(true, true, true, true)
    gl.stencilFunc(gl.EQUAL, 1, 1)
    gl.stencilOp(gl.KEEP, gl.KEEP, gl.KEEP)
    gl.enable(gl.DEPTH_TEST)
    gl.useProgram(chrome.use)
    gl.uniform1f(chrome.at('uFace'), 1)
    gl.bindVertexArray(solid.none)
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4)
    gl.disable(gl.STENCIL_TEST)
    gl.disable(gl.DEPTH_TEST)

    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, solidFrame)
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, logo.frame)
    gl.blitFramebuffer(0, 0, logo.width, logo.height, 0, 0, logo.width, logo.height, gl.COLOR_BUFFER_BIT, gl.NEAREST)
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, solidFrame)
    gl.invalidateFramebuffer(gl.READ_FRAMEBUFFER, [gl.COLOR_ATTACHMENT0, gl.DEPTH_STENCIL_ATTACHMENT])
    bind(0, logo.texture)
    gl.generateMipmap(gl.TEXTURE_2D)

    /* 2. the lights out of focus */
    if (open > 0) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, lights.frame)
      gl.viewport(0, 0, lights.width, lights.height)
      gl.clear(gl.COLOR_BUFFER_BIT)
      let n = 0
      for (const [px, py, size, slide, strength, ink] of DISCS) {
        const pulse = (0.86 + 0.14 * Math.sin(time * 1.4 + px * 31)) * dawn * strength
        sprites.set([
          (heartX + (px + (pose.yaw - REST_YAW) * slide) / aspect) * 2 - 1,
          (heartY + py + Math.sin(time * 0.6 + px * 9) * 0.006) * 2 - 1,
          (size * 2) / aspect, size * 2,
          DISC_INKS[ink][0] * pulse, DISC_INKS[ink][1] * pulse, DISC_INKS[ink][2] * pulse, 0.9,
        ], n++ * 8)
      }
      drawSprites(n)
    }

    /* 3. the glow of the highlights */
    gl.useProgram(glow.use)
    gl.uniform1i(glow.at('uFrom'), 0)
    gl.bindVertexArray(solid.none)
    for (let i = 0; i < halo.length; i++) {
      const from = i ? halo[i - 1] : logo
      gl.bindFramebuffer(gl.FRAMEBUFFER, halo[i].frame)
      gl.viewport(0, 0, halo[i].width, halo[i].height)
      bind(0, from.texture)
      gl.uniform2f(glow.at('uStep'), (i ? 1 : 2) / halo[i].width, (i ? 1 : 2) / halo[i].height)
      gl.uniform1f(glow.at('uMode'), i ? 1 : 0)
      gl.drawArrays(gl.TRIANGLES, 0, 3)
    }
    gl.enable(gl.BLEND)
    gl.blendFunc(gl.ONE, gl.ONE)
    gl.uniform1f(glow.at('uMode'), 2)
    for (let i = halo.length - 1; i > 0; i--) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, halo[i - 1].frame)
      gl.viewport(0, 0, halo[i - 1].width, halo[i - 1].height)
      bind(0, halo[i].texture)
      gl.uniform2f(glow.at('uStep'), 1 / halo[i].width, 1 / halo[i].height)
      gl.drawArrays(gl.TRIANGLES, 0, 3)
    }
    gl.disable(gl.BLEND)

    /* 4. everything together, on the page */
    gl.bindFramebuffer(gl.FRAMEBUFFER, null)
    gl.viewport(0, 0, width, height)
    gl.useProgram(final.use)
    bind(0, logo.texture)
    bind(1, lights.texture)
    bind(2, halo[0].texture)
    gl.uniform1i(final.at('uLogo'), 0)
    gl.uniform1i(final.at('uLights'), 1)
    gl.uniform1i(final.at('uGlow'), 2)
    gl.uniform2f(final.at('uHeart'), heartX, heartY)
    gl.uniform1f(final.at('uAspect'), aspect)
    gl.uniform1f(final.at('uTime'), time)
    gl.uniform1f(final.at('uDawn'), dawn)
    gl.uniform1f(final.at('uOpen'), open)
    gl.uniform1f(final.at('uShine'), mix(0.75, 0.12, fly))
    gl.bindVertexArray(solid.none)
    gl.drawArrays(gl.TRIANGLES, 0, 3)

    /* 5. three stars on the chrome, where the picture has them */
    let n = 0
    for (const [px, py, size, when] of STARS) {
      const since = time - when
      const flash = smooth(0, 0.1, since) * (0.34 + 0.66 * Math.exp(-Math.max(0, since - 0.1) * 4.2)) * (1 - smooth(0.4, 1, fly))
      if (flash <= 0.01) continue
      const [cx, cy] = project(px, py, 1)
      const reach = pose.scale * 120 * size * (0.7 + 0.5 * flash)
      sprites.set([cx, cy, (reach * 2) / width, (reach * 2) / height, flash, flash * 0.95, flash, -1], n++ * 8)
    }
    drawSprites(n)
  }

  /* ---- the loop */

  let shape: Solid | null = null
  let born = 0
  let last = 0
  let time = 0
  let running = false
  let landing = false
  let slow = 0

  function stop(): void {
    window.cancelAnimationFrame(loop)
    loop = 0
  }

  function give(up: () => void): void {
    stop()
    if (over) return
    over = true
    up()
  }

  function tick(now: number): void {
    loop = window.requestAnimationFrame(tick)
    if (!running) {
      born ||= now
      shape ??= buildSolid()
      // Shaders compile in the background: the page stays free in the meantime.
      if (parallel && !programs.every(p => gl.getProgramParameter(p, parallel.COMPLETION_STATUS_KHR))) {
        if (now - born > 1500) give(hooks.onFail)
        return
      }
      if (gl.isContextLost() || !programs.every(p => gl.getProgramParameter(p, gl.LINK_STATUS))) return give(hooks.onFail)
      build(shape)
      shape = null
      running = true
      last = now
      draw(0)
      hooks.onStart()
      return
    }
    const step = now - last
    last = now
    // A hitch slows the film down instead of cutting a piece out of it.
    time += Math.min(step, 40) / 1000
    slow = step > 24 ? slow + 1 : Math.max(0, slow - 0.5)
    if (slow > 6) {
      slow = 0
      if (detail > 0.5) detail *= 0.72
      else if (step > 90) return give(hooks.onFail)
    }
    if (!landing && time >= LEAVE) {
      landing = true
      hooks.onLanding()
    }
    draw(Math.min(time, LANDED))
    if (time >= LANDED) give(hooks.onEnd)
  }

  const lost = (event: Event): void => {
    event.preventDefault()
    give(hooks.onFail)
  }
  canvas.addEventListener('webglcontextlost', lost)
  loop = window.requestAnimationFrame(tick)

  let destroyed = false
  return {
    freeze() {
      over = true
      stop()
    },
    destroy() {
      if (destroyed) return
      destroyed = true
      over = true
      stop()
      canvas.removeEventListener('webglcontextlost', lost)
      dropScreen()
      for (const drop of bin) drop()
      bin.length = 0
      gl.getExtension('WEBGL_lose_context')?.loseContext()
    },
  }
}

/* --------------------------------------------------------------- outlines */

// The letters joined by the underline, and the holes in them, drawn from Yellowtail.
// For each outline a first point (3 + 3 digits, base 64), then steps (2 + 2 digits,
// offset by 2048), in 64ths of a logo pixel: control points of a closed cubic B-spline.
const OUTLINES = (
  '7u60FhY4WMY3WVX_WjXwWvXqX3XkXEXbXPXQXZXEXkWwXwWZY2WEY6VxY7ViY4VTY2VKX_VBXyV4XuUyXqUsXmUlXhUfXdUcXaUaXXUWXUUUXSURXPUPXNUNXKULXHUKXGUIXDUGXAUFX8UEX6UBX4' +
  'UBX1U9W_U8WyU9W-TzWcUWXxXuXbXfXBXfXMXeXKXeXMXdXMXdXNXcXNXcXNXeXMXdXLXfXLXfXKXgXJXhXHXfXJXqX3X-WnXyWoXwWlX_WjY1WcY1WZY2WXY3WXY2WWY2WYY1WbY0WfX-WkXwWuXu' +
  'WzXtW_XqX4XmXBXfXJXWXVXHXhW_XtWbY2W9Y7WGY5V_Y7VkY5VNY1V6XvUoXkUdXaUQXOUIXEUCX5U9WzU5WsU3WpU3WmU1WkU1WhU0WfU0WeT_WbT-WZT-WYT-WWTzWWT-WUTyWUTzWTTzWTTzWS' +
  'TyWSTyWRTzWRTyWRTyWRTzWQTyWQTyWRTyWQTzWQTyWQTyWQTyWQTyWQTyWQTyWPTyWQTyWPTyWPTyWPTyWPTyWPTyWOTyWPTyWOTyWPTyWOTxWOTyWOTyWOTyWOTxWOTyWOTyWNTyWOTxWOTyWOTy' +
  'WNTxWOTyWNTyWOTyWNTxWOTyWNTyWOTxWNTyWOTyWNTxWNTyWOTyWNTxWOTyWNTyWNTxWOTyWNTyWNTxWOTyWNTyWNTxWOTyWNTyWNTxWOTyWNTyWOTxWNTyWNTyWOTxWNTyWOTyWNTxWOTyWNTyWO' +
  'TyWOTxWNTyWOTyWOTxWNTyWOTyWOTyWOTxWNTyWOTyWOTyWOTxWOTyWOTyWOTyWPTyWOTyWOTxWOTyWPTyWPTyWOTyWPTyWOTyWPTyWPTyWPTyWPTyWPTyWPTyWPTxWPTyWPTyWPTyWPTyWPTyWPTy' +
  'WPTyWPTyWPTyWOTyWPTyWPTyWPTyWPTyWPTyWPTyWOTyWPTxWPTyWPTyWPTyWPTyWPTyWPTyWPTyWQTyWPTyWPTyWPTyWQTyWPTyWPTyWQTzWQTyWPTyWQTyWQTyWPTyWQTyWQTyWQTzWRTyWQTyWQ' +
  'TyWRTzWQTyWRTyWRTzWRTyWRTyWRTzWRTyWSTzWSTyWRTzWSTyWTTzWSTzWSTyWTTzWTTzWSTzWUTzWUTzWTTzWUTzWVTzWUT-WUTzWWTzWVTzWVU1WWTyWWT-WXT-WXT-WYTzWYU1WYT-WZT-WZT_' +
  'WZT-WbT_WaT-WaT_WbT_WbT_WbU0WcT_WcT_WcT_WdU0WcT-WeU4WbT-WeU0WeU0WeU0WeT-WfU5WcT_WgU0WeU0WfU0WfT_WgU5WeT_WgU0WfU1WgU0WgU0WgU1WgU0WgU1WhU0WgU0WgU1WgU0Wg' +
  'U1WgU0WgU0WgT-WgUBWeTJWkWqTWYIViXsV9Y0VGXuVGY0VEXsVHX_VEXyVEXzVEXzVFXzVEXzVEXzVFXzVFXyVEX-VFXzVFXzVFXzVGX-VFXzVGXzVGX-VGXzVGX-VHX-VHX-VHX-VHX-VIX-VHX_' +
  'VJX-VIX-VIX_VKX_VJX_VKX_VKX_VLX_VKX_VLY0VMY0VMX_VMY0VNY0VNY0VNY1VPY0VPY1VOY0VQY2VRY1VQY0VRY2VSY1VSY2VSY2VTY1VTY2VTY2VTY2VUY2VUY2VUY2VVY2VVY3VVY2VVY2VW' +
  'Y3VWY2VVY3VXY2VWY3VWY3VXY2VXY3VXY3VXY3VXY3VYY3VXY2VYY3VYY3VYY3VYY3VYY4VZY3VYY3VZY3VYY3VZY3VZY3VZY4VZY3VZY3VaY3VZY4VZY3VaY3VZY4VaY3VZY4VaY3VaY3VaY4VaY3' +
  'VZY4VaY3VaY3VaY4VbY3VaY4VaY3VaY4VaY3VaY4VaY3VbY4VaY3VaY4VaY3VbY4VaY3VaY4VbY3VaY4VaY3VaY3VbY4VaY4VaY3VbY4VbY3VaY4VbY3VbY4VbY4VbY3VbY4VcY4VbY4VcY3VbY4Vc' +
  'Y4VbY4VcY3VcY4VcY4VcY4VcY4VcY4VcY4VcY3VcY4VdY4VcY4VcY4VdY4VcY4VdY4VcY4VcY4VdY4VdY4VcY4VdY4VdY4VcY4VdY4VdY4VcY4VdY4VdY4VdY4VdY4VdY4VcY4VdY4VdY4VdY4VdY4' +
  'VdY4VdY4VdY4VdY4VdY4VcY4VdY4VdY4VdY4VdY4VdY4VdY4VdY4VcY4VdY4VdY4VdY4VdY4VcY4VdY4VdY4VcY4VdY4VcY3VdY4VcY4VcY4VdY4VcY4VcY4VcY4VcY3VbY4VcY4VbY4VcY3VbY4Vb' +
  'Y4VcY3VbY4VbY4VcY4VbY3VcY4VbY4VcY4VbY3VcY4VbY4VcY3VbY4VbY4VbY3VaY4VaY3VaY3VZY3VYY2VXY1VWY2VTY2VSY0VPY0VNX_VKX-VIXzVBXpV0XyUuW5TbUyUMU6UyUBU-UBV4U4VCTz' +
  'VRU2VXTzVZTyVaTzVZTzVXT-VUU0VPU1VJU4VCU5VAU6V8U7V5U9V2UAV0UCUyUDUwUGUsUJUpUKUlUQUfUTUaUXUXUaUVUcUSUeURUeUPUkUPUMUUW4TxU2UnUZUZUPUdUYUdU3UaUVXvVSX_VDXy' +
  'VFX-VFXzVGXzVFX-VIXwVGX_VHXzVGX-VIXzVHY4VRXiVJY4VMXzVNY1VOY0VRY0VZY6UCXITtWDU0WSTqWhUJUaW7TmWBTyWPTyWWTzWjU1WjU2WmU2WmU3WnU3WoU4WoU3WpU3WpU4WpU4WpU4Wq' +
  'U3WpU4WqU4WqU4WqU5WqU4WrU4WqU4WrU4WqU5WrU4WqU5WrU4WrU4WrU5WrU4WrU5WrU4WsU5WrU5WsU5WsU5WsU5WtU5WtU6WuU5WvU7WvU6XFUIXRUVY5VDXtWqY6WvWOYCV8X-VGXyVBXyVCXy' +
  'VAXxVBXxVBXyVAXxVAXxVAXxVAXxVAXxVAXxVBXxVAXzVBXsV6YGYEXAXzV3X-VMXxV8XtV5XsU-XpUxXoUsXgUuXlUnXhUlXgUjXdUhXbUdXZUcXXUYXTUXXSUUXOUQXLUOXIULXDUIX8UHX3UCWy' +
  'U7WkU3WUTyW4TvVUTyUiUKUFUsU3VCT_VUU4VkTzVtTuVyTzW3TvW9TwWFT_WITzWNTyWTT_WYT_WeU1WiU3WnU3WpU7WrU5WvUBWvU9WxU9W-U9W_UBX1U9X3UJX0UBX9UKX6UJXDUPXFUQXPUSXP' +
  'UUXTUaXVUdXcUpXkUxXmVsYSYtWXU-YAU3WwU7WsT-WkTxVlU7UyUkUKVLT_VxTuWcT-WuU6X6UDXCUIXLUNXQUSXUUWXYUaXbUdXeUhXgUkXjUnXlUqXnUtXoUvXqUyXqU-XtV0XsV2XuV3XvV5Xv' +
  'V7XxV9XyVCXzVEX-VIX-VLY1VNY1VTY2VVY4VbY4VdY5VgY5VkY6VnY6VsY6VxY6W2Y6W8.2Fq2cVVsY6W0Y7WJY5WyXzXzX5Y9VfXqUwXeUiXUUTXIURXEUJX9UFX7UDXBUIWqTyYEVCWGYiWdXxV' +
  'XY6V2XtUxXqUrXmUmXiUiXfUfXdUYXWUQXOUIXDU8W-U0WfTwWITwVoT-VPUEUqUwUAVLU1VdTxVsTwW5TwWHTvWcU3WMTfTLVRV4YCV3XoU-XtU_XsUyXqUwXpUuXnUrXmUoXjUkXhUgXdUaXZUUX' +
  'SUNXLUCX3U0WlTuW8TzVPULUkUbURVHU0VnTwVwTwW8TwWBTwWGTwWOTyWUTyWWU2WZTzWaT_WbT-WgU1WhT_WgU6WhT_WhU1WgU0WgU0WgU0WhU1WkU2WoU3WtU6X4U6Y6VGY2X9WuXpVAY7VVY0V' +
  'OY0VNY1VOY0VOY1VPY0VPY1VQY1VQY2VSX-VRY2VUY2VUY2VWY3VZY4VcX_VjY7VtY5WoYAYIWTXrUqXXUaXOUQXIULXFUJXBUJXBUFX8UFX8UEX6UEX6UDX5UCX5UCX4UDX4UAW_UHX2U9X1UBW-U' +
  '9WyU7WvU6WjU1WZT_WiU0WlU2WtU6WvU4XcUcXuV0XtVFYaViVZYbVPXvVPY2VMX_VLY0VLX_VLY0VLX_VMY1VMXxVVXyVWY4VXY2VYY4VaY3VcX-VeY6VhY4.54n14VVJX_VIX_VGXzVEXzVDXzVB' +
  'XxVAXxV9XxV8XxV8XwV7XwV6XwV6XvV5XvV5XvV4XuV4XuV3XvV3XuV2XtV2XuV2XtV1XtV0XtV0XsV0XsU_XsU_XsU-XrUzXrUyXrV0XqUkXpWOYBVsY5WAY0WIY7WrXxXVXZXpX6XzWgY9W9Y2Vk' +
  'Y0VKXoV0XiUkXYUaXTUVXNUNXDUOX9UDXAUFXGUPX5TtYDWDW3YXWcX-VbY6UrXoUwXoUnXjUiXfUcXaUVXTUPXNUKXGUFXAUCX4U7WxU3WoT_WdTyWRTvWATwVpT_VMUEUsUXUWUrUGV7U5VMU0Va' +
  'TyVgTyVlTwVqTwVuTwVzTvW0TwW4TvW7TwW9TwWDTwWFTwWITwWKTxWMTxWNTyWQTyWQTyWSTyWVTzWVTzWXT-WZT-WbT-WdT_WfU0WhU1WjU1WlU2WoU3WqU4WtU5WtU5WvU6WwU6WwU7WzU8WzU8' +
  'X0UAX2UAX2UBX8UEX8UFXBUGXHULXLUNXRUTXXUZXhUkXsU-Y5VWY7W6Y1WgXgXOWsX-WIY6VtY6ViY6VbY1VWY3VTY2VPY1VOY0.42g1kcWzYLYTVPWZTrX9U8Y8VVY4VbYBWnW2YTUoXkVMY1VJX' +
  '_VLX_VOY1VRY1VTY2VVY2VWY4VYY0VYY5VcY3VfY5VjY4VnY3VtY5V-Y3W6Y1WZY4X1XvX-X3Y9VWXpU_XeUfXRUVXNUQXGUNXAUFX7UDXAUGWqU2Y5UkWUYjWZXwVjY7V2XwUzXqUrXmUlXiUjXgU' +
  'fXdUZXXURXQUJXGUAX0T_WgTwWHTvVvT_VIUOUeUgUOV2U7VWTzVmTwVvTwWnTwUcTwTuXIVNY3UvXoUyXqUrXnUoXkUkXfUgXeUbXaUYXWUTXSUQXMUIXEUAX1T-WdTvWBTwVlU3VAUKUlUeUSU_U' +
  '8VLU0VcTyVmTxVxTvW5TvWFTwWOTyWWTyWcT_WiU1WoU3WvU6W_U8X4UCX7UEXBUGXEUIXHUKXKUNXOURXRUSXVUWXZUbXdUfXiUlXnUtXsU_XxV9Y0VLY3VZY7VoY5WF.34Y2V3UmXhUlXhUiXfUg' +
  'XcUeXbUcXaUYXWUWXTURXPUMXIUFX9U6WvTxWOTxVXUAUwUuUBVOU0VlTwW3TxWBTwWHTyWMTyWOTyWTTyWSU2WVTyWXT_WYT-WaT_WeU0WcT_WtU8WATcTRVmUpXoUPXwU4UIVYU3XUUGX1UDXAUF' +
  'XAUHXDUIXGULXJUMXQUTXWUYXiUlY4VSY8WaXRXdVbYDVeY2VXY2VVY2VTY2VSY1VSY1VSY1VSY1VTY2VSY1VTY1VTY2VSY1VTY2VUY1VWY2VYY3VcY4VjY2VqY2X5Y6YMVfXaUbXSUUXMUQXJUNXI' +
  'UMXFUKXFUJXDUJXCUHX9UGX8UFX6UDX2UBX1UBWyU8WxU8WvU6WsU5WqU5WnU3WlU2WhU3WfU1WaT_WSU2W5TuVMT_UrUTUeU8XCU0XQUVX_VDY6VhY6WcXIXnWjX-WNY4VxY7VkY5VbY3VVY2VQY1' +
  'VNX_VJX_VHXzVDXzVCXxV8XwV7XvV4XuV2XtV1XsU-XrUzXqUxXpUuXoUtXmUqXl.5xg25TTzWVTzWRTxWMTwWETwW7TwV_TwVqTyVeT_VPU5V7UHUuUNUYVoTpWaTzVXTxXfUSX5UCXiUsY3UfXbX' +
  'LVRYKX4XvXdXQY0WiY6WFY7VzY2VmY5VfY3VYY2VQXyVLXzVCXvV6XsV0XoUvXkUoXfUjXbUdXXUZXSUUXNUQXKUNXDUIX7UEWwU6WeU2WCTvVYTvUZURUEUvU5V9U2VKT-VaTzVnTwVuTyW5TvW8T' +
  'xWFTxWITyWOTyWQTzWTTxWWUAWXT-WfUFW-TxXGUvTVTZW6VQYJVGXvVIX_VJX-VJY0VLXyVKY0VLX_VMX_VLY0VNX-VOX_VDY1WNY1UZXgVaY6VMX_VPY1VPY0VQY2VNXzVjYGT_W_TwWHTxVYUPU' +
  'WVgTrW8U0WWTyWXT-WaT-WdU0WeU0WfU1WgU0WhU1WiU0WhU1WjU2WjU1WkU2WjU1WkU2WkU2WlU2WlU2WlU2WlU2WlU3WmU2WlU3WmU2WmU3WmU2WmU3WmU2WnU3WnU3WoU3WnU3WoU4WpU3WpU4W' +
  'rU5WrU4WvU7WtU4XTUTXxV6X-VQY6V9XyX0UnYHVSXwVGY0VIX-VHXzVHX-VGX-VGXzVHX-VGXzVGX-VGXzVGX-VIX_VEXtVMYMYPWqXoUgXsV5XrUxXiU-XrUtXiUwXmUqXkUpXjUnXiUnXgUjXfU' +
  'iXdUgXbUdXZUcXXUYXTUYXRUTXQUSXLUOXIUMXBUGX2UCWrU8WdT-WCTwVgTwVAU4UbURUEUvU0VJTyVeTvVuTwW3TwWATyWHTxWNTzWQTzWUT-WYT_WdU2WgU2WkU3WpU7WqU9WwU8W-UBX2UEX3U' +
  'EX8UIXCUIXFUOXGUMXKUQXNURXQUZXQUZXZUjXeUtXkV0Y6XaXoVnXwTmWpU1WUTtVwU8UuUvUFVZTwW5TvWWTzWrU5X3UBXDUIXLUOXPURXUUXXYUZXbUdXeUhXgUlXkUnXlUsXoUuXpUxXrU-XsV' +
  '1XuV4XwV6XwV9XzVDXzVGX_VJY0VOY1VRY2VVY3VaY4VdY5VgY5VkY6VoY6VsY6VyY6W2Y7W8Y5WIY3WRY1WeXyWpXsX1XjXFXXXSXIXhX0XtWkX-WTY4WDY6VvY6VdY4VRY1VEXzV3XuUyXqUrXlU' +
  'mXiUhXfUeXbUZXXUZXXUVXSUSXRUQXMUNXLUMXHUJXFUFXAULXBTsWuW8YfYPW5Y2VoY7W3Y6W8Y5WJY3WTY1WdXyWqXtW-XlXCXXXVXEXjWwXwWcY1WLY5VyY7VhY5VRY1VEXzV4XvUzXqUtXmUlX' +
  'iUhXeUbXZUYXVUSXRUQXNUMXJUKXFUHXCUEX7UBX3UAW_U6WvU5WrU2WmU1Wg.1Ei2onUUXRUSXQURXOUPXMUNXJULXIUJXEUIXDUHXBUFX9UEX6UDX5UBX2UAW_U8WzU7WxU6WsU4WqU3WnU2WlU1' +
  'WgT_WdU0WZTzWWTzWSTyWPTyWLTxWGTxW7TrVsUQUcTzVEVUTqVjTzVwTwWMTxWTTzWZT-WcU0WfU0WgU1WiU1WjU1WkU2WlU3WmU2WmU3WnU3WoU3WnU4WpU4WpU3WpU4WpU4WpU4WqU4WpU5WqU4' +
  'WqU4WqU4WqU5WrU4WrU5WqU4WsU5WrU5WrU5WsU5WsU5WtU6WtU6WsU5WxU9WfTsY3VDX-VLX-VTYCVEXcXSUhY7VJXuV8XxVEXwVCXyVEXyVDXzVFXxVEXzVEXyVEXzVFXyVEXzVEXzVFXzVFXyVE' +
  'XzVFXzVFXzVFXzVEXyVFXzVFXzVFXzVFXzVFXzVFXzVGXzVFXzVGXzVFXzVGXzVGX-VGXzVHX-VHXzVJX_VFXxVhYJYCX0Y4VjY4VjY2VcY2VWY1VOXzVIXuVFX-V8XnVAXwV3XrV0XsV2XhUxXqUv' +
  'XlUsXkUpXiUnXgUjXdUhXcUfXbUcXWUdXRUeXWUWXSUVXSUTXOUSXOUPXIURXKULXFUMXEUIXBUHX9UEX1UIX2UAW-U9WxU7WtU6WoU3WiU1WdU0WUT-WMTxWCTwW1TwVnTwVcTzVNU0VBU5UzUBUo' +
  'UJUdUSUSUbUNUkUEUuUBV0U6V6U2VIT_VRTzVZTxVgTzVpTvVwTwW1TxW7TwWCTwWHT_WLTxWQT_WUT-WZU2WcU1WiU5WmU6WqU7WwU9W_UDX3UDX7ULX7UFXBUKXEULXIUQXMUUXUUlXYUnXiUoXy' +
  'X9XyW8XqU6XNUTXLU5WxTvWBTtVgUXUSVRTxW3TwWbT-WsU5X0UAXAUGXIULXNUQXTUVXXUaXbUeXfUjXjUoXmUsXpUwXqU-XtV1XuV4XvV7XyVBXyVDX-VIX_VLY0VOY1VRY2VVY3VXY3VbY4VdY4' +
  'VhY5VjY6VmY5VqY6VuY6VyY6W1Y7W5Y5WAY6WGY4WMY3WTY2WZX_WhXzWoXvWwXrX1XnX9XgXHXaXQXSXYXHXiX7XnWyXuWoXzWbY1WTY3WKY5WDY6W5Y6V-Y6VtY6VlY5VgY4VaY3VUY3VRY0VLY0' +
  'VHXzVCXyV8XwV4XuV0XsUyXpUvXoUsXmUqXlUmXiUlXgUiXfUfXcUeXbUcXZUZXXUYXW.3-q1ogU5WsUBW_UFX7ULXFUQXLUVXRUZXWUeXaUiXdUmXgUpXjUtXlUxXoV0XrV5XtV9XvVDXyVIXwVLX' +
  '_VPX_VSY0VaY3ViX-WFY5WrX_X_X3Y4VEXXUcXSUYXMUTXMUPXIUPXJUNXHUMXGUMXFULXFULXCUJXAUHX8UFW_UBWwU8WwU7WsUDWvU6WvU7WtU7WuU8WuU6WqUAX6TxUQUOTrWo.4-H0rZUKXTUm' +
  'XgUsXqU_XmU_XuV2XtV6XpV4XxV6XvV6XxV8XwV7XxV9XxV9XyVBXyVBXyVCX-VFXwVFX_VHX_VKY0VNY1VQY1VUY3VXY3VZY4VcY5VeY5VhY6VhY6VqY5VMY7XSY7Y6UhWkT_X2UCWyU8WyU7WyU7' +
  'WxU6WwU6WwU5WuU7WvU5WuU5WtU6WuU4WtU5WtU4WtU4WsU5WsU4WrU4WrU2WoU8WpU2WoU2WmU2WkU2WiU1WgT_WcU0WWTzWMTwW6TvVATu'
)
