//! Progress · source domains; the source oracle owns expectations.
#[path = "support/progress_readings.rs"]
mod matrix;
fn main() -> anyhow::Result<()> {
    matrix::launch(matrix::Profile {
        name: "progress-domain",
        heading: "Progress · source domains",
        cases: include_str!("../tests/fixtures/progress-domain-cases.json"),
        rows: 8,
        height: 660,
        unnamed: false,
    })
}
