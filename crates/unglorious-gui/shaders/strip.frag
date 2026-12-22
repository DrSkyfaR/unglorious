#version 440
#extension GL_GOOGLE_include_directive : enable
#include "common.glsl"
#include "effects.glsl"
// A slice of the board in one effect, for the list of effects.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float kind;
    float many;
    vec2 size;
    vec4 colour;
    vec4 dark;
    float rim; // darker edge, so that white shows on a light list
};
const float CELLS = 9.0;
void main() {
    float cell = min(floor(qt_TexCoord0.x * CELLS), CELLS - 1.0);
    float pitch = (size.x + 2.0) / CELLS;
    vec2 p = qt_TexCoord0 * size - vec2(cell * pitch, 0.0);
    vec2 halfSize = vec2(pitch - 2.0, size.y) * 0.5;
    float px = max(fwidth(qt_TexCoord0.y) * size.y, 0.01);
    float edge = box(p, halfSize, halfSize, 2.0);
    float cover = clamp(0.5 - edge / px, 0.0, 1.0);
    float inner = clamp(edge + 1.5, 0.0, 1.0);
    vec4 lamp = lampColour(int(kind + 0.5), vec2(cell * 1.9, 2.6), 0.62, colour.rgb, many > 0.5);
    fragColor = vec4((dark.rgb * (1.0 - lamp.a) + lamp.rgb) * (1.0 - rim * inner), 1.0) * cover * qt_Opacity;
}
