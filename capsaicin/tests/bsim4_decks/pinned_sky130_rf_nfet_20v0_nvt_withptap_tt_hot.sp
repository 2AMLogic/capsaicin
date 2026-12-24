* The pinned sky130 cell `rf_nfet_20v0_nvt_withptap` at the `tt` corner and 125 C: two calls of the native 20 V device
* `nfet_20v0_nvt`, `x0` and `x1`, with every terminal at a port of the cell, `D G PSUB S`, each with the drift
* resistor of its wrapper between the drain port and its own MOSFET; the two MOSFETs, 30 um by 1.5 um, share
* all four ports. The entry point does not load the cell, so the deck includes its file. The diode at each
* internal drain node is left out, the one diode of each wrapper the comparison neglects; others conduct at
* some biases (docs/bsim4.md, the sky130 20 V devices).
* The library gives the device in discrete corner files, which the deck includes beside the entry
* point: the `__<corner>_discrete.corner.spice` file sets the corner's parameters and includes
* the wrapper.
* The native card is the base card `nfet_20v0` with deltas, and its wrapper reads the base
* device's corner parameters, so the deck includes the base device's corner file first.
* The entry point, which has no section for the `leak` and `wafer` corners, is read for the
* global parameters its includes need alone. The wrapper's drift resistor reads the voltage
* between the drain and the source port, between the gate and the source, between the bulk and
* the source, and at its own node next to the MOSFET, with the circuit temperature and the
* fingers as its multiplier. The model-card reader (`capsaicin-modelcard`) follows both wrappers, names the
* node next to each MOSFET `SeriesResistance::TERMINAL` and keeps the temperature of its
* parameters; the comparison takes its value at the biases of the previous solve and finds the
* drain it reads by the secant method. The MOSFETs inside the wrappers are `x0.m1` and `x1.m1`. The cell
* declares no size, so the deck holds biases
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__tt_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0_nvt/sky130_fd_pr__nfet_20v0_nvt__tt_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/rf_nfet_20v0_nvt_withptap/sky130_fd_pr__rf_nfet_20v0_nvt_withptap.spice"
.temp 125
x1 d1 g1 b1 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd1 d1 0 0.5
vg1 g1 0 20
vb1 b1 0 0
x2 d2 g2 b2 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd2 d2 0 20
vg2 g2 0 20
vb2 b2 0 0
x3 d3 g3 b3 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd3 d3 0 20
vg3 g3 0 10
vb3 b3 0 0
x4 d4 g4 b4 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd4 d4 0 20
vg4 g4 0 10
vb4 b4 0 -10
x5 d5 g5 b5 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd5 d5 0 10
vg5 g5 0 10
vb5 b5 0 0.3
x6 d6 g6 b6 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd6 d6 0 20
vg6 g6 0 0
vb6 b6 0 0
x7 d7 g7 b7 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd7 d7 0 10
vg7 g7 0 0.5
vb7 b7 0 0
x8 d8 g8 b8 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd8 d8 0 10
vg8 g8 0 15
vb8 b8 0 0
x9 d9 g9 b9 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd9 d9 0 20
vg9 g9 0 10
vb9 b9 0 -5
x10 d10 g10 b10 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd10 d10 0 5
vg10 g10 0 5
vb10 b10 0 0
x11 d11 g11 b11 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd11 d11 0 15
vg11 g11 0 15
vb11 b11 0 0
x12 d12 g12 b12 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd12 d12 0 20
vg12 g12 0 5
vb12 b12 0 0
x13 d13 g13 b13 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd13 d13 0 1
vg13 g13 0 10
vb13 b13 0 0
x14 d14 g14 b14 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd14 d14 0 2.5
vg14 g14 0 2.5
vb14 b14 0 0
x15 d15 g15 b15 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd15 d15 0 20
vg15 g15 0 15
vb15 b15 0 -2.5
x16 d16 g16 b16 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd16 d16 0 20
vg16 g16 0 12.5
vb16 b16 0 0.3
x17 d17 g17 b17 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd17 d17 0 -0.1
vg17 g17 0 20
vb17 b17 0 0
x18 d18 g18 b18 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd18 d18 0 -0.1
vg18 g18 0 10
vb18 b18 0 0
x19 d19 g19 b19 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap m=2
vd19 d19 0 20
vg19 g19 0 10
vb19 b19 0 0
x20 d20 g20 b20 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap m=3
vd20 d20 0 10
vg20 g20 0 15
vb20 b20 0 0
x21 d21 g21 b21 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap m=10
vd21 d21 0 20
vg21 g21 0 20
vb21 b21 0 0
x22 d22 g22 b22 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd22 d22 0 17.5
vg22 g22 0 7.5
vb22 b22 0 0
x23 d23 g23 b23 0 sky130_fd_pr__rf_nfet_20v0_nvt_withptap
vd23 d23 0 0.25
vg23 g23 0 20
vb23 b23 0 0
* observe: @m.x1.x0.m1[vth] @m.x1.x0.m1[vgsteff] @m.x1.x0.m1[vdsat] @m.x1.x0.m1[vdseff] @m.x1.x0.m1[isub] @m.x1.x0.m1[id] @m.x1.x0.m1[gm] @m.x1.x0.m1[gds] @m.x1.x0.m1[gmbs] @m.x1.x1.m1[vth] @m.x1.x1.m1[vgsteff] @m.x1.x1.m1[vdsat] @m.x1.x1.m1[vdseff] @m.x1.x1.m1[isub] @m.x1.x1.m1[id] @m.x1.x1.m1[gm] @m.x1.x1.m1[gds] @m.x1.x1.m1[gmbs] @m.x2.x0.m1[vth] @m.x2.x0.m1[vgsteff] @m.x2.x0.m1[vdsat] @m.x2.x0.m1[vdseff] @m.x2.x0.m1[isub] @m.x2.x0.m1[id] @m.x2.x0.m1[gm] @m.x2.x0.m1[gds] @m.x2.x0.m1[gmbs] @m.x2.x1.m1[vth] @m.x2.x1.m1[vgsteff] @m.x2.x1.m1[vdsat] @m.x2.x1.m1[vdseff] @m.x2.x1.m1[isub] @m.x2.x1.m1[id] @m.x2.x1.m1[gm] @m.x2.x1.m1[gds] @m.x2.x1.m1[gmbs] @m.x3.x0.m1[vth] @m.x3.x0.m1[vgsteff] @m.x3.x0.m1[vdsat] @m.x3.x0.m1[vdseff] @m.x3.x0.m1[isub] @m.x3.x0.m1[id] @m.x3.x0.m1[gm] @m.x3.x0.m1[gds] @m.x3.x0.m1[gmbs] @m.x3.x1.m1[vth] @m.x3.x1.m1[vgsteff] @m.x3.x1.m1[vdsat] @m.x3.x1.m1[vdseff] @m.x3.x1.m1[isub] @m.x3.x1.m1[id] @m.x3.x1.m1[gm] @m.x3.x1.m1[gds] @m.x3.x1.m1[gmbs] @m.x4.x0.m1[vth] @m.x4.x0.m1[vgsteff] @m.x4.x0.m1[vdsat] @m.x4.x0.m1[vdseff] @m.x4.x0.m1[isub] @m.x4.x0.m1[id] @m.x4.x0.m1[gm] @m.x4.x0.m1[gds] @m.x4.x0.m1[gmbs] @m.x4.x1.m1[vth] @m.x4.x1.m1[vgsteff] @m.x4.x1.m1[vdsat] @m.x4.x1.m1[vdseff] @m.x4.x1.m1[isub] @m.x4.x1.m1[id] @m.x4.x1.m1[gm] @m.x4.x1.m1[gds] @m.x4.x1.m1[gmbs] @m.x5.x0.m1[vth] @m.x5.x0.m1[vgsteff] @m.x5.x0.m1[vdsat] @m.x5.x0.m1[vdseff] @m.x5.x0.m1[isub] @m.x5.x0.m1[id] @m.x5.x0.m1[gm] @m.x5.x0.m1[gds] @m.x5.x0.m1[gmbs] @m.x5.x1.m1[vth] @m.x5.x1.m1[vgsteff] @m.x5.x1.m1[vdsat] @m.x5.x1.m1[vdseff] @m.x5.x1.m1[isub] @m.x5.x1.m1[id] @m.x5.x1.m1[gm] @m.x5.x1.m1[gds] @m.x5.x1.m1[gmbs] @m.x6.x0.m1[vth] @m.x6.x0.m1[vgsteff] @m.x6.x0.m1[vdsat] @m.x6.x0.m1[vdseff] @m.x6.x0.m1[isub] @m.x6.x0.m1[id] @m.x6.x0.m1[gm] @m.x6.x0.m1[gds] @m.x6.x0.m1[gmbs] @m.x6.x1.m1[vth] @m.x6.x1.m1[vgsteff] @m.x6.x1.m1[vdsat] @m.x6.x1.m1[vdseff] @m.x6.x1.m1[isub] @m.x6.x1.m1[id] @m.x6.x1.m1[gm] @m.x6.x1.m1[gds] @m.x6.x1.m1[gmbs] @m.x7.x0.m1[vth] @m.x7.x0.m1[vgsteff] @m.x7.x0.m1[vdsat] @m.x7.x0.m1[vdseff] @m.x7.x0.m1[isub] @m.x7.x0.m1[id] @m.x7.x0.m1[gm] @m.x7.x0.m1[gds] @m.x7.x0.m1[gmbs] @m.x7.x1.m1[vth] @m.x7.x1.m1[vgsteff] @m.x7.x1.m1[vdsat] @m.x7.x1.m1[vdseff] @m.x7.x1.m1[isub] @m.x7.x1.m1[id] @m.x7.x1.m1[gm] @m.x7.x1.m1[gds] @m.x7.x1.m1[gmbs] @m.x8.x0.m1[vth] @m.x8.x0.m1[vgsteff] @m.x8.x0.m1[vdsat] @m.x8.x0.m1[vdseff] @m.x8.x0.m1[isub] @m.x8.x0.m1[id] @m.x8.x0.m1[gm] @m.x8.x0.m1[gds] @m.x8.x0.m1[gmbs] @m.x8.x1.m1[vth] @m.x8.x1.m1[vgsteff] @m.x8.x1.m1[vdsat] @m.x8.x1.m1[vdseff] @m.x8.x1.m1[isub] @m.x8.x1.m1[id] @m.x8.x1.m1[gm] @m.x8.x1.m1[gds] @m.x8.x1.m1[gmbs] @m.x9.x0.m1[vth] @m.x9.x0.m1[vgsteff] @m.x9.x0.m1[vdsat] @m.x9.x0.m1[vdseff] @m.x9.x0.m1[isub] @m.x9.x0.m1[id] @m.x9.x0.m1[gm] @m.x9.x0.m1[gds] @m.x9.x0.m1[gmbs] @m.x9.x1.m1[vth] @m.x9.x1.m1[vgsteff] @m.x9.x1.m1[vdsat] @m.x9.x1.m1[vdseff] @m.x9.x1.m1[isub] @m.x9.x1.m1[id] @m.x9.x1.m1[gm] @m.x9.x1.m1[gds] @m.x9.x1.m1[gmbs] @m.x10.x0.m1[vth] @m.x10.x0.m1[vgsteff] @m.x10.x0.m1[vdsat] @m.x10.x0.m1[vdseff] @m.x10.x0.m1[isub] @m.x10.x0.m1[id] @m.x10.x0.m1[gm] @m.x10.x0.m1[gds] @m.x10.x0.m1[gmbs] @m.x10.x1.m1[vth] @m.x10.x1.m1[vgsteff] @m.x10.x1.m1[vdsat] @m.x10.x1.m1[vdseff] @m.x10.x1.m1[isub] @m.x10.x1.m1[id] @m.x10.x1.m1[gm] @m.x10.x1.m1[gds] @m.x10.x1.m1[gmbs] @m.x11.x0.m1[vth] @m.x11.x0.m1[vgsteff] @m.x11.x0.m1[vdsat] @m.x11.x0.m1[vdseff] @m.x11.x0.m1[isub] @m.x11.x0.m1[id] @m.x11.x0.m1[gm] @m.x11.x0.m1[gds] @m.x11.x0.m1[gmbs] @m.x11.x1.m1[vth] @m.x11.x1.m1[vgsteff] @m.x11.x1.m1[vdsat] @m.x11.x1.m1[vdseff] @m.x11.x1.m1[isub] @m.x11.x1.m1[id] @m.x11.x1.m1[gm] @m.x11.x1.m1[gds] @m.x11.x1.m1[gmbs] @m.x12.x0.m1[vth] @m.x12.x0.m1[vgsteff] @m.x12.x0.m1[vdsat] @m.x12.x0.m1[vdseff] @m.x12.x0.m1[isub] @m.x12.x0.m1[id] @m.x12.x0.m1[gm] @m.x12.x0.m1[gds] @m.x12.x0.m1[gmbs] @m.x12.x1.m1[vth] @m.x12.x1.m1[vgsteff] @m.x12.x1.m1[vdsat] @m.x12.x1.m1[vdseff] @m.x12.x1.m1[isub] @m.x12.x1.m1[id] @m.x12.x1.m1[gm] @m.x12.x1.m1[gds] @m.x12.x1.m1[gmbs] @m.x13.x0.m1[vth] @m.x13.x0.m1[vgsteff] @m.x13.x0.m1[vdsat] @m.x13.x0.m1[vdseff] @m.x13.x0.m1[isub] @m.x13.x0.m1[id] @m.x13.x0.m1[gm] @m.x13.x0.m1[gds] @m.x13.x0.m1[gmbs] @m.x13.x1.m1[vth] @m.x13.x1.m1[vgsteff] @m.x13.x1.m1[vdsat] @m.x13.x1.m1[vdseff] @m.x13.x1.m1[isub] @m.x13.x1.m1[id] @m.x13.x1.m1[gm] @m.x13.x1.m1[gds] @m.x13.x1.m1[gmbs] @m.x14.x0.m1[vth] @m.x14.x0.m1[vgsteff] @m.x14.x0.m1[vdsat] @m.x14.x0.m1[vdseff] @m.x14.x0.m1[isub] @m.x14.x0.m1[id] @m.x14.x0.m1[gm] @m.x14.x0.m1[gds] @m.x14.x0.m1[gmbs] @m.x14.x1.m1[vth] @m.x14.x1.m1[vgsteff] @m.x14.x1.m1[vdsat] @m.x14.x1.m1[vdseff] @m.x14.x1.m1[isub] @m.x14.x1.m1[id] @m.x14.x1.m1[gm] @m.x14.x1.m1[gds] @m.x14.x1.m1[gmbs] @m.x15.x0.m1[vth] @m.x15.x0.m1[vgsteff] @m.x15.x0.m1[vdsat] @m.x15.x0.m1[vdseff] @m.x15.x0.m1[isub] @m.x15.x0.m1[id] @m.x15.x0.m1[gm] @m.x15.x0.m1[gds] @m.x15.x0.m1[gmbs] @m.x15.x1.m1[vth] @m.x15.x1.m1[vgsteff] @m.x15.x1.m1[vdsat] @m.x15.x1.m1[vdseff] @m.x15.x1.m1[isub] @m.x15.x1.m1[id] @m.x15.x1.m1[gm] @m.x15.x1.m1[gds] @m.x15.x1.m1[gmbs] @m.x16.x0.m1[vth] @m.x16.x0.m1[vgsteff] @m.x16.x0.m1[vdsat] @m.x16.x0.m1[vdseff] @m.x16.x0.m1[isub] @m.x16.x0.m1[id] @m.x16.x0.m1[gm] @m.x16.x0.m1[gds] @m.x16.x0.m1[gmbs] @m.x16.x1.m1[vth] @m.x16.x1.m1[vgsteff] @m.x16.x1.m1[vdsat] @m.x16.x1.m1[vdseff] @m.x16.x1.m1[isub] @m.x16.x1.m1[id] @m.x16.x1.m1[gm] @m.x16.x1.m1[gds] @m.x16.x1.m1[gmbs] @m.x17.x0.m1[vth] @m.x17.x0.m1[vgsteff] @m.x17.x0.m1[vdsat] @m.x17.x0.m1[vdseff] @m.x17.x0.m1[isub] @m.x17.x0.m1[id] @m.x17.x0.m1[gm] @m.x17.x0.m1[gds] @m.x17.x0.m1[gmbs] @m.x17.x1.m1[vth] @m.x17.x1.m1[vgsteff] @m.x17.x1.m1[vdsat] @m.x17.x1.m1[vdseff] @m.x17.x1.m1[isub] @m.x17.x1.m1[id] @m.x17.x1.m1[gm] @m.x17.x1.m1[gds] @m.x17.x1.m1[gmbs] @m.x18.x0.m1[vth] @m.x18.x0.m1[vgsteff] @m.x18.x0.m1[vdsat] @m.x18.x0.m1[vdseff] @m.x18.x0.m1[isub] @m.x18.x0.m1[id] @m.x18.x0.m1[gm] @m.x18.x0.m1[gds] @m.x18.x0.m1[gmbs] @m.x18.x1.m1[vth] @m.x18.x1.m1[vgsteff] @m.x18.x1.m1[vdsat] @m.x18.x1.m1[vdseff] @m.x18.x1.m1[isub] @m.x18.x1.m1[id] @m.x18.x1.m1[gm] @m.x18.x1.m1[gds] @m.x18.x1.m1[gmbs] @m.x19.x0.m1[vth] @m.x19.x0.m1[vgsteff] @m.x19.x0.m1[vdsat] @m.x19.x0.m1[vdseff] @m.x19.x0.m1[isub] @m.x19.x0.m1[id] @m.x19.x0.m1[gm] @m.x19.x0.m1[gds] @m.x19.x0.m1[gmbs] @m.x19.x1.m1[vth] @m.x19.x1.m1[vgsteff] @m.x19.x1.m1[vdsat] @m.x19.x1.m1[vdseff] @m.x19.x1.m1[isub] @m.x19.x1.m1[id] @m.x19.x1.m1[gm] @m.x19.x1.m1[gds] @m.x19.x1.m1[gmbs] @m.x20.x0.m1[vth] @m.x20.x0.m1[vgsteff] @m.x20.x0.m1[vdsat] @m.x20.x0.m1[vdseff] @m.x20.x0.m1[isub] @m.x20.x0.m1[id] @m.x20.x0.m1[gm] @m.x20.x0.m1[gds] @m.x20.x0.m1[gmbs] @m.x20.x1.m1[vth] @m.x20.x1.m1[vgsteff] @m.x20.x1.m1[vdsat] @m.x20.x1.m1[vdseff] @m.x20.x1.m1[isub] @m.x20.x1.m1[id] @m.x20.x1.m1[gm] @m.x20.x1.m1[gds] @m.x20.x1.m1[gmbs] @m.x21.x0.m1[vth] @m.x21.x0.m1[vgsteff] @m.x21.x0.m1[vdsat] @m.x21.x0.m1[vdseff] @m.x21.x0.m1[isub] @m.x21.x0.m1[id] @m.x21.x0.m1[gm] @m.x21.x0.m1[gds] @m.x21.x0.m1[gmbs] @m.x21.x1.m1[vth] @m.x21.x1.m1[vgsteff] @m.x21.x1.m1[vdsat] @m.x21.x1.m1[vdseff] @m.x21.x1.m1[isub] @m.x21.x1.m1[id] @m.x21.x1.m1[gm] @m.x21.x1.m1[gds] @m.x21.x1.m1[gmbs] @m.x22.x0.m1[vth] @m.x22.x0.m1[vgsteff] @m.x22.x0.m1[vdsat] @m.x22.x0.m1[vdseff] @m.x22.x0.m1[isub] @m.x22.x0.m1[id] @m.x22.x0.m1[gm] @m.x22.x0.m1[gds] @m.x22.x0.m1[gmbs] @m.x22.x1.m1[vth] @m.x22.x1.m1[vgsteff] @m.x22.x1.m1[vdsat] @m.x22.x1.m1[vdseff] @m.x22.x1.m1[isub] @m.x22.x1.m1[id] @m.x22.x1.m1[gm] @m.x22.x1.m1[gds] @m.x22.x1.m1[gmbs] @m.x23.x0.m1[vth] @m.x23.x0.m1[vgsteff] @m.x23.x0.m1[vdsat] @m.x23.x0.m1[vdseff] @m.x23.x0.m1[isub] @m.x23.x0.m1[id] @m.x23.x0.m1[gm] @m.x23.x0.m1[gds] @m.x23.x0.m1[gmbs] @m.x23.x1.m1[vth] @m.x23.x1.m1[vgsteff] @m.x23.x1.m1[vdsat] @m.x23.x1.m1[vdseff] @m.x23.x1.m1[isub] @m.x23.x1.m1[id] @m.x23.x1.m1[gm] @m.x23.x1.m1[gds] @m.x23.x1.m1[gmbs]
* open diode: sky130_fd_pr__nfet_20v0_nvt dndrain2
* reltol: 1e-3
