//! The ngspice deck: one chunk of the bias grid, fully unrolled.
//!
//! Every grid point gets its own ideal bias source on each terminal, and four
//! copies of the device, each with a 1 V AC excitation on one terminal. The
//! terminals are driven by ideal sources, so the operating point is the exact
//! model evaluation at the stated bias, with no solver tolerance in it.

use crate::request::{Request, TERMINALS};

/// Grid points per deck. Above this the request is split into several runs.
pub const MAX_POINTS_PER_DECK: usize = 256;

/// A generated deck and the names of the current vectors it writes.
pub struct Deck {
    pub text: String,
    /// `i(v...)` vectors in the `op` plot, in column order.
    pub dc_vectors: Vec<String>,
    /// `i(v...)` vectors in the `ac` plot, in column order.
    pub ac_vectors: Vec<String>,
}

/// Build the deck for `points` (a slice of the request's grid, in order).
pub fn build(request: &Request, library: &str, includes: &[String], points: &[[f64; 3]]) -> Deck {
    let mut lines = String::new();
    lines.push_str("* capsaicin device oracle deck: generated, do not edit\n");
    lines.push_str(&format!("* {}\n", request.describe()));
    for include in includes {
        lines.push_str(&format!(".include \"{include}\"\n"));
    }
    lines.push_str(&format!(".lib \"{library}\" {}\n", request.corner));
    lines.push_str(&format!(".temp {}\n", request.temp_c));
    let mut dc_vectors = Vec::with_capacity(points.len() * 16);
    let mut ac_vectors = Vec::with_capacity(points.len() * 16);
    for (k, &[vgs, vds, vbs]) in points.iter().enumerate() {
        let bias = [vds, vgs, 0.0, vbs];
        for (t, terminal) in TERMINALS.iter().enumerate() {
            lines.push_str(&format!(
                "Vb{k}{terminal} nb{k}{terminal} 0 DC {} AC 0\n",
                bias[t]
            ));
        }
        for (e, excited) in TERMINALS.iter().enumerate() {
            for (t, terminal) in TERMINALS.iter().enumerate() {
                let ac = if t == e { 1 } else { 0 };
                lines.push_str(&format!(
                    "Vj{k}{excited}{terminal} nd{k}{excited}{terminal} nb{k}{terminal} DC 0 AC {ac}\n"
                ));
            }
            let nodes: Vec<String> = TERMINALS
                .iter()
                .map(|terminal| format!("nd{k}{excited}{terminal}"))
                .collect();
            let mut params: Vec<String> = vec![
                format!("w={}", request.format_length(request.w_um)),
                format!("l={}", request.format_length(request.l_um)),
            ];
            params.extend(
                request
                    .params
                    .iter()
                    .map(|(name, value)| format!("{name}={value}")),
            );
            lines.push_str(&format!(
                "{}{}{excited} {} {} {}\n",
                request.kind.card(),
                k,
                nodes.join(" "),
                request.device,
                params.join(" ")
            ));
            for terminal in TERMINALS {
                let vector = format!("i(vj{k}{excited}{terminal})");
                dc_vectors.push(vector.clone());
                ac_vectors.push(vector);
            }
        }
    }
    lines.push_str(".control\n");
    lines.push_str("set wr_singlescale\n");
    lines.push_str("set numdgt=15\n");
    lines.push_str("op\n");
    lines.push_str(&format!("wrdata dc.txt {}\n", dc_vectors.join(" ")));
    let [f_lo, _, f_hi] = request.probe_frequencies();
    lines.push_str(&format!("ac lin 3 {f_lo} {f_hi}\n"));
    lines.push_str(&format!("wrdata ac.txt {}\n", ac_vectors.join(" ")));
    lines.push_str(".endc\n");
    lines.push_str(".end\n");
    Deck {
        text: lines,
        dc_vectors,
        ac_vectors,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::request::{Axis, DeviceKind, PdkId, Polarity, RequestSpec};

    fn request(pdk: PdkId, device: &str, kind: DeviceKind) -> Request {
        let mut spec = RequestSpec::new(pdk, device);
        spec.kind = Some(kind);
        spec.polarity = Some(Polarity::N);
        spec.w = Some(1.0);
        spec.l = Some(0.15);
        spec.vdd = Some(1.8);
        spec.vgs = Some(Axis::parse("0:1:0.5").unwrap());
        spec.vds = Some(Axis::parse("0:1:1").unwrap());
        spec.vbs = Some(Axis::parse("0").unwrap());
        Request::resolve(&spec).unwrap()
    }

    #[test]
    fn deck_drives_every_point_with_its_own_sources() {
        let request = request(
            PdkId::Sky130,
            "sky130_fd_pr__nfet_01v8",
            DeviceKind::Subcircuit,
        );
        let includes = [];
        let deck = build(
            &request,
            "/pdk/sky130.lib.spice",
            &includes,
            &[[0.5, 1.0, 0.0], [1.0, 0.0, 0.0]],
        );
        assert!(deck.text.contains(".lib \"/pdk/sky130.lib.spice\" tt\n"));
        assert!(deck.text.contains(".temp 27\n"));
        assert!(deck.text.contains("Vb0g nb0g 0 DC 0.5 AC 0\n"));
        assert!(deck.text.contains("Vb0d nb0d 0 DC 1 AC 0\n"));
        assert!(deck.text.contains("Vj0gd nd0gd nb0d DC 0 AC 0\n"));
        assert!(deck.text.contains("Vj0gg nd0gg nb0g DC 0 AC 1\n"));
        assert!(deck.text.contains("Vj0dg nd0dg nb0g DC 0 AC 0\n"));
        assert!(deck.text.contains("Vj0dd nd0dd nb0d DC 0 AC 1\n"));
        assert!(
            deck.text
                .contains("X0g nd0gd nd0gg nd0gs nd0gb sky130_fd_pr__nfet_01v8 w=1 l=0.15\n"),
            "{}",
            deck.text
        );
        assert!(deck
            .text
            .contains("X1b nd1bd nd1bg nd1bs nd1bb sky130_fd_pr__nfet_01v8 w=1 l=0.15\n"));
        assert_eq!(deck.dc_vectors.len(), 2 * 16);
        assert_eq!(deck.dc_vectors[0], "i(vj0dd)");
        assert_eq!(deck.dc_vectors[5], "i(vj0gg)");
        assert_eq!(deck.ac_vectors.len(), 2 * 16);
        assert!(deck.text.contains("wrdata dc.txt i(vj0dd) i(vj0dg)"));
        assert!(deck.text.contains("ac lin 3 1000 10000\n"));
        assert!(deck.text.ends_with(".endc\n.end\n"));
        assert!(!deck.text.contains(".dc "), "no swept analysis");
    }

    #[test]
    fn mosfet_card_and_extra_params_are_emitted() {
        let mut request = request(PdkId::Gf180mcu, "nfet_03v3", DeviceKind::Mosfet);
        request.params.push(("nf".to_string(), "2".to_string()));
        let includes = vec!["/pdk/design.spice".to_string()];
        let deck = build(
            &request,
            "/pdk/sm141064.spice",
            &includes,
            &[[0.3, 0.0, -1.0]],
        );
        assert!(deck.text.contains(".include \"/pdk/design.spice\"\n"));
        assert!(deck.text.contains(".lib \"/pdk/sm141064.spice\" typical\n"));
        assert!(deck.text.contains("Vb0b nb0b 0 DC -1 AC 0\n"));
        assert!(
            deck.text
                .contains("M0g nd0gd nd0gg nd0gs nd0gb nfet_03v3 w=1u l=0.15u nf=2\n"),
            "{}",
            deck.text
        );
        assert_eq!(deck.dc_vectors.len(), 16);
    }
}
