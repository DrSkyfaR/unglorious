// Shape of a cap. Used for its surface and for the light on it.

// Outline at height t: 0 at the switch, 1 at the top face.
float outline(vec2 p, float t, float unit, float notch, vec2 size) {
    float side = unit * mix(0.035, 0.125, t);
    float top = unit * mix(0.035, 0.07, t);
    float bottom = unit * mix(0.035, 0.19, t);
    float r = unit * mix(0.075, 0.13, t);
    vec2 a = vec2(side, top), b = vec2(size.x - side, size.y - bottom);
    if (notch <= 0.0) return box(p, (a + b) * 0.5, (b - a) * 0.5, r);
    float upper = box(p, vec2(a.x + b.x, a.y + unit - bottom) * 0.5, vec2(b.x - a.x, unit - bottom - a.y) * 0.5, r);
    vec2 c = vec2(a.x + notch, a.y);
    return min(upper, box(p, (c + b) * 0.5, (b - c) * 0.5, r));
}

vec2 outward(vec2 p, float t, float unit, float notch, vec2 size) {
    vec2 e = vec2(0.75, 0.0);
    vec2 away = vec2(outline(p + e.xy, t, unit, notch, size) - outline(p - e.xy, t, unit, notch, size),
                     outline(p + e.yx, t, unit, notch, size) - outline(p - e.yx, t, unit, notch, size));
    return away / max(length(away), 0.001);
}
