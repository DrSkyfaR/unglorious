#version 440
// Puts the caps together: surface, legends and the light of the lamps. Only this
// one runs for each frame of an animation.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float tint;      // how much a legend takes the colour of its lamp
    vec2 glowStep;   // one pixel of `lit`
    vec4 field;      // place of the keys in `lit`: x, y, width, height
};
layout(binding = 1) uniform sampler2D surface;
layout(binding = 2) uniform sampler2D mask;
layout(binding = 3) uniform sampler2D legends;
layout(binding = 4) uniform sampler2D lamps;
layout(binding = 5) uniform sampler2D lit;
layout(binding = 6) uniform sampler2D near;
float luminance(vec3 c) {
    c = clamp(c, 0.0, 1.0);
    vec3 linear = mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.03928, c));
    return dot(linear, vec3(0.2126, 0.7152, 0.0722));
}
// Legends stay readable: they take only as much of the light as leaves them a
// contrast of 4.5 on the cap. Blue is so dark that it would take too much.
float allowed(vec3 mark, vec4 lamp, vec3 cap) {
    float least = 4.7 * (luminance(cap) + 0.05) - 0.05;
    float low = 0.0, high = tint;
    if (luminance(mark * (1.0 - lamp.a * high) + lamp.rgb * high) >= least) return high;
    for (int i = 0; i < 5; ++i) {
        float middle = (low + high) * 0.5;
        if (luminance(mark * (1.0 - lamp.a * middle) + lamp.rgb * middle) >= least) low = middle; else high = middle;
    }
    return low;
}
void main() {
    vec2 uv = qt_TexCoord0;
    // Light between the caps.
    vec2 at = field.xy + uv * field.zw;
    vec4 glow = texture(lit, at) * 0.25;
    glow += 0.125 * (texture(lit, at + vec2(glowStep.x, 0.0)) + texture(lit, at - vec2(glowStep.x, 0.0))
                   + texture(lit, at + vec2(0.0, glowStep.y)) + texture(lit, at - vec2(0.0, glowStep.y)));
    glow += 0.0625 * (texture(lit, at + glowStep) + texture(lit, at - glowStep)
                    + texture(lit, at + glowStep * vec2(1.0, -1.0)) + texture(lit, at + glowStep * vec2(-1.0, 1.0)));

    vec4 cap = texture(surface, uv);
    vec4 facts = texture(mask, uv);
    float number = floor(facts.g * 255.0 + 0.5);
    vec4 lamp = facts.a > 0.5 ? texture(lamps, vec2((number + 0.5) / 128.0, 0.5)) : vec4(0.0);
    glow = (facts.a > 0.5 ? lamp : min(glow * 1.6, 1.0)) * texture(near, uv).a;
    vec3 colour = cap.rgb + lamp.rgb * facts.r;

    vec4 mark = texture(legends, uv);
    if (mark.a > 0.0) {
        float taken = tint > 0.0 ? allowed(mark.rgb / mark.a, lamp, colour) * facts.b : 0.0;
        colour = colour * (1.0 - mark.a) + mark.rgb * (1.0 - lamp.a * taken) + lamp.rgb * taken * mark.a;
    }
    fragColor = vec4(colour + glow.rgb * (1.0 - cap.a), max(cap.a, glow.a * (1.0 - cap.a) + cap.a)) * qt_Opacity;
}
