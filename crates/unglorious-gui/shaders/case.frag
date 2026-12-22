#version 440
#extension GL_GOOGLE_include_directive : enable
#include "common.glsl"
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float unit;
    vec2 size;
    vec4 base;
    vec4 floorColour;
    float pad;
    float strip;     // distance of the side lights from the edge
    float sheen;
};
layout(binding = 1) uniform sampler2D lamps;
void main() {
    vec2 p = qt_TexCoord0 * size;
    vec2 mid = size * 0.5;
    float outer = box(p, mid, mid - 0.5, unit * 0.26);
    float cover = 1.0 - smoothstep(-0.8, 0.4, outer);
    if (cover <= 0.0) { fragColor = vec4(0.0); return; }
    float well = box(p, mid, mid - pad + unit * 0.05, unit * 0.13);

    vec2 e = vec2(0.75, 0.0);
    vec2 away = normalize(vec2(box(p + e.xy, mid, mid, unit * 0.26) - box(p - e.xy, mid, mid, unit * 0.26),
                               box(p + e.yx, mid, mid, unit * 0.26) - box(p - e.yx, mid, mid, unit * 0.26)) + 1e-5);
    vec2 inner = normalize(vec2(box(p + e.xy, mid, mid - pad, unit * 0.13) - box(p - e.xy, mid, mid - pad, unit * 0.13),
                                box(p + e.yx, mid, mid - pad, unit * 0.13) - box(p - e.yx, mid, mid - pad, unit * 0.13)) + 1e-5);

    // Bead-blasted, anodised aluminium with a polished chamfer.
    float grain = hash(floor(p * 1.6)) * 0.55 + noise(p * 0.9) * 0.45 - 0.5;
    float chamfer = 1.0 - smoothstep(0.0, unit * 0.05, -outer - unit * 0.015);
    float lip = 1.0 - smoothstep(0.0, unit * 0.035, well);
    vec3 n = normalize(vec3(away * chamfer * 1.1 - inner * lip * 1.0 + vec2(grain) * 0.10, 1.0));
    vec3 lamp = normalize(LAMP);
    float diffuse = max(dot(n, lamp), 0.0);
    float broad = exp(-pow((qt_TexCoord0.x * 0.8 + qt_TexCoord0.y * 0.55 - 0.32) / 0.34, 2.0));
    vec3 colour = base.rgb * (0.38 + 0.85 * diffuse) * (1.0 + grain * 0.16) + sheen * 0.05 * broad;
    colour += sheen * pow(max(dot(n, normalize(lamp + vec3(0, 0, 1))), 0.0), 18.0) * (0.05 + 0.4 * chamfer + 0.25 * lip);

    vec4 leftLight = texture(lamps, vec2(126.5 / 128.0, 0.5));
    vec4 rightLight = texture(lamps, vec2(127.5 / 128.0, 0.5));
    // Side lights glow through a frosted strip.
    float reach = size.y * 0.5 - unit * 0.62;
    float l = box(p, vec2(strip, mid.y), vec2(unit * 0.045, reach), unit * 0.045);
    float r = box(p, vec2(size.x - strip, mid.y), vec2(unit * 0.045, reach), unit * 0.045);
    colour += leftLight.rgb * 0.55 * exp(-max(l, 0.0) / (unit * 0.13));
    colour += rightLight.rgb * 0.55 * exp(-max(r, 0.0) / (unit * 0.13));
    float bar = smoothstep(0.6, -0.6, min(l, r));
    vec4 lit = l < r ? leftLight : rightLight;
    vec3 diffuser = (base.rgb * 1.6 + 0.02) * (1.0 - lit.a) + lit.rgb * 0.75 + 0.25 * lit.a;
    colour = mix(colour, diffuser, bar);

    // Recess for the keys, with the shadow of its upper edge.
    float inside = smoothstep(0.7, -0.7, well);
    float shade = 0.35 + 0.65 * smoothstep(0.0, unit * 0.22, p.y - pad + unit * 0.05) * smoothstep(0.0, unit * 0.12, p.x - pad + unit * 0.05);
    colour = mix(colour, floorColour.rgb * shade * (1.0 + grain * 0.1), inside);
    fragColor = vec4(colour * cover, cover) * qt_Opacity;
}
