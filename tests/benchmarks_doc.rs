//! The benchmark document and the README lines on the feature `simd` keep their format.

const DOC: &str = include_str!("../docs/benchmarks.md");
const README: &str = include_str!("../README.md");
const HEADER: &str = "| Function | Type | Elements | Scalar loop (ns) | Batch, scalar kernel (ns) | Batch, SIMD kernel (ns) |";

#[test]
fn table_has_three_measurements_for_each_function_type_and_size() {
    // Given docs/benchmarks.md, when the table is read, then each function, type and size has three numbers.
    let start = DOC.find(HEADER).expect("table header");
    let rows: Vec<&str> = DOC[start..]
        .lines()
        .skip(2)
        .take_while(|l| l.starts_with('|'))
        .collect();
    assert_eq!(rows.len(), 12);
    for name in ["linear_values_sorted", "cubic_values_sorted"] {
        for ty in ["f64", "f32"] {
            for n in ["64", "1000", "100000"] {
                let found = rows.iter().any(|r| {
                    let c: Vec<&str> = r.trim_matches('|').split('|').map(str::trim).collect();
                    c.len() == 6
                        && c[0] == name
                        && c[1] == ty
                        && c[2] == n
                        && c[3..]
                            .iter()
                            .all(|v| v.parse::<f64>().is_ok_and(|x| x > 0.0))
                });
                assert!(found, "missing row {name} {ty} {n}");
            }
        }
    }
}

#[test]
fn document_gives_the_command_and_the_setup() {
    // Given docs/benchmarks.md, when it is read, then it has the command, the compiler and the processor family.
    assert!(DOC.contains("cargo bench --bench batch --features simd"));
    assert!(DOC.contains("Compiler: rustc"));
    assert!(DOC.contains("Processor family:"));
}

#[test]
fn readme_shows_the_feature_and_says_the_bits_are_the_same() {
    // Given README.md, when it is read, then it shows the feature and says results have the same bits.
    assert!(README.contains("--features simd"));
    assert!(README.contains("same bits as the scalar function"));
}
