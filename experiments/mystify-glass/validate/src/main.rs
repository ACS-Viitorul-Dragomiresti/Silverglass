use std::fs;

const WGSL_PATH: &str = "experiments/mystify-glass/mystify-glass.wgsl";
const THEME_PATH: &str = "themes/Silverglass-Mystify-test.theme.css";

fn extract_shader(css: &str) -> Result<&str, String> {
    let marker = "@shader background";
    let at = css.find(marker).ok_or("theme has no @shader background block")?;
    let open_rel = css[at..].find('{').ok_or("shader block has no opening brace")?;
    let open = at + open_rel;
    let bytes = css.as_bytes();
    let mut depth = 0usize;

    for (offset, byte) in bytes.iter().enumerate().skip(open) {
        match byte {
            b'{' => depth += 1,
            b'}' => {
                depth = depth.checked_sub(1).ok_or("unbalanced shader braces")?;
                if depth == 0 {
                    return Ok(&css[open + 1..offset]);
                }
            }
            _ => {}
        }
    }

    Err("shader block has no matching closing brace".into())
}

fn prelude() -> &'static str {
    r#"
struct SunbirdParams {
    blur: f32,
    dim: f32,
    grain: f32,
}
struct SunbirdState {
    resolution: vec2f,
    scale: f32,
    param: SunbirdParams,
}
var<private> sunbird: SunbirdState;

fn sunbird_cover(pos: vec2f) -> vec2f {
    return pos / max(sunbird.resolution, vec2f(1.0));
}
fn sunbird_image_size() -> vec2f {
    return vec2f(1920.0, 1080.0);
}
fn sunbird_image(uv: vec2f) -> vec4f {
    return vec4f(uv, 0.0, 1.0);
}
"#
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let wgsl = fs::read_to_string(WGSL_PATH)?;
    let theme = fs::read_to_string(THEME_PATH)?;
    let embedded = extract_shader(&theme)?;

    if embedded.trim() != wgsl.trim() {
        return Err(format!("{THEME_PATH} does not embed the canonical {WGSL_PATH}").into());
    }

    let source = format!("{}\n{}", prelude(), wgsl);
    let module = match naga::front::wgsl::parse_str(&source) {
        Ok(module) => module,
        Err(error) => {
            eprintln!("{}", error.emit_to_string(&source));
            return Err("WGSL parser rejected the Mystify glass shader".into());
        }
    };

    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)?;

    println!("WGSL parses and validates; preview theme embeds the canonical shader.");
    Ok(())
}
