* The pinned sky130 reverse-isolated n-channel 20 V device `nfet_20v0_reverse_iso` at the `wafer` corner and 27 C: the
* MOSFET of an earlier card, 30 um by 1.5 um, behind the drift resistor of a wrapper with a fifth port, `sub`, that
* reaches the substrate diode alone; the deck ties it to the source (docs/bsim4.md, the sky130 20 V devices). Two
* diodes are left out: the one at the internal drain node and the one from the substrate port to the drain port.
* The library loads the wrapper through the corner files of the base device `nfet_20v0`, which include the isolated
* device, which includes this wrapper in turn, and set the corner's deltas of its card; the wrapper's own include of
* the diode models is commented out, so the deck includes them. The device has no corner file of its own.
* The entry point, which has no section for the `leak` and `wafer` corners, is read for the global parameters its
* includes need alone. The wrapper's drift resistor reads the voltage between the drain and the source port, between
* the gate and the source, between the bulk and the source, and at its own node next to the MOSFET, with the circuit
* temperature and the fingers as its multiplier. The model-card reader (`capsaicin-modelcard`) follows it, names the
* node next to the MOSFET `SeriesResistance::TERMINAL` and keeps the temperature of its parameters; the comparison
* takes its value at the biases of the previous solve and finds the drain it reads by the secant method. The MOSFET
* inside the wrapper is `m1`. The instance's `w` and `l` do not reach the MOSFET, whose size the wrapper fixes, so the
* deck holds biases alone.
* The card takes a negative `prwg`, which its parameter check sets to zero at the geometry of every call, the one the
* wrapper fixes: the comparison confirms that check for a library deck as for a flat one, from the MOSFETs the deck
* resolves. Away from the card's `tnom` of 30 C the temperature coefficient of the series resistance takes `rdswmin`
* below zero, and the oracle sets it to zero on this checked card at the one geometry it sets the model up at; the
* core does the same where that check is confirmed.
* With `alpha0 = 5e-5` the substrate current reaches 7.4 mA at 125 C on the instance whose bulk is 10 V reverse and
* lifts the intrinsic body there: the solve of the body brackets its root, as the current rises and then falls as the
* body rises, and the solve of the drain steps back from the trial biases the core refuses.
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__wafer_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/models/parasitics/sky130_fd_pr__model__parasitic__diode_pw2dn__extended_drain.model.spice"
.include "$CAPSAICIN_PDK_SKY130/models/parasitics/sky130_fd_pr__model__parasitic__diode_ps2dn__extended_drain.model.spice"
.temp 27
x1 d1 g1 0 b1 sub1 sky130_fd_pr__nfet_20v0_reverse_iso
vs1 sub1 0 0
vd1 d1 0 0.5
vg1 g1 0 20
vb1 b1 0 0
x2 d2 g2 0 b2 sub2 sky130_fd_pr__nfet_20v0_reverse_iso
vs2 sub2 0 0
vd2 d2 0 20
vg2 g2 0 20
vb2 b2 0 0
x3 d3 g3 0 b3 sub3 sky130_fd_pr__nfet_20v0_reverse_iso
vs3 sub3 0 0
vd3 d3 0 20
vg3 g3 0 10
vb3 b3 0 0
x4 d4 g4 0 b4 sub4 sky130_fd_pr__nfet_20v0_reverse_iso
vs4 sub4 0 0
vd4 d4 0 20
vg4 g4 0 10
vb4 b4 0 -10
x5 d5 g5 0 b5 sub5 sky130_fd_pr__nfet_20v0_reverse_iso
vs5 sub5 0 0
vd5 d5 0 10
vg5 g5 0 10
vb5 b5 0 0.3
x6 d6 g6 0 b6 sub6 sky130_fd_pr__nfet_20v0_reverse_iso
vs6 sub6 0 0
vd6 d6 0 20
vg6 g6 0 0
vb6 b6 0 0
x7 d7 g7 0 b7 sub7 sky130_fd_pr__nfet_20v0_reverse_iso
vs7 sub7 0 0
vd7 d7 0 10
vg7 g7 0 0.5
vb7 b7 0 0
x8 d8 g8 0 b8 sub8 sky130_fd_pr__nfet_20v0_reverse_iso
vs8 sub8 0 0
vd8 d8 0 10
vg8 g8 0 15
vb8 b8 0 0
x9 d9 g9 0 b9 sub9 sky130_fd_pr__nfet_20v0_reverse_iso
vs9 sub9 0 0
vd9 d9 0 20
vg9 g9 0 10
vb9 b9 0 -5
x10 d10 g10 0 b10 sub10 sky130_fd_pr__nfet_20v0_reverse_iso
vs10 sub10 0 0
vd10 d10 0 5
vg10 g10 0 5
vb10 b10 0 0
x11 d11 g11 0 b11 sub11 sky130_fd_pr__nfet_20v0_reverse_iso
vs11 sub11 0 0
vd11 d11 0 15
vg11 g11 0 15
vb11 b11 0 0
x12 d12 g12 0 b12 sub12 sky130_fd_pr__nfet_20v0_reverse_iso
vs12 sub12 0 0
vd12 d12 0 20
vg12 g12 0 5
vb12 b12 0 0
x13 d13 g13 0 b13 sub13 sky130_fd_pr__nfet_20v0_reverse_iso
vs13 sub13 0 0
vd13 d13 0 1
vg13 g13 0 10
vb13 b13 0 0
x14 d14 g14 0 b14 sub14 sky130_fd_pr__nfet_20v0_reverse_iso
vs14 sub14 0 0
vd14 d14 0 2.5
vg14 g14 0 2.5
vb14 b14 0 0
x15 d15 g15 0 b15 sub15 sky130_fd_pr__nfet_20v0_reverse_iso
vs15 sub15 0 0
vd15 d15 0 20
vg15 g15 0 15
vb15 b15 0 -2.5
x16 d16 g16 0 b16 sub16 sky130_fd_pr__nfet_20v0_reverse_iso
vs16 sub16 0 0
vd16 d16 0 20
vg16 g16 0 12.5
vb16 b16 0 0.3
x17 d17 g17 0 b17 sub17 sky130_fd_pr__nfet_20v0_reverse_iso
vs17 sub17 0 0
vd17 d17 0 -0.1
vg17 g17 0 20
vb17 b17 0 0
x18 d18 g18 0 b18 sub18 sky130_fd_pr__nfet_20v0_reverse_iso
vs18 sub18 0 0
vd18 d18 0 -0.1
vg18 g18 0 10
vb18 b18 0 0
x19 d19 g19 0 b19 sub19 sky130_fd_pr__nfet_20v0_reverse_iso m=2
vs19 sub19 0 0
vd19 d19 0 20
vg19 g19 0 10
vb19 b19 0 0
x20 d20 g20 0 b20 sub20 sky130_fd_pr__nfet_20v0_reverse_iso m=3
vs20 sub20 0 0
vd20 d20 0 10
vg20 g20 0 15
vb20 b20 0 0
x21 d21 g21 0 b21 sub21 sky130_fd_pr__nfet_20v0_reverse_iso m=10
vs21 sub21 0 0
vd21 d21 0 20
vg21 g21 0 20
vb21 b21 0 0
x22 d22 g22 0 b22 sub22 sky130_fd_pr__nfet_20v0_reverse_iso
vs22 sub22 0 0
vd22 d22 0 17.5
vg22 g22 0 7.5
vb22 b22 0 0
x23 d23 g23 0 b23 sub23 sky130_fd_pr__nfet_20v0_reverse_iso
vs23 sub23 0 0
vd23 d23 0 0.25
vg23 g23 0 20
vb23 b23 0 0
* observe: @m.x1.m1[vth] @m.x1.m1[vgsteff] @m.x1.m1[vdsat] @m.x1.m1[vdseff] @m.x1.m1[isub] @m.x1.m1[id] @m.x1.m1[gm] @m.x1.m1[gds] @m.x1.m1[gmbs] @m.x2.m1[vth] @m.x2.m1[vgsteff] @m.x2.m1[vdsat] @m.x2.m1[vdseff] @m.x2.m1[isub] @m.x2.m1[id] @m.x2.m1[gm] @m.x2.m1[gds] @m.x2.m1[gmbs] @m.x3.m1[vth] @m.x3.m1[vgsteff] @m.x3.m1[vdsat] @m.x3.m1[vdseff] @m.x3.m1[isub] @m.x3.m1[id] @m.x3.m1[gm] @m.x3.m1[gds] @m.x3.m1[gmbs] @m.x4.m1[vth] @m.x4.m1[vgsteff] @m.x4.m1[vdsat] @m.x4.m1[vdseff] @m.x4.m1[isub] @m.x4.m1[id] @m.x4.m1[gm] @m.x4.m1[gds] @m.x4.m1[gmbs] @m.x5.m1[vth] @m.x5.m1[vgsteff] @m.x5.m1[vdsat] @m.x5.m1[vdseff] @m.x5.m1[isub] @m.x5.m1[id] @m.x5.m1[gm] @m.x5.m1[gds] @m.x5.m1[gmbs] @m.x6.m1[vth] @m.x6.m1[vgsteff] @m.x6.m1[vdsat] @m.x6.m1[vdseff] @m.x6.m1[isub] @m.x6.m1[id] @m.x6.m1[gm] @m.x6.m1[gds] @m.x6.m1[gmbs] @m.x7.m1[vth] @m.x7.m1[vgsteff] @m.x7.m1[vdsat] @m.x7.m1[vdseff] @m.x7.m1[isub] @m.x7.m1[id] @m.x7.m1[gm] @m.x7.m1[gds] @m.x7.m1[gmbs] @m.x8.m1[vth] @m.x8.m1[vgsteff] @m.x8.m1[vdsat] @m.x8.m1[vdseff] @m.x8.m1[isub] @m.x8.m1[id] @m.x8.m1[gm] @m.x8.m1[gds] @m.x8.m1[gmbs] @m.x9.m1[vth] @m.x9.m1[vgsteff] @m.x9.m1[vdsat] @m.x9.m1[vdseff] @m.x9.m1[isub] @m.x9.m1[id] @m.x9.m1[gm] @m.x9.m1[gds] @m.x9.m1[gmbs] @m.x10.m1[vth] @m.x10.m1[vgsteff] @m.x10.m1[vdsat] @m.x10.m1[vdseff] @m.x10.m1[isub] @m.x10.m1[id] @m.x10.m1[gm] @m.x10.m1[gds] @m.x10.m1[gmbs] @m.x11.m1[vth] @m.x11.m1[vgsteff] @m.x11.m1[vdsat] @m.x11.m1[vdseff] @m.x11.m1[isub] @m.x11.m1[id] @m.x11.m1[gm] @m.x11.m1[gds] @m.x11.m1[gmbs] @m.x12.m1[vth] @m.x12.m1[vgsteff] @m.x12.m1[vdsat] @m.x12.m1[vdseff] @m.x12.m1[isub] @m.x12.m1[id] @m.x12.m1[gm] @m.x12.m1[gds] @m.x12.m1[gmbs] @m.x13.m1[vth] @m.x13.m1[vgsteff] @m.x13.m1[vdsat] @m.x13.m1[vdseff] @m.x13.m1[isub] @m.x13.m1[id] @m.x13.m1[gm] @m.x13.m1[gds] @m.x13.m1[gmbs] @m.x14.m1[vth] @m.x14.m1[vgsteff] @m.x14.m1[vdsat] @m.x14.m1[vdseff] @m.x14.m1[isub] @m.x14.m1[id] @m.x14.m1[gm] @m.x14.m1[gds] @m.x14.m1[gmbs] @m.x15.m1[vth] @m.x15.m1[vgsteff] @m.x15.m1[vdsat] @m.x15.m1[vdseff] @m.x15.m1[isub] @m.x15.m1[id] @m.x15.m1[gm] @m.x15.m1[gds] @m.x15.m1[gmbs] @m.x16.m1[vth] @m.x16.m1[vgsteff] @m.x16.m1[vdsat] @m.x16.m1[vdseff] @m.x16.m1[isub] @m.x16.m1[id] @m.x16.m1[gm] @m.x16.m1[gds] @m.x16.m1[gmbs] @m.x17.m1[vth] @m.x17.m1[vgsteff] @m.x17.m1[vdsat] @m.x17.m1[vdseff] @m.x17.m1[isub] @m.x17.m1[id] @m.x17.m1[gm] @m.x17.m1[gds] @m.x17.m1[gmbs] @m.x18.m1[vth] @m.x18.m1[vgsteff] @m.x18.m1[vdsat] @m.x18.m1[vdseff] @m.x18.m1[isub] @m.x18.m1[id] @m.x18.m1[gm] @m.x18.m1[gds] @m.x18.m1[gmbs] @m.x19.m1[vth] @m.x19.m1[vgsteff] @m.x19.m1[vdsat] @m.x19.m1[vdseff] @m.x19.m1[isub] @m.x19.m1[id] @m.x19.m1[gm] @m.x19.m1[gds] @m.x19.m1[gmbs] @m.x20.m1[vth] @m.x20.m1[vgsteff] @m.x20.m1[vdsat] @m.x20.m1[vdseff] @m.x20.m1[isub] @m.x20.m1[id] @m.x20.m1[gm] @m.x20.m1[gds] @m.x20.m1[gmbs] @m.x21.m1[vth] @m.x21.m1[vgsteff] @m.x21.m1[vdsat] @m.x21.m1[vdseff] @m.x21.m1[isub] @m.x21.m1[id] @m.x21.m1[gm] @m.x21.m1[gds] @m.x21.m1[gmbs] @m.x22.m1[vth] @m.x22.m1[vgsteff] @m.x22.m1[vdsat] @m.x22.m1[vdseff] @m.x22.m1[isub] @m.x22.m1[id] @m.x22.m1[gm] @m.x22.m1[gds] @m.x22.m1[gmbs] @m.x23.m1[vth] @m.x23.m1[vgsteff] @m.x23.m1[vdsat] @m.x23.m1[vdseff] @m.x23.m1[isub] @m.x23.m1[id] @m.x23.m1[gm] @m.x23.m1[gds] @m.x23.m1[gmbs]
* open diode: sky130_fd_pr__nfet_20v0_reverse_iso dndrain2
* open diode: sky130_fd_pr__nfet_20v0_reverse_iso ddrnpsub
* reltol: 1e-3
