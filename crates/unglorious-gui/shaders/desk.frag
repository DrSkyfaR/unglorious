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
    vec4 shellRect;  // x, y, width, height of the case
    vec4 keys;       // the same for the field of keys
    float unit;
    float spillGain;
    float depth;     // strength of the board's shadow
    float margin;    // border of the light texture around the keys
};
layout(binding = 1) uniform sampler2D light;
void main() {
    vec2 p = qt_TexCoord0 * size;
    // Woven desk mat.
    vec2 w = p * 0.5;
    float over = step(0.5, fract((floor(w.x) + floor(w.y)) * 0.5));
    vec2 f = fract(w) - 0.5;
    float thread = 1.0 - 1.6 * (over > 0.5 ? f.x * f.x : f.y * f.y);
    float weave = mix(0.93, 1.04, thread) + (hash(floor(w)) - 0.5) * 0.045 + (noise(p * 0.006) - 0.5) * 0.015;
    vec2 v = (qt_TexCoord0 - vec2(0.42, 0.38)) * vec2(1.0, 0.8);
    vec3 colour = base.rgb * weave * (1.10 - 0.42 * dot(v, v) * 2.0);

    vec2 mid = shellRect.xy + shellRect.zw * 0.5;
    float contact = box(p, mid + vec2(0.0, unit * 0.06), shellRect.zw * 0.5, unit * 0.3);
    float thrown = box(p, mid + vec2(unit * 0.10, unit * 0.30), shellRect.zw * 0.5 - unit * 0.1, unit * 0.5);
    colour *= 1.0 - depth * 0.55 * exp(-max(contact, 0.0) / (unit * 0.08));
    colour *= 1.0 - depth * 0.55 * exp(-pow(max(thrown, 0.0) / (unit * 0.55), 1.3));

    vec2 uv = (p - keys.xy + margin - vec2(0.0, unit * 0.2)) / (keys.zw + 2.0 * margin);
    vec4 l = texture(light, clamp(uv, 0.0, 1.0));
    colour += l.rgb * spillGain * mix(0.7, 1.2, thread) * (0.35 + base.rgb * 1.4);
    fragColor = vec4(colour, 1.0) * qt_Opacity;
}
