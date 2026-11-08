//! Progress · source readings; the source oracle owns expectations.
#[path = "support/progress_readings.rs"]
mod matrix;
fn main() -> anyhow::Result<()> {
    matrix::launch(matrix::Profile {
        name: "progress-reading",
        heading: "Progress · source readings",
        cases: include_str!("../tests/fixtures/progress-reading-cases.json"),
        rows: 7,
        height: 600,
        unnamed: true,
    })
}
