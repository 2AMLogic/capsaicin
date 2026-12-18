* The pinned sky130 RF cells with series resistors, every cell at every bias: the 5 `aF` cells of
* `rf_pfet_01v8`, which `pinned_sky130_rf_pfet_01v8_af.sp` and its copies hold at one bias each besides the
* first (docs/bsim4.md, the cells with series resistors). Each cell puts a gate, a drain and a source
* resistor and three capacitors around its standard wrapper; the model-card reader reports the
* resistors and the harness solves the MOSFET's biases behind them. The cells bin on the width per
* finger, which the oracle does under HSPICE compatibility alone, so the deck carries `* ngbehavior:
* hsa`. Every cell is taken at the seven biases of the family, in the same order: linear and
* saturation bias, mid overdrive, reverse and forward body bias, the off state and subthreshold; and
* the first cell in reverse operation, its drain port at ground, its source port at the supply and its
* gate port at -3.3 V. Channel current and conductances use the docs/models.md tolerance and floors.
* This deck holds the cells at the `tt` corner and -40 C.
* The deck keeps the forward body bias of 0.5 V, as the cold decks of the cells with
* resistors do.
* The deck needs `CAPSAICIN_PDK_SKY130` and is skipped without it.
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp -40
x1 d1 g1 0 b1 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
v1d d1 0 -0.05
v1g g1 0 -1.80
v1b b1 0 -0.00
x2 d2 g2 0 b2 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
v2d d2 0 -1.80
v2g g2 0 -1.80
v2b b2 0 -0.00
x3 d3 g3 0 b3 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
v3d d3 0 -1.80
v3g g3 0 -0.90
v3b b3 0 -0.00
x4 d4 g4 0 b4 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
v4d d4 0 -1.80
v4g g4 0 -1.80
v4b b4 0 0.90
x5 d5 g5 0 b5 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
v5d d5 0 -0.90
v5g g5 0 -1.80
v5b b5 0 -0.50
x6 d6 g6 0 b6 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
v6d d6 0 -1.80
v6g g6 0 -0.00
v6b b6 0 -0.00
x7 d7 g7 0 b7 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
v7d d7 0 -1.80
v7g g7 0 -0.50
v7b b7 0 -0.00
x8 d8 g8 0 b8 sky130_fd_pr__rf_pfet_01v8_aF02W5p00L0p15
v8d d8 0 -0.05
v8g g8 0 -1.80
v8b b8 0 -0.00
x9 d9 g9 0 b9 sky130_fd_pr__rf_pfet_01v8_aF02W5p00L0p15
v9d d9 0 -1.80
v9g g9 0 -1.80
v9b b9 0 -0.00
x10 d10 g10 0 b10 sky130_fd_pr__rf_pfet_01v8_aF02W5p00L0p15
v10d d10 0 -1.80
v10g g10 0 -0.90
v10b b10 0 -0.00
x11 d11 g11 0 b11 sky130_fd_pr__rf_pfet_01v8_aF02W5p00L0p15
v11d d11 0 -1.80
v11g g11 0 -1.80
v11b b11 0 0.90
x12 d12 g12 0 b12 sky130_fd_pr__rf_pfet_01v8_aF02W5p00L0p15
v12d d12 0 -0.90
v12g g12 0 -1.80
v12b b12 0 -0.50
x13 d13 g13 0 b13 sky130_fd_pr__rf_pfet_01v8_aF02W5p00L0p15
v13d d13 0 -1.80
v13g g13 0 -0.00
v13b b13 0 -0.00
x14 d14 g14 0 b14 sky130_fd_pr__rf_pfet_01v8_aF02W5p00L0p15
v14d d14 0 -1.80
v14g g14 0 -0.50
v14b b14 0 -0.00
x15 d15 g15 0 b15 sky130_fd_pr__rf_pfet_01v8_aF02W0p84L0p15
v15d d15 0 -0.05
v15g g15 0 -1.80
v15b b15 0 -0.00
x16 d16 g16 0 b16 sky130_fd_pr__rf_pfet_01v8_aF02W0p84L0p15
v16d d16 0 -1.80
v16g g16 0 -1.80
v16b b16 0 -0.00
x17 d17 g17 0 b17 sky130_fd_pr__rf_pfet_01v8_aF02W0p84L0p15
v17d d17 0 -1.80
v17g g17 0 -0.90
v17b b17 0 -0.00
x18 d18 g18 0 b18 sky130_fd_pr__rf_pfet_01v8_aF02W0p84L0p15
v18d d18 0 -1.80
v18g g18 0 -1.80
v18b b18 0 0.90
x19 d19 g19 0 b19 sky130_fd_pr__rf_pfet_01v8_aF02W0p84L0p15
v19d d19 0 -0.90
v19g g19 0 -1.80
v19b b19 0 -0.50
x20 d20 g20 0 b20 sky130_fd_pr__rf_pfet_01v8_aF02W0p84L0p15
v20d d20 0 -1.80
v20g g20 0 -0.00
v20b b20 0 -0.00
x21 d21 g21 0 b21 sky130_fd_pr__rf_pfet_01v8_aF02W0p84L0p15
v21d d21 0 -1.80
v21g g21 0 -0.50
v21b b21 0 -0.00
x22 d22 g22 0 b22 sky130_fd_pr__rf_pfet_01v8_aF04W1p68L0p15
v22d d22 0 -0.05
v22g g22 0 -1.80
v22b b22 0 -0.00
x23 d23 g23 0 b23 sky130_fd_pr__rf_pfet_01v8_aF04W1p68L0p15
v23d d23 0 -1.80
v23g g23 0 -1.80
v23b b23 0 -0.00
x24 d24 g24 0 b24 sky130_fd_pr__rf_pfet_01v8_aF04W1p68L0p15
v24d d24 0 -1.80
v24g g24 0 -0.90
v24b b24 0 -0.00
x25 d25 g25 0 b25 sky130_fd_pr__rf_pfet_01v8_aF04W1p68L0p15
v25d d25 0 -1.80
v25g g25 0 -1.80
v25b b25 0 0.90
x26 d26 g26 0 b26 sky130_fd_pr__rf_pfet_01v8_aF04W1p68L0p15
v26d d26 0 -0.90
v26g g26 0 -1.80
v26b b26 0 -0.50
x27 d27 g27 0 b27 sky130_fd_pr__rf_pfet_01v8_aF04W1p68L0p15
v27d d27 0 -1.80
v27g g27 0 -0.00
v27b b27 0 -0.00
x28 d28 g28 0 b28 sky130_fd_pr__rf_pfet_01v8_aF04W1p68L0p15
v28d d28 0 -1.80
v28g g28 0 -0.50
v28b b28 0 -0.00
x29 d29 g29 0 b29 sky130_fd_pr__rf_pfet_01v8_aF02W3p00L0p15
v29d d29 0 -0.05
v29g g29 0 -1.80
v29b b29 0 -0.00
x30 d30 g30 0 b30 sky130_fd_pr__rf_pfet_01v8_aF02W3p00L0p15
v30d d30 0 -1.80
v30g g30 0 -1.80
v30b b30 0 -0.00
x31 d31 g31 0 b31 sky130_fd_pr__rf_pfet_01v8_aF02W3p00L0p15
v31d d31 0 -1.80
v31g g31 0 -0.90
v31b b31 0 -0.00
x32 d32 g32 0 b32 sky130_fd_pr__rf_pfet_01v8_aF02W3p00L0p15
v32d d32 0 -1.80
v32g g32 0 -1.80
v32b b32 0 0.90
x33 d33 g33 0 b33 sky130_fd_pr__rf_pfet_01v8_aF02W3p00L0p15
v33d d33 0 -0.90
v33g g33 0 -1.80
v33b b33 0 -0.50
x34 d34 g34 0 b34 sky130_fd_pr__rf_pfet_01v8_aF02W3p00L0p15
v34d d34 0 -1.80
v34g g34 0 -0.00
v34b b34 0 -0.00
x35 d35 g35 0 b35 sky130_fd_pr__rf_pfet_01v8_aF02W3p00L0p15
v35d d35 0 -1.80
v35g g35 0 -0.50
v35b b35 0 -0.00
x36 d36 g36 s36 b36 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
v36d d36 0 -0.00
v36g g36 0 -3.30
v36b b36 0 -0.00
v36s s36 0 -1.80
* observe: @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[id] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[id] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[id] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[id] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[id] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x13.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x13.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x13.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x13.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x13.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x13.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[id] @m.x13.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x13.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x13.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x14.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x14.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x14.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x14.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x14.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x14.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[id] @m.x14.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x14.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x14.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x15.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x15.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x15.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x15.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x15.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x15.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[id] @m.x15.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x15.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x15.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x16.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x16.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x16.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x16.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x16.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x16.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[id] @m.x16.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x16.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x16.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x17.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x17.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x17.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x17.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x17.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x17.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[id] @m.x17.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x17.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x17.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x18.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x18.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x18.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x18.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x18.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x18.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[id] @m.x18.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x18.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x18.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x19.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x19.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x19.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x19.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x19.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x19.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[id] @m.x19.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x19.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x19.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x20.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x20.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x20.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x20.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x20.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x20.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[id] @m.x20.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x20.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x20.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x21.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x21.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x21.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x21.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x21.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x21.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[id] @m.x21.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x21.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x21.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x22.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x22.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x22.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x22.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x22.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x22.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x22.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x22.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x22.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x23.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x23.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x23.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x23.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x23.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x23.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x23.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x23.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x23.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x24.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x24.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x24.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x24.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x24.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x24.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x24.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x24.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x24.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x25.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x25.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x25.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x25.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x25.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x25.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x25.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x25.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x25.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x26.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x26.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x26.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x26.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x26.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x26.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x26.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x26.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x26.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x27.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x27.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x27.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x27.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x27.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x27.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x27.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x27.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x27.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x28.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x28.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x28.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x28.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x28.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x28.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x28.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x28.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x28.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x29.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x29.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x29.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x29.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x29.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x29.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[id] @m.x29.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x29.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x29.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x30.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x30.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x30.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x30.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x30.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x30.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[id] @m.x30.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x30.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x30.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x31.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x31.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x31.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x31.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x31.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x31.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[id] @m.x31.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x31.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x31.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x32.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x32.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x32.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x32.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x32.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x32.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[id] @m.x32.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x32.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x32.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x33.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x33.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x33.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x33.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x33.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x33.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[id] @m.x33.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x33.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x33.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x34.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x34.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x34.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x34.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x34.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x34.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[id] @m.x34.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x34.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x34.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x35.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x35.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x35.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x35.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x35.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x35.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[id] @m.x35.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x35.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x35.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x36.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x36.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x36.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x36.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x36.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x36.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x36.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x36.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x36.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs]
* ngbehavior: hsa
* reltol: 1e-3
.op
.end
