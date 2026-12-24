//! Says if this processor has an x86-64 level. Usage: `cpu <baseline|x86-64-v3|x86-64-v4>`.
//! Exit 0: the level is present. Exit 1: it is not. Exit 2: bad argument.
//! Build: `rustc -O tests/c-archives/cpu.rs -o target/cpu`.

#[cfg(target_arch = "x86_64")]
fn has(level: &str) -> Option<bool> {
    let v3 = is_x86_feature_detected!("avx")
        && is_x86_feature_detected!("avx2")
        && is_x86_feature_detected!("bmi1")
        && is_x86_feature_detected!("bmi2")
        && is_x86_feature_detected!("f16c")
        && is_x86_feature_detected!("fma")
        && is_x86_feature_detected!("lzcnt")
        && is_x86_feature_detected!("movbe");
    let v4 = v3
        && is_x86_feature_detected!("avx512f")
        && is_x86_feature_detected!("avx512bw")
        && is_x86_feature_detected!("avx512cd")
        && is_x86_feature_detected!("avx512dq")
        && is_x86_feature_detected!("avx512vl");
    match level {
        "baseline" => Some(true),
        "x86-64-v3" => Some(v3),
        "x86-64-v4" => Some(v4),
        _ => None,
    }
}

#[cfg(not(target_arch = "x86_64"))]
fn has(level: &str) -> Option<bool> {
    match level {
        "baseline" => Some(true),
        "x86-64-v3" | "x86-64-v4" => Some(false),
        _ => None,
    }
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    match has(&level) {
        Some(true) => println!("{level}: present"),
        Some(false) => {
            println!("{level}: absent");
            std::process::exit(1);
        }
        None => {
            eprintln!("usage: cpu <baseline|x86-64-v3|x86-64-v4>");
            std::process::exit(2);
        }
    }
}
