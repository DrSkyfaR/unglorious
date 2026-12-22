#version 440
#extension GL_GOOGLE_include_directive : enable
#include "common.glsl"
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    vec2 size;
    vec4 base;
    float sheen;
};
void main() {
    vec2 q = (qt_TexCoord0 - 0.5) * 2.0;
    float r = length(q), px = 2.0 / size.x, a = atan(q.y, q.x);
    vec2 dir = q / max(r, 0.001);
    float disc = 1.0 - smoothstep(0.86 - px, 0.86 + px, r);
    // Soft shadow towards the lower right.
    float shadow = 0.6 * (1.0 - smoothstep(0.72, 1.0, length(q - vec2(0.05, 0.10))));

    float top = 1.0 - smoothstep(0.66 - px, 0.66 + px, r);
    float knurl = 0.5 + 0.5 * cos(a * 72.0);
    vec3 lamp = normalize(LAMP);
    vec3 wallN = normalize(vec3(dir * 1.2 + vec2(-dir.y, dir.x) * (knurl - 0.5) * 0.9, 0.55));
    vec3 colour = base.rgb * (0.25 + 1.0 * max(dot(wallN, lamp), 0.0)) * mix(0.62, 1.0, knurl);

    // Turned face: fine rings and the crossed reflections they give.
    float rings = 0.5 + 0.5 * sin(r * size.x * 1.6) + hash(vec2(floor(r * size.x * 1.3), 3.0)) * 0.6;
    float cross = pow(abs(cos(a - 2.2)), 9.0) + 0.45 * pow(abs(cos(a - 0.75)), 14.0);
    vec3 face = base.rgb * (0.72 + 0.10 * rings) + sheen * (0.05 + 0.30 * cross) * (0.55 + 0.45 * smoothstep(0.0, 0.5, r));
    colour = mix(colour, face, top);
    colour += sheen * 0.5 * exp(-pow((r - 0.66) / 0.022, 2.0)) * max(dot(-dir, normalize(vec2(0.32, 0.62))) , 0.0);
    float alpha = max(disc, shadow);
    fragColor = vec4(colour * disc, alpha) * qt_Opacity;
}
