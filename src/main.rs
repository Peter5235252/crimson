use std::process::ExitCode;

fn basename(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn main() -> ExitCode {
    let mut args = std::env::args();
    let argv0 = args.next().unwrap_or_else(|| "crimson".to_string());
    let rest: Vec<String> = args.collect();
    let code = if basename(&argv0).ends_with("crimson-config")
        || basename(&argv0).ends_with("crimson-config.exe")
    {
        crimson::config::run_config_cli(&rest)
    } else if rest.first().map(|s| s == "config").unwrap_or(false) {
        crimson::config::run_config_cli(&rest[1..])
    } else {
        crimson::app::run_cli(&rest)
    };
    ExitCode::from(code)
}
