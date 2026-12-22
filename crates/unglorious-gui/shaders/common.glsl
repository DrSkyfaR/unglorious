// Shared helpers: rounded boxes, light and fine grain.
float box(vec2 p, vec2 centre, vec2 halfSize, float r) {
    vec2 q = abs(p - centre) - halfSize + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}
float hash(vec2 p) {
    vec3 q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
// One lamp above the desk, a little to the left and behind the board.
const vec3 LAMP = vec3(-0.32, -0.62, 0.72);
