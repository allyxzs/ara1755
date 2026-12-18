use crate::nucleo::{build, demo_input};
/// Deterministic diving-board chart of the demo judges panel.
pub fn grafico_svg() -> String {
    let r = build(demo_input());
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 450\"><rect width=\"760\" height=\"450\" rx=\"24\" fill=\"#04150e\"/><text x=\"36\" y=\"52\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"700\" fill=\"#ecfdf5\">ARA 1755 — Diving board arc</text>");
    s += &format!("<text x=\"36\" y=\"84\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#9fd8bf\">kept sum {:.1} x DD {:.1} = {:.1} · middle three of seven judges</text>", r.kept_sum, r.dd, r.total);
    s += "<rect x=\"60\" y=\"120\" width=\"240\" height=\"14\" rx=\"7\" fill=\"#34d399\"/><rect x=\"92\" y=\"134\" width=\"18\" height=\"220\" fill=\"#9fd8bf\" opacity=\"0.55\"/><path d=\"M298 126 Q520 170 560 360\" fill=\"none\" stroke=\"#ecfdf5\" stroke-width=\"4\" stroke-dasharray=\"3 10\" stroke-linecap=\"round\"/><path d=\"M40 392 Q90 376 140 392 T240 392 T340 392 T440 392 T540 392 T720 392\" fill=\"none\" stroke=\"#34d399\" stroke-width=\"7\" stroke-linecap=\"round\" opacity=\"0.8\"/>";
    for i in 0..7 {
        let x = 330.0 + i as f64 * 58.0;
        let h = r.judges[i] * 22.0;
        s += &format!("<rect x=\"{:.0}\" y=\"{:.0}\" width=\"42\" height=\"{:.0}\" rx=\"9\" fill=\"#34d399\" opacity=\"{}\"/><text x=\"{:.0}\" y=\"{:.0}\" font-family=\"sans-serif\" font-size=\"14\" font-weight=\"800\" fill=\"#ecfdf5\" text-anchor=\"middle\">{:.1}</text><text x=\"{:.0}\" y=\"{:.0}\" font-family=\"sans-serif\" font-size=\"12\" fill=\"#9fd8bf\" text-anchor=\"middle\">J{} {}</text>",
            x, 372.0 - h, h, if r.kept[i] { "0.95" } else { "0.30" },
            x + 21.0, 360.0 - h, r.judges[i], x + 21.0, 372.0 - h + 20.0, i + 1,
            if r.kept[i] { "✓" } else { "✕" });
    }
    s += "</svg>\n";
    s
}
