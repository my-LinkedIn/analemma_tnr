use std::f64::consts::PI;
use std::fs::File;
use std::io::Write;

fn rad(x: f64) -> f64 {
    x * PI / 180.0
}

fn declination(day: f64) -> f64 {
    -23.44 * (rad(360.0 * (day + 10.0) / 365.0)).cos()
}

fn equation_of_time(day: f64) -> f64 {
    let b = rad(360.0 * (day - 81.0) / 364.0);
    9.87 * (2.0 * b).sin()
        - 7.53 * b.cos()
        - 1.5 * b.sin()
}

fn main() -> std::io::Result<()> {
    let width = 1080.0;
    let height = 1080.0;

    let y_scale_factor = 0.35;

    let mut points = Vec::new();

    let mut min_e = f64::INFINITY;
    let mut max_e = f64::NEG_INFINITY;
    let mut min_d = f64::INFINITY;
    let mut max_d = f64::NEG_INFINITY;

    for day in 0..365 {
        let d = day as f64;
        let e = equation_of_time(d);
        let dec = declination(d);

        points.push((e, dec));

        min_e = min_e.min(e);
        max_e = max_e.max(e);
        min_d = min_d.min(dec);
        max_d = max_d.max(dec);
    }

    let center_e = (min_e + max_e) / 2.0;
    let center_d = (min_d + max_d) / 2.0;

    let scale_x = (width * 0.85) / (max_e - min_e);
    let scale_y = (height * 0.85) / (max_d - min_d);

    let mut svg = String::new();

    // HEADER SAFE
    svg.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1080\" height=\"1080\" viewBox=\"0 0 1080 1080\">");
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#0b0f1a\"/>");

    // PATH START
    svg.push_str("<path d=\"");

    for (i, (e, dec)) in points.iter().enumerate() {
        let x = width / 2.0 + (e - center_e) * scale_x;
        let y = height / 2.0 - (dec - center_d) * scale_y * y_scale_factor;

        if i == 0 {
            svg.push_str(&format!("M {} {}", x, y));
        } else {
            svg.push_str(&format!(" L {} {}", x, y));
        }
    }

    // PATH END
    svg.push_str("\" stroke=\"#00e5ff\" stroke-width=\"3\" fill=\"none\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>");

    // TITLE
    svg.push_str(
        "<text x=\"540\" y=\"80\" text-anchor=\"middle\" fill=\"white\" font-size=\"28\" font-family=\"Arial\">"
    );
    svg.push_str("Analemme du Soleil — Antananarivo");
    svg.push_str("</text>");

    // CLOSE SVG
    svg.push_str("</svg>");

    let mut file = File::create("analemme_linkedin.svg")?;
    file.write_all(svg.as_bytes())?;

    println!("✅ SVG généré : analemme_linkedin.svg");

    Ok(())
}