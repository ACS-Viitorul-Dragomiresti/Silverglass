// Silverglass Mystify Glass — experimental Sunbird background shader.
// Optical functions adapted from Mystify's MIT-licensed vendored rust-glass:
//   vendor/rust-glass/src/gpu/common.wgsl: sd_squircle
//   vendor/rust-glass/src/gpu/glass.wgsl: bevel, lens profile, edge lighting
// See THIRD_PARTY_NOTICES.md. This first pass samples the theme wallpaper;
// it does not yet capture live Discord pixels behind each individual panel.

fn sg_noise(p: vec2f) -> f32 {
    var q = fract(vec3f(p.x, p.y, p.x) * 0.1031);
    q = q + dot(q, vec3f(q.y, q.z, q.x) + 33.33);
    return fract((q.x + q.y) * q.z);
}

// Mystify's continuous superellipse signed-distance field, reduced to the
// distance and outward normal needed by a single glass shape.
fn sg_squircle(p: vec2f, half: vec2f, radius_in: vec2f, exponent: f32) -> vec3f {
    let radius = max(min(radius_in, half), vec2f(0.001));
    let sign_xy = select(vec2f(-1.0), vec2f(1.0), p >= vec2f(0.0));
    let q = abs(p) - (half - radius);

    if (q.x > 0.0 && q.y > 0.0) {
        let u = q / radius;
        let l = pow(pow(u.x, exponent) + pow(u.y, exponent), 1.0 / exponent);
        let k = pow(l, 1.0 - exponent);
        let gradient = vec2f(pow(u.x, exponent - 1.0), pow(u.y, exponent - 1.0)) * k / radius;
        let gradient_length = max(length(gradient), 1e-5);
        return vec3f((l - 1.0) / gradient_length, sign_xy * gradient / gradient_length);
    }

    let edge = q - radius;
    if (edge.x > edge.y) {
        return vec3f(edge.x, sign_xy.x, 0.0);
    }
    return vec3f(edge.y, 0.0, sign_xy.y);
}

// The quarter-circle bevel used by Mystify's curved glass profile.
fn sg_bevel(t: f32) -> f32 {
    let u = 1.0 - clamp(t, 0.0, 1.0);
    return 1.0 - sqrt(max(1.0 - u * u, 0.0));
}

// Wallpaper sampling in window-pixel coordinates. The 13 taps deliberately
// mirror the proven Discord-Rice sampler while the material math comes from
// Mystify. This is a lightweight preview, not rust-glass's mipmapped pyramid.
fn sg_wallpaper(pos: vec2f, blur_radius: f32) -> vec3f {
    let safe_pos = clamp(pos, vec2f(0.0), sunbird.resolution);
    let uv = sunbird_cover(safe_pos);
    let image_size = max(sunbird_image_size(), vec2f(1.0));
    let cover_scale = max(
        sunbird.resolution.x / image_size.x,
        sunbird.resolution.y / image_size.y
    );
    let pixel_uv = vec2f(1.0) / (image_size * cover_scale);

    if (blur_radius < 0.5) {
        return sunbird_image(uv).rgb;
    }

    var sum = sunbird_image(clamp(uv, vec2f(0.001), vec2f(0.999))).rgb;
    for (var i = 0; i < 6; i++) {
        let angle = f32(i) * 1.0471975512;
        let near_offset = vec2f(cos(angle), sin(angle)) * blur_radius * 0.48;
        let far_offset = vec2f(cos(angle + 0.5235987756), sin(angle + 0.5235987756)) * blur_radius;
        sum += sunbird_image(clamp(uv + near_offset * pixel_uv, vec2f(0.001), vec2f(0.999))).rgb;
        sum += sunbird_image(clamp(uv + far_offset * pixel_uv, vec2f(0.001), vec2f(0.999))).rgb;
    }
    return sum / 13.0;
}

