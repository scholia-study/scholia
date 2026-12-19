const SHARED_VERTEX = `
attribute vec3 aMapPosition;
attribute vec3 aColor;
attribute float aAlpha;
attribute float aDelay;
// 1 for what is on its way out of the graph, which uLeave fades away.
attribute float aLeave;
// 1 for an external source or a link it makes, which only shows when lit.
attribute float aSatellite;
uniform float uLeave;
// 0 for what the selection leaves out, 1 for what it touches, 2 for itself.
attribute float aMark;
uniform float uGrow;
// 0 for the standing tree, 1 for the flat map.
uniform float uMap;
uniform float uDim;
uniform float uLift;
uniform float uTime;
uniform float uPixelRatio;
uniform vec2 uViewport;
varying vec3 vColor;
varying float vAlpha;
varying float vLit;

vec3 place() {
    return mix(position, aMapPosition, uMap);
}
float unlit() {
    return aSatellite * (1.0 - min(aMark, 1.0) * uDim);
}
float grown() {
    return aDelay < 0.0 ? 1.0 : smoothstep(0.0, 0.15, uGrow - aDelay);
}
void shade(float faded) {
    vLit = min(aMark, 1.0) * uDim;
    vColor = mix(aColor, vec3(1.0), uLift);
    vAlpha = mix(aAlpha, mix(aAlpha * faded, 1.0, min(aMark, 1.0)), uDim)
        * (1.0 - aLeave * uLeave);
}
float pixelsPerUnit(float w) {
    return projectionMatrix[1][1] * uViewport.y * 0.5 / w;
}
`;

export const STAR_VERTEX = `${SHARED_VERTEX}
attribute float aRadius;
attribute float aRays;
varying float vPixel;
varying float vRays;
varying float vFocus;
varying float vTwinkle;
void main() {
    gl_Position = projectionMatrix * modelViewMatrix * vec4(place(), 1.0);
    shade(0.08);
    vFocus = max(aMark - 1.0, 0.0) * uDim;
    vRays = aRays;
    vTwinkle = 0.5 + 0.5 * sin(uTime * 1.6 + dot(position, vec3(7.0, 11.0, 5.0)));
    float size = 2.0 * aRadius * (1.0 + 0.2 * vFocus)
        * (1.0 - 0.5 * unlit())
        * pixelsPerUnit(gl_Position.w) * grown();
    gl_PointSize = size;
    vPixel = 2.0 / max(size, 1.0);
}`;

// A compass star: long rays with short ones between, each split down the
// middle into a lit and a shaded face, around a glowing centre. Coordinates
// run from -1 to 1, with the long rays reaching the edge.
export const STAR_FRAGMENT = `
varying vec3 vColor;
varying float vAlpha;
varying float vLit;
varying float vPixel;
varying float vRays;
varying float vFocus;
varying float vTwinkle;

// x: coverage, y: which face, from 0 shaded to 1 lit.
vec2 rays(vec2 p, float turn, float len, float base) {
    float sector = 6.2831853 / vRays;
    float angle = atan(p.x, -p.y) + turn * sector;
    angle = mod(angle + sector * 0.5, sector) - sector * 0.5;
    vec2 q = length(p) * vec2(cos(angle), sin(angle));
    float along = q.x / len;
    if (along >= 1.0) return vec2(0.0);
    float halfWidth = base * (1.0 - along) * (1.0 - along);
    float cover = 1.0 - smoothstep(-vPixel, vPixel, abs(q.y) - halfWidth);
    cover *= 1.0 - smoothstep(0.75, 1.0, along);
    return vec2(cover, smoothstep(-vPixel, vPixel, q.y));
}
vec3 facet(float face) {
    return mix(vColor * 0.72, mix(vColor, vec3(1.0), 0.32), face);
}
void main() {
    vec2 p = gl_PointCoord * 2.0 - 1.0;
    float r = length(p);
    float slim = sqrt(4.0 / vRays);
    vec2 longRays = rays(p, 0.0, 1.0, 0.2 * slim);
    vec2 shortRays = rays(p, 0.5, 0.5 + 0.1 * vTwinkle, 0.2 * slim);

    float halo = (0.1 + 0.25 * vLit) * pow(1.0 - min(r / 0.9, 1.0), 2.0);
    vec3 color = vColor;
    float alpha = halo;
    color = mix(color, facet(shortRays.y), shortRays.x);
    alpha = max(alpha, shortRays.x);
    color = mix(color, facet(longRays.y), longRays.x);
    alpha = max(alpha, longRays.x);

    float ring = 1.0 - smoothstep(vPixel, 2.0 * vPixel, abs(r - 0.68));
    color = mix(color, vColor, ring * vFocus * (1.0 - longRays.x));
    alpha = max(alpha, ring * vFocus);

    float core = 1.0 - smoothstep(0.02, 0.16, r);
    color = mix(color, vec3(1.0), core * 0.9);
    gl_FragColor = vec4(color, alpha * vAlpha);
}`;

