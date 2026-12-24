* The pinned sky130 `pfet_20v0` device at the `tt` corner and -40 C: the third step of
* the body of the default grid of docs/models.md at the default geometry of the
* `device-oracle` catalogue, its fixed size, the full reverse body bias of the supply.
* The gate in 13 steps from 0 V to the supply and the drain in 4 steps from a quarter
* of it, the step of 0 V left out as on the grid deck; the drain, then the gate; 52 instances.
* The library gives the device in discrete corner files, which the deck includes beside
* the entry point. Beyond a body bias of half the supply the diode `dnw2` at the node
* next to the MOSFET conducts past its breakdown of 31 V, and its current through the
* drift resistor lowers the drain of the MOSFET, at the `tt` corner and 27 C by 1.07 V
* at `Vbs = +12 V` and by 8.8 V at `Vbs = +20 V` with the drain at the supply. At the
* instances it conducts, which differ by corner and temperature, a
* `* drain node:` line gives the drain of the MOSFET as the oracle solved it, above its
* source port, and the comparison evaluates the MOSFET there; everywhere else the
* model-card reader follows the wrapper's drift resistor and the comparison solves the
* drain it reads by the secant method, as on the grid deck.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin
* and evaluates the bin's expressions and geometry terms.
* The nine quantities use the docs/models.md tolerance and floors. The deck needs
* `CAPSAICIN_PDK_SKY130` and is skipped without it.
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/pfet_20v0/sky130_fd_pr__pfet_20v0__tt_discrete.corner.spice"
* open diode: sky130_fd_pr__pfet_20v0 dnw2
.temp -40
* drain node: m.x27.m1 -1.11070399413922e+01
* drain node: m.x28.m1 -1.11070399413992e+01
* drain node: m.x29.m1 -1.11015012392347e+01
* drain node: m.x30.m1 -1.10538360501673e+01
* drain node: m.x31.m1 -1.09993994253804e+01
* drain node: m.x32.m1 -1.09324805679356e+01
* drain node: m.x40.m1 -1.13045274707018e+01
* drain node: m.x41.m1 -1.13045274707018e+01
* drain node: m.x42.m1 -1.12993713091765e+01
* drain node: m.x43.m1 -1.12558891758582e+01
* drain node: m.x44.m1 -1.12093581319647e+01
* drain node: m.x45.m1 -1.11635513064594e+01
* drain node: m.x46.m1 -1.11188978688207e+01
* drain node: m.x47.m1 -1.10757124366404e+01
* drain node: m.x48.m1 -1.10351312713174e+01
* drain node: m.x49.m1 -1.10050919500959e+01
* drain node: m.x50.m1 -1.09964900507585e+01
* drain node: m.x51.m1 -1.09935623876839e+01
* drain node: m.x52.m1 -1.09940147559672e+01
* observe: @m.x1.m1[vth] @m.x1.m1[vgsteff] @m.x1.m1[vdsat] @m.x1.m1[vdseff] @m.x1.m1[isub] @m.x1.m1[id] @m.x1.m1[gm] @m.x1.m1[gds] @m.x1.m1[gmbs] @m.x2.m1[vth] @m.x2.m1[vgsteff] @m.x2.m1[vdsat] @m.x2.m1[vdseff] @m.x2.m1[isub] @m.x2.m1[id] @m.x2.m1[gm] @m.x2.m1[gds] @m.x2.m1[gmbs] @m.x3.m1[vth] @m.x3.m1[vgsteff] @m.x3.m1[vdsat] @m.x3.m1[vdseff] @m.x3.m1[isub] @m.x3.m1[id] @m.x3.m1[gm] @m.x3.m1[gds] @m.x3.m1[gmbs] @m.x4.m1[vth] @m.x4.m1[vgsteff] @m.x4.m1[vdsat] @m.x4.m1[vdseff] @m.x4.m1[isub] @m.x4.m1[id] @m.x4.m1[gm] @m.x4.m1[gds] @m.x4.m1[gmbs] @m.x5.m1[vth] @m.x5.m1[vgsteff] @m.x5.m1[vdsat] @m.x5.m1[vdseff] @m.x5.m1[isub] @m.x5.m1[id] @m.x5.m1[gm] @m.x5.m1[gds] @m.x5.m1[gmbs] @m.x6.m1[vth] @m.x6.m1[vgsteff] @m.x6.m1[vdsat] @m.x6.m1[vdseff] @m.x6.m1[isub] @m.x6.m1[id] @m.x6.m1[gm] @m.x6.m1[gds] @m.x6.m1[gmbs] @m.x7.m1[vth] @m.x7.m1[vgsteff] @m.x7.m1[vdsat] @m.x7.m1[vdseff] @m.x7.m1[isub] @m.x7.m1[id] @m.x7.m1[gm] @m.x7.m1[gds] @m.x7.m1[gmbs] @m.x8.m1[vth] @m.x8.m1[vgsteff] @m.x8.m1[vdsat] @m.x8.m1[vdseff] @m.x8.m1[isub] @m.x8.m1[id] @m.x8.m1[gm] @m.x8.m1[gds] @m.x8.m1[gmbs] @m.x9.m1[vth] @m.x9.m1[vgsteff] @m.x9.m1[vdsat] @m.x9.m1[vdseff] @m.x9.m1[isub] @m.x9.m1[id] @m.x9.m1[gm] @m.x9.m1[gds] @m.x9.m1[gmbs] @m.x10.m1[vth] @m.x10.m1[vgsteff] @m.x10.m1[vdsat] @m.x10.m1[vdseff] @m.x10.m1[isub] @m.x10.m1[id] @m.x10.m1[gm] @m.x10.m1[gds] @m.x10.m1[gmbs] @m.x11.m1[vth] @m.x11.m1[vgsteff] @m.x11.m1[vdsat] @m.x11.m1[vdseff] @m.x11.m1[isub] @m.x11.m1[id] @m.x11.m1[gm] @m.x11.m1[gds] @m.x11.m1[gmbs] @m.x12.m1[vth] @m.x12.m1[vgsteff] @m.x12.m1[vdsat] @m.x12.m1[vdseff] @m.x12.m1[isub] @m.x12.m1[id] @m.x12.m1[gm] @m.x12.m1[gds] @m.x12.m1[gmbs] @m.x13.m1[vth] @m.x13.m1[vgsteff] @m.x13.m1[vdsat] @m.x13.m1[vdseff] @m.x13.m1[isub] @m.x13.m1[id] @m.x13.m1[gm] @m.x13.m1[gds] @m.x13.m1[gmbs] @m.x14.m1[vth] @m.x14.m1[vgsteff] @m.x14.m1[vdsat] @m.x14.m1[vdseff] @m.x14.m1[isub] @m.x14.m1[id] @m.x14.m1[gm] @m.x14.m1[gds] @m.x14.m1[gmbs] @m.x15.m1[vth] @m.x15.m1[vgsteff] @m.x15.m1[vdsat] @m.x15.m1[vdseff] @m.x15.m1[isub] @m.x15.m1[id] @m.x15.m1[gm] @m.x15.m1[gds] @m.x15.m1[gmbs] @m.x16.m1[vth] @m.x16.m1[vgsteff] @m.x16.m1[vdsat] @m.x16.m1[vdseff] @m.x16.m1[isub] @m.x16.m1[id] @m.x16.m1[gm] @m.x16.m1[gds] @m.x16.m1[gmbs] @m.x17.m1[vth] @m.x17.m1[vgsteff] @m.x17.m1[vdsat] @m.x17.m1[vdseff] @m.x17.m1[isub] @m.x17.m1[id] @m.x17.m1[gm] @m.x17.m1[gds] @m.x17.m1[gmbs] @m.x18.m1[vth] @m.x18.m1[vgsteff] @m.x18.m1[vdsat] @m.x18.m1[vdseff] @m.x18.m1[isub] @m.x18.m1[id] @m.x18.m1[gm] @m.x18.m1[gds] @m.x18.m1[gmbs] @m.x19.m1[vth] @m.x19.m1[vgsteff] @m.x19.m1[vdsat] @m.x19.m1[vdseff] @m.x19.m1[isub] @m.x19.m1[id] @m.x19.m1[gm] @m.x19.m1[gds] @m.x19.m1[gmbs] @m.x20.m1[vth] @m.x20.m1[vgsteff] @m.x20.m1[vdsat] @m.x20.m1[vdseff] @m.x20.m1[isub] @m.x20.m1[id] @m.x20.m1[gm] @m.x20.m1[gds] @m.x20.m1[gmbs] @m.x21.m1[vth] @m.x21.m1[vgsteff] @m.x21.m1[vdsat] @m.x21.m1[vdseff] @m.x21.m1[isub] @m.x21.m1[id] @m.x21.m1[gm] @m.x21.m1[gds] @m.x21.m1[gmbs] @m.x22.m1[vth] @m.x22.m1[vgsteff] @m.x22.m1[vdsat] @m.x22.m1[vdseff] @m.x22.m1[isub] @m.x22.m1[id] @m.x22.m1[gm] @m.x22.m1[gds] @m.x22.m1[gmbs] @m.x23.m1[vth] @m.x23.m1[vgsteff] @m.x23.m1[vdsat] @m.x23.m1[vdseff] @m.x23.m1[isub] @m.x23.m1[id] @m.x23.m1[gm] @m.x23.m1[gds] @m.x23.m1[gmbs] @m.x24.m1[vth] @m.x24.m1[vgsteff] @m.x24.m1[vdsat] @m.x24.m1[vdseff] @m.x24.m1[isub] @m.x24.m1[id] @m.x24.m1[gm] @m.x24.m1[gds] @m.x24.m1[gmbs] @m.x25.m1[vth] @m.x25.m1[vgsteff] @m.x25.m1[vdsat] @m.x25.m1[vdseff] @m.x25.m1[isub] @m.x25.m1[id] @m.x25.m1[gm] @m.x25.m1[gds] @m.x25.m1[gmbs] @m.x26.m1[vth] @m.x26.m1[vgsteff] @m.x26.m1[vdsat] @m.x26.m1[vdseff] @m.x26.m1[isub] @m.x26.m1[id] @m.x26.m1[gm] @m.x26.m1[gds] @m.x26.m1[gmbs] @m.x27.m1[vth] @m.x27.m1[vgsteff] @m.x27.m1[vdsat] @m.x27.m1[vdseff] @m.x27.m1[isub] @m.x27.m1[id] @m.x27.m1[gm] @m.x27.m1[gds] @m.x27.m1[gmbs] @m.x28.m1[vth] @m.x28.m1[vgsteff] @m.x28.m1[vdsat] @m.x28.m1[vdseff] @m.x28.m1[isub] @m.x28.m1[id] @m.x28.m1[gm] @m.x28.m1[gds] @m.x28.m1[gmbs] @m.x29.m1[vth] @m.x29.m1[vgsteff] @m.x29.m1[vdsat] @m.x29.m1[vdseff] @m.x29.m1[isub] @m.x29.m1[id] @m.x29.m1[gm] @m.x29.m1[gds] @m.x29.m1[gmbs] @m.x30.m1[vth] @m.x30.m1[vgsteff] @m.x30.m1[vdsat] @m.x30.m1[vdseff] @m.x30.m1[isub] @m.x30.m1[id] @m.x30.m1[gm] @m.x30.m1[gds] @m.x30.m1[gmbs] @m.x31.m1[vth] @m.x31.m1[vgsteff] @m.x31.m1[vdsat] @m.x31.m1[vdseff] @m.x31.m1[isub] @m.x31.m1[id] @m.x31.m1[gm] @m.x31.m1[gds] @m.x31.m1[gmbs] @m.x32.m1[vth] @m.x32.m1[vgsteff] @m.x32.m1[vdsat] @m.x32.m1[vdseff] @m.x32.m1[isub] @m.x32.m1[id] @m.x32.m1[gm] @m.x32.m1[gds] @m.x32.m1[gmbs] @m.x33.m1[vth] @m.x33.m1[vgsteff] @m.x33.m1[vdsat] @m.x33.m1[vdseff] @m.x33.m1[isub] @m.x33.m1[id] @m.x33.m1[gm] @m.x33.m1[gds] @m.x33.m1[gmbs] @m.x34.m1[vth] @m.x34.m1[vgsteff] @m.x34.m1[vdsat] @m.x34.m1[vdseff] @m.x34.m1[isub] @m.x34.m1[id] @m.x34.m1[gm] @m.x34.m1[gds] @m.x34.m1[gmbs] @m.x35.m1[vth] @m.x35.m1[vgsteff] @m.x35.m1[vdsat] @m.x35.m1[vdseff] @m.x35.m1[isub] @m.x35.m1[id] @m.x35.m1[gm] @m.x35.m1[gds] @m.x35.m1[gmbs] @m.x36.m1[vth] @m.x36.m1[vgsteff] @m.x36.m1[vdsat] @m.x36.m1[vdseff] @m.x36.m1[isub] @m.x36.m1[id] @m.x36.m1[gm] @m.x36.m1[gds] @m.x36.m1[gmbs] @m.x37.m1[vth] @m.x37.m1[vgsteff] @m.x37.m1[vdsat] @m.x37.m1[vdseff] @m.x37.m1[isub] @m.x37.m1[id] @m.x37.m1[gm] @m.x37.m1[gds] @m.x37.m1[gmbs] @m.x38.m1[vth] @m.x38.m1[vgsteff] @m.x38.m1[vdsat] @m.x38.m1[vdseff] @m.x38.m1[isub] @m.x38.m1[id] @m.x38.m1[gm] @m.x38.m1[gds] @m.x38.m1[gmbs] @m.x39.m1[vth] @m.x39.m1[vgsteff] @m.x39.m1[vdsat] @m.x39.m1[vdseff] @m.x39.m1[isub] @m.x39.m1[id] @m.x39.m1[gm] @m.x39.m1[gds] @m.x39.m1[gmbs] @m.x40.m1[vth] @m.x40.m1[vgsteff] @m.x40.m1[vdsat] @m.x40.m1[vdseff] @m.x40.m1[isub] @m.x40.m1[id] @m.x40.m1[gm] @m.x40.m1[gds] @m.x40.m1[gmbs] @m.x41.m1[vth] @m.x41.m1[vgsteff] @m.x41.m1[vdsat] @m.x41.m1[vdseff] @m.x41.m1[isub] @m.x41.m1[id] @m.x41.m1[gm] @m.x41.m1[gds] @m.x41.m1[gmbs] @m.x42.m1[vth] @m.x42.m1[vgsteff] @m.x42.m1[vdsat] @m.x42.m1[vdseff] @m.x42.m1[isub] @m.x42.m1[id] @m.x42.m1[gm] @m.x42.m1[gds] @m.x42.m1[gmbs] @m.x43.m1[vth] @m.x43.m1[vgsteff] @m.x43.m1[vdsat] @m.x43.m1[vdseff] @m.x43.m1[isub] @m.x43.m1[id] @m.x43.m1[gm] @m.x43.m1[gds] @m.x43.m1[gmbs] @m.x44.m1[vth] @m.x44.m1[vgsteff] @m.x44.m1[vdsat] @m.x44.m1[vdseff] @m.x44.m1[isub] @m.x44.m1[id] @m.x44.m1[gm] @m.x44.m1[gds] @m.x44.m1[gmbs] @m.x45.m1[vth] @m.x45.m1[vgsteff] @m.x45.m1[vdsat] @m.x45.m1[vdseff] @m.x45.m1[isub] @m.x45.m1[id] @m.x45.m1[gm] @m.x45.m1[gds] @m.x45.m1[gmbs] @m.x46.m1[vth] @m.x46.m1[vgsteff] @m.x46.m1[vdsat] @m.x46.m1[vdseff] @m.x46.m1[isub] @m.x46.m1[id] @m.x46.m1[gm] @m.x46.m1[gds] @m.x46.m1[gmbs] @m.x47.m1[vth] @m.x47.m1[vgsteff] @m.x47.m1[vdsat] @m.x47.m1[vdseff] @m.x47.m1[isub] @m.x47.m1[id] @m.x47.m1[gm] @m.x47.m1[gds] @m.x47.m1[gmbs] @m.x48.m1[vth] @m.x48.m1[vgsteff] @m.x48.m1[vdsat] @m.x48.m1[vdseff] @m.x48.m1[isub] @m.x48.m1[id] @m.x48.m1[gm] @m.x48.m1[gds] @m.x48.m1[gmbs] @m.x49.m1[vth] @m.x49.m1[vgsteff] @m.x49.m1[vdsat] @m.x49.m1[vdseff] @m.x49.m1[isub] @m.x49.m1[id] @m.x49.m1[gm] @m.x49.m1[gds] @m.x49.m1[gmbs] @m.x50.m1[vth] @m.x50.m1[vgsteff] @m.x50.m1[vdsat] @m.x50.m1[vdseff] @m.x50.m1[isub] @m.x50.m1[id] @m.x50.m1[gm] @m.x50.m1[gds] @m.x50.m1[gmbs] @m.x51.m1[vth] @m.x51.m1[vgsteff] @m.x51.m1[vdsat] @m.x51.m1[vdseff] @m.x51.m1[isub] @m.x51.m1[id] @m.x51.m1[gm] @m.x51.m1[gds] @m.x51.m1[gmbs] @m.x52.m1[vth] @m.x52.m1[vgsteff] @m.x52.m1[vdsat] @m.x52.m1[vdseff] @m.x52.m1[isub] @m.x52.m1[id] @m.x52.m1[gm] @m.x52.m1[gds] @m.x52.m1[gmbs]
x1 d1 g1 0 b1 sky130_fd_pr__pfet_20v0
vd1 d1 0 -5
vg1 g1 0 0
vb1 b1 0 20
x2 d2 g2 0 b2 sky130_fd_pr__pfet_20v0
vd2 d2 0 -5
vg2 g2 0 -1.666666667
vb2 b2 0 20
x3 d3 g3 0 b3 sky130_fd_pr__pfet_20v0
vd3 d3 0 -5
vg3 g3 0 -3.333333333
vb3 b3 0 20
x4 d4 g4 0 b4 sky130_fd_pr__pfet_20v0
vd4 d4 0 -5
vg4 g4 0 -5
vb4 b4 0 20
x5 d5 g5 0 b5 sky130_fd_pr__pfet_20v0
vd5 d5 0 -5
vg5 g5 0 -6.666666667
vb5 b5 0 20
x6 d6 g6 0 b6 sky130_fd_pr__pfet_20v0
vd6 d6 0 -5
vg6 g6 0 -8.333333333
vb6 b6 0 20
x7 d7 g7 0 b7 sky130_fd_pr__pfet_20v0
vd7 d7 0 -5
vg7 g7 0 -10
vb7 b7 0 20
x8 d8 g8 0 b8 sky130_fd_pr__pfet_20v0
vd8 d8 0 -5
vg8 g8 0 -11.666666667
vb8 b8 0 20
x9 d9 g9 0 b9 sky130_fd_pr__pfet_20v0
vd9 d9 0 -5
vg9 g9 0 -13.333333333
vb9 b9 0 20
x10 d10 g10 0 b10 sky130_fd_pr__pfet_20v0
vd10 d10 0 -5
vg10 g10 0 -15
vb10 b10 0 20
x11 d11 g11 0 b11 sky130_fd_pr__pfet_20v0
vd11 d11 0 -5
vg11 g11 0 -16.666666667
vb11 b11 0 20
x12 d12 g12 0 b12 sky130_fd_pr__pfet_20v0
vd12 d12 0 -5
vg12 g12 0 -18.333333333
vb12 b12 0 20
x13 d13 g13 0 b13 sky130_fd_pr__pfet_20v0
vd13 d13 0 -5
vg13 g13 0 -20
vb13 b13 0 20
x14 d14 g14 0 b14 sky130_fd_pr__pfet_20v0
vd14 d14 0 -10
vg14 g14 0 0
vb14 b14 0 20
x15 d15 g15 0 b15 sky130_fd_pr__pfet_20v0
vd15 d15 0 -10
vg15 g15 0 -1.666666667
vb15 b15 0 20
x16 d16 g16 0 b16 sky130_fd_pr__pfet_20v0
vd16 d16 0 -10
vg16 g16 0 -3.333333333
vb16 b16 0 20
x17 d17 g17 0 b17 sky130_fd_pr__pfet_20v0
vd17 d17 0 -10
vg17 g17 0 -5
vb17 b17 0 20
x18 d18 g18 0 b18 sky130_fd_pr__pfet_20v0
vd18 d18 0 -10
vg18 g18 0 -6.666666667
vb18 b18 0 20
x19 d19 g19 0 b19 sky130_fd_pr__pfet_20v0
vd19 d19 0 -10
vg19 g19 0 -8.333333333
vb19 b19 0 20
x20 d20 g20 0 b20 sky130_fd_pr__pfet_20v0
vd20 d20 0 -10
vg20 g20 0 -10
vb20 b20 0 20
x21 d21 g21 0 b21 sky130_fd_pr__pfet_20v0
vd21 d21 0 -10
vg21 g21 0 -11.666666667
vb21 b21 0 20
x22 d22 g22 0 b22 sky130_fd_pr__pfet_20v0
vd22 d22 0 -10
vg22 g22 0 -13.333333333
vb22 b22 0 20
x23 d23 g23 0 b23 sky130_fd_pr__pfet_20v0
vd23 d23 0 -10
vg23 g23 0 -15
vb23 b23 0 20
x24 d24 g24 0 b24 sky130_fd_pr__pfet_20v0
vd24 d24 0 -10
vg24 g24 0 -16.666666667
vb24 b24 0 20
x25 d25 g25 0 b25 sky130_fd_pr__pfet_20v0
vd25 d25 0 -10
vg25 g25 0 -18.333333333
vb25 b25 0 20
x26 d26 g26 0 b26 sky130_fd_pr__pfet_20v0
vd26 d26 0 -10
vg26 g26 0 -20
vb26 b26 0 20
x27 d27 g27 0 b27 sky130_fd_pr__pfet_20v0
vd27 d27 0 -15
vg27 g27 0 0
vb27 b27 0 20
x28 d28 g28 0 b28 sky130_fd_pr__pfet_20v0
vd28 d28 0 -15
vg28 g28 0 -1.666666667
vb28 b28 0 20
x29 d29 g29 0 b29 sky130_fd_pr__pfet_20v0
vd29 d29 0 -15
vg29 g29 0 -3.333333333
vb29 b29 0 20
x30 d30 g30 0 b30 sky130_fd_pr__pfet_20v0
vd30 d30 0 -15
vg30 g30 0 -5
vb30 b30 0 20
x31 d31 g31 0 b31 sky130_fd_pr__pfet_20v0
vd31 d31 0 -15
vg31 g31 0 -6.666666667
vb31 b31 0 20
x32 d32 g32 0 b32 sky130_fd_pr__pfet_20v0
vd32 d32 0 -15
vg32 g32 0 -8.333333333
vb32 b32 0 20
x33 d33 g33 0 b33 sky130_fd_pr__pfet_20v0
vd33 d33 0 -15
vg33 g33 0 -10
vb33 b33 0 20
x34 d34 g34 0 b34 sky130_fd_pr__pfet_20v0
vd34 d34 0 -15
vg34 g34 0 -11.666666667
vb34 b34 0 20
x35 d35 g35 0 b35 sky130_fd_pr__pfet_20v0
vd35 d35 0 -15
vg35 g35 0 -13.333333333
vb35 b35 0 20
x36 d36 g36 0 b36 sky130_fd_pr__pfet_20v0
vd36 d36 0 -15
vg36 g36 0 -15
vb36 b36 0 20
x37 d37 g37 0 b37 sky130_fd_pr__pfet_20v0
vd37 d37 0 -15
vg37 g37 0 -16.666666667
vb37 b37 0 20
x38 d38 g38 0 b38 sky130_fd_pr__pfet_20v0
vd38 d38 0 -15
vg38 g38 0 -18.333333333
vb38 b38 0 20
x39 d39 g39 0 b39 sky130_fd_pr__pfet_20v0
vd39 d39 0 -15
vg39 g39 0 -20
vb39 b39 0 20
x40 d40 g40 0 b40 sky130_fd_pr__pfet_20v0
vd40 d40 0 -20
vg40 g40 0 0
vb40 b40 0 20
x41 d41 g41 0 b41 sky130_fd_pr__pfet_20v0
vd41 d41 0 -20
vg41 g41 0 -1.666666667
vb41 b41 0 20
x42 d42 g42 0 b42 sky130_fd_pr__pfet_20v0
vd42 d42 0 -20
vg42 g42 0 -3.333333333
vb42 b42 0 20
x43 d43 g43 0 b43 sky130_fd_pr__pfet_20v0
vd43 d43 0 -20
vg43 g43 0 -5
vb43 b43 0 20
x44 d44 g44 0 b44 sky130_fd_pr__pfet_20v0
vd44 d44 0 -20
vg44 g44 0 -6.666666667
vb44 b44 0 20
x45 d45 g45 0 b45 sky130_fd_pr__pfet_20v0
vd45 d45 0 -20
vg45 g45 0 -8.333333333
vb45 b45 0 20
x46 d46 g46 0 b46 sky130_fd_pr__pfet_20v0
vd46 d46 0 -20
vg46 g46 0 -10
vb46 b46 0 20
x47 d47 g47 0 b47 sky130_fd_pr__pfet_20v0
vd47 d47 0 -20
vg47 g47 0 -11.666666667
vb47 b47 0 20
x48 d48 g48 0 b48 sky130_fd_pr__pfet_20v0
vd48 d48 0 -20
vg48 g48 0 -13.333333333
vb48 b48 0 20
x49 d49 g49 0 b49 sky130_fd_pr__pfet_20v0
vd49 d49 0 -20
vg49 g49 0 -15
vb49 b49 0 20
x50 d50 g50 0 b50 sky130_fd_pr__pfet_20v0
vd50 d50 0 -20
vg50 g50 0 -16.666666667
vb50 b50 0 20
x51 d51 g51 0 b51 sky130_fd_pr__pfet_20v0
vd51 d51 0 -20
vg51 g51 0 -18.333333333
vb51 b51 0 20
x52 d52 g52 0 b52 sky130_fd_pr__pfet_20v0
vd52 d52 0 -20
vg52 g52 0 -20
vb52 b52 0 20
