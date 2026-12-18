* The pinned sky130 RF cells with series resistors, every cell at every bias: the 3 `aF` cells of
* `rf_pfet_01v8_mvt`, which `pinned_sky130_rf_pfet_01v8_mvt.sp` and its copies hold at one bias each besides the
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
x1 d1 g1 0 b1 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W0p84L0p15
v1d d1 0 -0.05
v1g g1 0 -1.80
v1b b1 0 -0.00
x2 d2 g2 0 b2 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W0p84L0p15
v2d d2 0 -1.80
v2g g2 0 -1.80
v2b b2 0 -0.00
x3 d3 g3 0 b3 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W0p84L0p15
v3d d3 0 -1.80
v3g g3 0 -0.90
v3b b3 0 -0.00
x4 d4 g4 0 b4 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W0p84L0p15
v4d d4 0 -1.80
v4g g4 0 -1.80
v4b b4 0 0.90
x5 d5 g5 0 b5 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W0p84L0p15
v5d d5 0 -0.90
v5g g5 0 -1.80
v5b b5 0 -0.50
x6 d6 g6 0 b6 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W0p84L0p15
v6d d6 0 -1.80
v6g g6 0 -0.00
v6b b6 0 -0.00
x7 d7 g7 0 b7 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W0p84L0p15
v7d d7 0 -1.80
v7g g7 0 -0.50
v7b b7 0 -0.00
x8 d8 g8 0 b8 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W1p68L0p15
v8d d8 0 -0.05
v8g g8 0 -1.80
v8b b8 0 -0.00
x9 d9 g9 0 b9 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W1p68L0p15
v9d d9 0 -1.80
v9g g9 0 -1.80
v9b b9 0 -0.00
x10 d10 g10 0 b10 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W1p68L0p15
v10d d10 0 -1.80
v10g g10 0 -0.90
v10b b10 0 -0.00
x11 d11 g11 0 b11 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W1p68L0p15
v11d d11 0 -1.80
v11g g11 0 -1.80
v11b b11 0 0.90
x12 d12 g12 0 b12 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W1p68L0p15
v12d d12 0 -0.90
v12g g12 0 -1.80
v12b b12 0 -0.50
x13 d13 g13 0 b13 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W1p68L0p15
v13d d13 0 -1.80
v13g g13 0 -0.00
v13b b13 0 -0.00
x14 d14 g14 0 b14 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W1p68L0p15
v14d d14 0 -1.80
v14g g14 0 -0.50
v14b b14 0 -0.00
x15 d15 g15 0 b15 sky130_fd_pr__rf_pfet_01v8_mvt_aF04W1p68L0p15
v15d d15 0 -0.05
v15g g15 0 -1.80
v15b b15 0 -0.00
x16 d16 g16 0 b16 sky130_fd_pr__rf_pfet_01v8_mvt_aF04W1p68L0p15
v16d d16 0 -1.80
v16g g16 0 -1.80
v16b b16 0 -0.00
x17 d17 g17 0 b17 sky130_fd_pr__rf_pfet_01v8_mvt_aF04W1p68L0p15
v17d d17 0 -1.80
v17g g17 0 -0.90
v17b b17 0 -0.00
x18 d18 g18 0 b18 sky130_fd_pr__rf_pfet_01v8_mvt_aF04W1p68L0p15
v18d d18 0 -1.80
v18g g18 0 -1.80
v18b b18 0 0.90
x19 d19 g19 0 b19 sky130_fd_pr__rf_pfet_01v8_mvt_aF04W1p68L0p15
v19d d19 0 -0.90
v19g g19 0 -1.80
v19b b19 0 -0.50
x20 d20 g20 0 b20 sky130_fd_pr__rf_pfet_01v8_mvt_aF04W1p68L0p15
v20d d20 0 -1.80
v20g g20 0 -0.00
v20b b20 0 -0.00
x21 d21 g21 0 b21 sky130_fd_pr__rf_pfet_01v8_mvt_aF04W1p68L0p15
v21d d21 0 -1.80
v21g g21 0 -0.50
v21b b21 0 -0.00
x22 d22 g22 s22 b22 sky130_fd_pr__rf_pfet_01v8_mvt_aF02W0p84L0p15
v22d d22 0 -0.00
v22g g22 0 -3.30
v22b b22 0 -0.00
v22s s22 0 -1.80
* observe: @m.x1.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x1.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x1.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x1.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x1.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x1.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x1.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x1.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x1.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x2.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x2.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x2.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x2.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x2.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x2.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x2.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x2.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x2.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x3.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x3.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x3.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x3.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x3.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x3.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x3.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x3.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x3.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x4.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x4.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x4.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x4.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x4.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x4.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x4.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x4.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x4.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x5.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x5.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x5.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x5.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x5.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x5.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x5.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x5.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x5.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x6.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x6.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x6.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x6.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x6.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x6.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x6.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x6.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x6.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x7.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x7.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x7.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x7.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x7.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x7.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x7.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x7.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x7.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x8.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x8.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x8.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x8.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x8.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x8.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x8.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x8.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x8.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x9.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x9.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x9.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x9.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x9.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x9.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x9.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x9.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x9.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x10.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x10.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x10.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x10.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x10.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x10.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x10.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x10.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x10.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x11.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x11.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x11.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x11.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x11.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x11.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x11.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x11.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x11.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x12.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x12.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x12.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x12.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x12.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x12.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x12.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x12.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x12.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x13.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x13.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x13.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x13.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x13.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x13.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x13.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x13.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x13.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x14.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x14.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x14.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x14.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x14.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x14.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x14.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x14.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x14.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x15.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x15.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x15.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x15.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x15.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x15.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x15.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x15.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x15.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x16.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x16.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x16.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x16.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x16.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x16.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x16.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x16.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x16.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x17.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x17.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x17.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x17.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x17.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x17.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x17.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x17.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x17.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x18.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x18.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x18.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x18.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x18.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x18.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x18.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x18.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x18.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x19.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x19.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x19.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x19.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x19.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x19.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x19.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x19.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x19.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x20.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x20.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x20.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x20.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x20.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x20.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x20.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x20.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x20.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x21.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x21.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x21.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x21.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x21.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x21.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x21.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x21.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x21.xsky130_fd_pr__rf_pfet_01v8_mvt_af04w1p68l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs] @m.x22.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vth] @m.x22.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vgsteff] @m.x22.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vdsat] @m.x22.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[vdseff] @m.x22.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[isub] @m.x22.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[id] @m.x22.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gm] @m.x22.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gds] @m.x22.xsky130_fd_pr__rf_pfet_01v8_mvt_af02w0p84l0p15.msky130_fd_pr__pfet_01v8_mvt[gmbs]
* ngbehavior: hsa
* reltol: 1e-3
.op
.end