// Widens the line in screen space. One extra pixel each side leaves room for
// a soft edge, and a floor keeps single references visible when zoomed out.
// A selected line gains a glow, for which the ribbon reaches further out.
export const RIBBON_VERTEX = `${SHARED_VERTEX}
attribute vec3 aTangent;
attribute vec3 aMapTangent;
attribute float aSide;
attribute float aWidth;
attribute float aAlong;
varying float vOffset;
varying float vHalfWidth;
varying float vReach;
varying float vGrown;
varying float vAlong;
void main() {
    mat4 toClip = projectionMatrix * modelViewMatrix;
    vec3 placed = place();
    vec3 tangent = mix(aTangent, aMapTangent, uMap);
    vec4 here = toClip * vec4(placed, 1.0);
    vec4 ahead = toClip * vec4(placed + tangent * 0.01, 1.0);
    vec2 direction = (ahead.xy / ahead.w - here.xy / here.w) * uViewport;
    float len = length(direction);
    direction = len > 1e-5 ? direction / len : vec2(0.0, 1.0);

    shade(0.04);
    vAlpha *= 1.0 - unlit();
    float fine = 1.0 - 0.6 * aSatellite;
    float width = max(1.25 * uPixelRatio * fine, aWidth * pixelsPerUnit(here.w));
    vHalfWidth = width * 0.5 + vLit * fine * (0.15 * width + 0.6 * uPixelRatio);
    vReach = vHalfWidth + 1.0 + vLit * fine * (7.0 * uPixelRatio + width);
    vOffset = aSide * vReach;
    vec2 normal = vec2(-direction.y, direction.x);
    here.xy += normal * vOffset * 2.0 / uViewport * here.w;
    gl_Position = here;
    vGrown = grown();
    vAlong = aAlong;
}`;

// Soft pulses of light run along a selected line from the cited work to the citing one.
export const RIBBON_FRAGMENT = `
uniform float uTime;
varying vec3 vColor;
varying float vAlpha;
varying float vLit;
varying float vOffset;
varying float vHalfWidth;
varying float vReach;
varying float vGrown;
varying float vAlong;
void main() {
    float d = abs(vOffset);
    float line = clamp(vHalfWidth + 0.5 - d, 0.0, 1.0);
    float pulse = pow(0.5 + 0.5 * cos(6.2831853 * (vAlong * 0.5 - uTime * 0.22)), 6.0);

    float fall = 1.0 - clamp((d - vHalfWidth) / max(vReach - vHalfWidth, 1.0), 0.0, 1.0);
    float glow = vLit * (0.3 + 0.22 * pulse) * fall * fall;
    float heart = vLit * (0.45 + 0.4 * pulse)
        * (1.0 - smoothstep(0.0, 0.75, d / vHalfWidth));

    vec3 color = mix(vColor, vec3(1.0), heart);
    gl_FragColor = vec4(color, max(line, glow) * vAlpha * vGrown);
}`;
