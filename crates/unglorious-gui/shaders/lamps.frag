#version 440
#extension GL_GOOGLE_include_directive : enable
#include "effects.glsl"
// One pixel for each lamp of the keyboard, so that everything else can look it up.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float kind;       // number of the effect
    float turns;
    float many;
    float brightness; // 0 to 1
    float painted;    // 0 hides the colours of single keys
    float paintLevel;
    vec4 colour;
};
// Row 1: position. Row 2: own colour. Row 3: whether that one breathes.
layout(binding = 1) uniform sampler2D facts;
void main() {
    float u = qt_TexCoord0.x;
    vec4 own = texture(facts, vec2(u, 0.5));
    if (own.a > 0.5 && painted > 0.5) {
        float breath = texture(facts, vec2(u, 5.0 / 6.0)).r > 0.5 ? 0.12 + 0.88 * wave(turns) : 1.0;
        float level = paintLevel * breath;
        fragColor = vec4(own.rgb * level, level);
        return;
    }
    vec4 place = texture(facts, vec2(u, 1.0 / 6.0));
    if (place.a < 0.5) { fragColor = vec4(0.0); return; }
    fragColor = lampColour(int(kind + 0.5), place.rg * vec2(17.0, 7.0), turns, colour.rgb, many > 0.5) * brightness;
}