fn sg_glass(
    pos: vec2f,
    rect: vec4f,
    corner_radius: f32,
    blur_base: f32,
    tint: vec3f
) -> vec4f {
    let center = (rect.xy + rect.zw) * 0.5;
    let half_size = (rect.zw - rect.xy) * 0.5;
    let shape = sg_squircle(
        pos - center,
        half_size,
        vec2f(corner_radius),
        2.83
    );

    let distance = shape.x;
    let normal = shape.yz;
    let coverage = 1.0 - smoothstep(-0.9, 0.9, distance);
    let scale = max(sunbird.scale, 0.5);
    let outer_shadow = exp(-pow(max(distance, 0.0) / (6.0 * scale), 2.0)) * 0.11;
    if (coverage <= 0.001) {
        return vec4f(vec3f(0.006, 0.010, 0.017), outer_shadow);
    }

    let depth = max(-distance, 0.0);
    let side = normal.x * normal.x * normal.x * normal.x;

    // Mystify's inner/outer lens profile: the outer bevel pulls a little
    // light inward while the thicker inner curve compresses the backdrop.
    let outer = 4.0 * sg_bevel(depth / (5.0 * scale));
    let inner = 23.0 * mix(1.0, side, 0.28) * sg_bevel(depth / (26.0 * scale));
    let displacement = outer - inner;
    let refracted_pos = pos + normal * displacement;

    // The rim stays clearer; the body becomes more frosted towards its centre.
    let blur_amount = mix(
        max(0.6, blur_base * 0.22),
        max(1.0, blur_base * 0.92),
        smoothstep(0.0, 20.0 * scale, depth)
    );
    var color = sg_wallpaper(refracted_pos, blur_amount);

    // Smoky graphite tint, keeping enough of the wallpaper's colour visible.
    color = mix(color, tint, 0.40);
    color *= 1.0 - 0.13 * exp(-depth / (5.0 * scale));

    // Directional silver reflection and a narrow specular rim.
    let light_dir = normalize(vec2f(-0.58, -0.82));
    let facing = dot(normal, light_dir);
    let near_light = max(facing, 0.0);
    let far_light = max(-facing, 0.0);
    // Mystify-style dark inner line followed by a narrow specular edge.
    let dark_edge = exp(-pow((depth - 3.0 * scale) / (2.1 * scale), 2.0));
    color *= 1.0 - dark_edge * 0.17;

    let rim = exp(-pow((depth - 0.8 * scale) / (1.05 * scale), 2.0));
    let rim_strength = clamp(
        rim * (0.24 + 0.58 * near_light + 0.34 * far_light),
        0.0,
        0.78
    );
    color = mix(color, vec3f(0.88, 0.94, 1.0), rim_strength);

    // Soft interior glow on the side facing away from the virtual light.
    let body = exp(-depth / (22.0 * scale));
    color = mix(color, vec3f(0.33, 0.43, 0.55), body * far_light * 0.075);

    return vec4f(clamp(color, vec3f(0.0), vec3f(1.0)), coverage * 0.96);
}

fn sg_over(base: vec3f, layer: vec4f) -> vec3f {
    return mix(base, layer.rgb, clamp(layer.a, 0.0, 1.0));
}

@fragment
fn main(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let p = pos.xy;
    let width = sunbird.resolution.x;
    let height = sunbird.resolution.y;
    let scale = max(sunbird.scale, 0.5);

    let wallpaper_blur = sunbird.param.blur * scale * 0.58;
    var color = sg_wallpaper(p, wallpaper_blur);

    // Keep the OLED atmosphere; the panel glass is lighter only at its edges.
    let dim = clamp(sunbird.param.dim, 0.0, 1.0);
    color *= 1.0 - dim * 0.18;

    let glass_tint = vec3f(0.012, 0.018, 0.028);
    let corner = 27.0 * scale;
    let blur_base = sunbird.param.blur * scale;

    // Proportional shells align with Silverglass's floating Phoenix layout.
    // These are backdrop surfaces only; the foreground UI is still GPUI.
    let sidebar = vec4f(width * 0.008, height * 0.035, width * 0.151, height * 0.989);
    color = sg_over(color, sg_glass(p, sidebar, corner, blur_base, glass_tint));

    var content = vec4f(width * 0.158, height * 0.070, width * 0.847, height * 0.990);
    var member = vec4f(width * 0.856, height * 0.070, width * 0.992, height * 0.990);

    if (width < 1180.0) {
        content.z = width * 0.992;
        member = vec4f(0.0);
    }

    color = sg_over(color, sg_glass(p, content, corner, blur_base, glass_tint));
    if (width >= 1180.0) {
        color = sg_over(color, sg_glass(p, member, corner, blur_base, glass_tint));
    }

    // Centered title island and floating composer; the CSS makes their own
    // foreground controls transparent enough for this light to show through.
    let title = vec4f(width * 0.158, height * 0.012, width * 0.992, height * 0.068);
    let composer = vec4f(width * 0.166, height * 0.936, width * 0.842, height * 0.989);
    color = sg_over(color, sg_glass(p, title, 29.0 * scale, blur_base * 0.82, glass_tint));
    color = sg_over(color, sg_glass(p, composer, 19.0 * scale, blur_base * 0.82, glass_tint));

    let grain = (sg_noise(floor(p / scale)) - 0.5) * 0.022 * sunbird.param.grain;
    color = clamp(color + vec3f(grain), vec3f(0.0), vec3f(1.0));

    return vec4f(color, 1.0);
}
