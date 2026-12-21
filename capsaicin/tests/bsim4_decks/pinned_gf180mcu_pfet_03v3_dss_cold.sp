* The pinned gf180mcu `pfet_03v3_dss` wrapper at the `typical` corner and -40 C: the 3.3 V p-channel
* card `pfet_03v3` behind a salicide-blocked diffusion on its drain and on its source
* (docs/bsim4.md, the pinned gf180mcu `_dss` FETs).
* Each block is a call to `pplus_u_m1`, a subcircuit of the library that holds one resistor between
* its two signal ports, `rb`, whose expression reads the circuit temperature, the width and the
* block length the call passes and the sheet resistance of the corner, with the voltage across
* itself at zero coefficients, and a junction diode from the bulk port to the port side, whose
* current runs between two ports and never reaches the MOSFET.
* The model-card reader (`capsaicin-modelcard`) follows each call as one resistor on the way, and
* the comparison solves the biases of the MOSFET behind them at the port biases and the temperature
* of the deck.
* The MOSFET inside the wrapper is `m0`.
* It holds 44 instances: the 28 instances of `pinned_gf180mcu_pfet_03v3.sp` and what the blocks add.
* The wrapper's default size, 10 um by 0.28 um, at saturation and at a low drain bias; a block of no
* length on the drain, on the source and on both, which the call gives `1e-15` m; a long block of 5
* um on the drain, where the drop is largest at a low drain bias; the narrowest width of the card at
* its shortest and at a longer length, where a block a finger wide has its largest resistance; a
* forward body bias of -0.3 V, which keeps the body junction's current, which crosses the source
* block, below the tolerance (at -0.5 V and -40 C it moves `vth` by `1.26e-3`);
* `m` of 2, which reaches the MOSFET and not the resistors, whose calls carry none, on its own and
* with two fingers; and two fingers, whose width the call passes whole.
* At the cold and hot temperatures the blocks' `1 + tc1 (T - 25) + tc2 (T - 25)^2` moves their
* resistance by -9 and +13 per cent, and at the corners their sheet resistance takes the corner's
* value.
* The nine quantities use the docs/models.md tolerance and floors.
* observe: @m.x1.m0[vth] @m.x1.m0[vgsteff] @m.x1.m0[vdsat] @m.x1.m0[vdseff] @m.x1.m0[isub] @m.x1.m0[id] @m.x1.m0[gm] @m.x1.m0[gds] @m.x1.m0[gmbs] @m.x2.m0[vth] @m.x2.m0[vgsteff] @m.x2.m0[vdsat] @m.x2.m0[vdseff] @m.x2.m0[isub] @m.x2.m0[id] @m.x2.m0[gm] @m.x2.m0[gds] @m.x2.m0[gmbs] @m.x3.m0[vth] @m.x3.m0[vgsteff] @m.x3.m0[vdsat] @m.x3.m0[vdseff] @m.x3.m0[isub] @m.x3.m0[id] @m.x3.m0[gm] @m.x3.m0[gds] @m.x3.m0[gmbs] @m.x4.m0[vth] @m.x4.m0[vgsteff] @m.x4.m0[vdsat] @m.x4.m0[vdseff] @m.x4.m0[isub] @m.x4.m0[id] @m.x4.m0[gm] @m.x4.m0[gds] @m.x4.m0[gmbs] @m.x5.m0[vth] @m.x5.m0[vgsteff] @m.x5.m0[vdsat] @m.x5.m0[vdseff] @m.x5.m0[isub] @m.x5.m0[id] @m.x5.m0[gm] @m.x5.m0[gds] @m.x5.m0[gmbs] @m.x6.m0[vth] @m.x6.m0[vgsteff] @m.x6.m0[vdsat] @m.x6.m0[vdseff] @m.x6.m0[isub] @m.x6.m0[id] @m.x6.m0[gm] @m.x6.m0[gds] @m.x6.m0[gmbs] @m.x7.m0[vth] @m.x7.m0[vgsteff] @m.x7.m0[vdsat] @m.x7.m0[vdseff] @m.x7.m0[isub] @m.x7.m0[id] @m.x7.m0[gm] @m.x7.m0[gds] @m.x7.m0[gmbs] @m.x8.m0[vth] @m.x8.m0[vgsteff] @m.x8.m0[vdsat] @m.x8.m0[vdseff] @m.x8.m0[isub] @m.x8.m0[id] @m.x8.m0[gm] @m.x8.m0[gds] @m.x8.m0[gmbs] @m.x9.m0[vth] @m.x9.m0[vgsteff] @m.x9.m0[vdsat] @m.x9.m0[vdseff] @m.x9.m0[isub] @m.x9.m0[id] @m.x9.m0[gm] @m.x9.m0[gds] @m.x9.m0[gmbs] @m.x10.m0[vth] @m.x10.m0[vgsteff] @m.x10.m0[vdsat] @m.x10.m0[vdseff] @m.x10.m0[isub] @m.x10.m0[id] @m.x10.m0[gm] @m.x10.m0[gds] @m.x10.m0[gmbs] @m.x11.m0[vth] @m.x11.m0[vgsteff] @m.x11.m0[vdsat] @m.x11.m0[vdseff] @m.x11.m0[isub] @m.x11.m0[id] @m.x11.m0[gm] @m.x11.m0[gds] @m.x11.m0[gmbs] @m.x12.m0[vth] @m.x12.m0[vgsteff] @m.x12.m0[vdsat] @m.x12.m0[vdseff] @m.x12.m0[isub] @m.x12.m0[id] @m.x12.m0[gm] @m.x12.m0[gds] @m.x12.m0[gmbs] @m.x13.m0[vth] @m.x13.m0[vgsteff] @m.x13.m0[vdsat] @m.x13.m0[vdseff] @m.x13.m0[isub] @m.x13.m0[id] @m.x13.m0[gm] @m.x13.m0[gds] @m.x13.m0[gmbs] @m.x14.m0[vth] @m.x14.m0[vgsteff] @m.x14.m0[vdsat] @m.x14.m0[vdseff] @m.x14.m0[isub] @m.x14.m0[id] @m.x14.m0[gm] @m.x14.m0[gds] @m.x14.m0[gmbs] @m.x15.m0[vth] @m.x15.m0[vgsteff] @m.x15.m0[vdsat] @m.x15.m0[vdseff] @m.x15.m0[isub] @m.x15.m0[id] @m.x15.m0[gm] @m.x15.m0[gds] @m.x15.m0[gmbs] @m.x16.m0[vth] @m.x16.m0[vgsteff] @m.x16.m0[vdsat] @m.x16.m0[vdseff] @m.x16.m0[isub] @m.x16.m0[id] @m.x16.m0[gm] @m.x16.m0[gds] @m.x16.m0[gmbs] @m.x17.m0[vth] @m.x17.m0[vgsteff] @m.x17.m0[vdsat] @m.x17.m0[vdseff] @m.x17.m0[isub] @m.x17.m0[id] @m.x17.m0[gm] @m.x17.m0[gds] @m.x17.m0[gmbs] @m.x18.m0[vth] @m.x18.m0[vgsteff] @m.x18.m0[vdsat] @m.x18.m0[vdseff] @m.x18.m0[isub] @m.x18.m0[id] @m.x18.m0[gm] @m.x18.m0[gds] @m.x18.m0[gmbs] @m.x19.m0[vth] @m.x19.m0[vgsteff] @m.x19.m0[vdsat] @m.x19.m0[vdseff] @m.x19.m0[isub] @m.x19.m0[id] @m.x19.m0[gm] @m.x19.m0[gds] @m.x19.m0[gmbs] @m.x20.m0[vth] @m.x20.m0[vgsteff] @m.x20.m0[vdsat] @m.x20.m0[vdseff] @m.x20.m0[isub] @m.x20.m0[id] @m.x20.m0[gm] @m.x20.m0[gds] @m.x20.m0[gmbs] @m.x21.m0[vth] @m.x21.m0[vgsteff] @m.x21.m0[vdsat] @m.x21.m0[vdseff] @m.x21.m0[isub] @m.x21.m0[id] @m.x21.m0[gm] @m.x21.m0[gds] @m.x21.m0[gmbs] @m.x22.m0[vth] @m.x22.m0[vgsteff] @m.x22.m0[vdsat] @m.x22.m0[vdseff] @m.x22.m0[isub] @m.x22.m0[id] @m.x22.m0[gm] @m.x22.m0[gds] @m.x22.m0[gmbs] @m.x23.m0[vth] @m.x23.m0[vgsteff] @m.x23.m0[vdsat] @m.x23.m0[vdseff] @m.x23.m0[isub] @m.x23.m0[id] @m.x23.m0[gm] @m.x23.m0[gds] @m.x23.m0[gmbs] @m.x24.m0[vth] @m.x24.m0[vgsteff] @m.x24.m0[vdsat] @m.x24.m0[vdseff] @m.x24.m0[isub] @m.x24.m0[id] @m.x24.m0[gm] @m.x24.m0[gds] @m.x24.m0[gmbs] @m.x25.m0[vth] @m.x25.m0[vgsteff] @m.x25.m0[vdsat] @m.x25.m0[vdseff] @m.x25.m0[isub] @m.x25.m0[id] @m.x25.m0[gm] @m.x25.m0[gds] @m.x25.m0[gmbs] @m.x26.m0[vth] @m.x26.m0[vgsteff] @m.x26.m0[vdsat] @m.x26.m0[vdseff] @m.x26.m0[isub] @m.x26.m0[id] @m.x26.m0[gm] @m.x26.m0[gds] @m.x26.m0[gmbs] @m.x27.m0[vth] @m.x27.m0[vgsteff] @m.x27.m0[vdsat] @m.x27.m0[vdseff] @m.x27.m0[isub] @m.x27.m0[id] @m.x27.m0[gm] @m.x27.m0[gds] @m.x27.m0[gmbs] @m.x28.m0[vth] @m.x28.m0[vgsteff] @m.x28.m0[vdsat] @m.x28.m0[vdseff] @m.x28.m0[isub] @m.x28.m0[id] @m.x28.m0[gm] @m.x28.m0[gds] @m.x28.m0[gmbs] @m.x29.m0[vth] @m.x29.m0[vgsteff] @m.x29.m0[vdsat] @m.x29.m0[vdseff] @m.x29.m0[isub] @m.x29.m0[id] @m.x29.m0[gm] @m.x29.m0[gds] @m.x29.m0[gmbs] @m.x30.m0[vth] @m.x30.m0[vgsteff] @m.x30.m0[vdsat] @m.x30.m0[vdseff] @m.x30.m0[isub] @m.x30.m0[id] @m.x30.m0[gm] @m.x30.m0[gds] @m.x30.m0[gmbs] @m.x31.m0[vth] @m.x31.m0[vgsteff] @m.x31.m0[vdsat] @m.x31.m0[vdseff] @m.x31.m0[isub] @m.x31.m0[id] @m.x31.m0[gm] @m.x31.m0[gds] @m.x31.m0[gmbs] @m.x32.m0[vth] @m.x32.m0[vgsteff] @m.x32.m0[vdsat] @m.x32.m0[vdseff] @m.x32.m0[isub] @m.x32.m0[id] @m.x32.m0[gm] @m.x32.m0[gds] @m.x32.m0[gmbs] @m.x33.m0[vth] @m.x33.m0[vgsteff] @m.x33.m0[vdsat] @m.x33.m0[vdseff] @m.x33.m0[isub] @m.x33.m0[id] @m.x33.m0[gm] @m.x33.m0[gds] @m.x33.m0[gmbs] @m.x34.m0[vth] @m.x34.m0[vgsteff] @m.x34.m0[vdsat] @m.x34.m0[vdseff] @m.x34.m0[isub] @m.x34.m0[id] @m.x34.m0[gm] @m.x34.m0[gds] @m.x34.m0[gmbs] @m.x35.m0[vth] @m.x35.m0[vgsteff] @m.x35.m0[vdsat] @m.x35.m0[vdseff] @m.x35.m0[isub] @m.x35.m0[id] @m.x35.m0[gm] @m.x35.m0[gds] @m.x35.m0[gmbs] @m.x36.m0[vth] @m.x36.m0[vgsteff] @m.x36.m0[vdsat] @m.x36.m0[vdseff] @m.x36.m0[isub] @m.x36.m0[id] @m.x36.m0[gm] @m.x36.m0[gds] @m.x36.m0[gmbs] @m.x37.m0[vth] @m.x37.m0[vgsteff] @m.x37.m0[vdsat] @m.x37.m0[vdseff] @m.x37.m0[isub] @m.x37.m0[id] @m.x37.m0[gm] @m.x37.m0[gds] @m.x37.m0[gmbs] @m.x38.m0[vth] @m.x38.m0[vgsteff] @m.x38.m0[vdsat] @m.x38.m0[vdseff] @m.x38.m0[isub] @m.x38.m0[id] @m.x38.m0[gm] @m.x38.m0[gds] @m.x38.m0[gmbs] @m.x39.m0[vth] @m.x39.m0[vgsteff] @m.x39.m0[vdsat] @m.x39.m0[vdseff] @m.x39.m0[isub] @m.x39.m0[id] @m.x39.m0[gm] @m.x39.m0[gds] @m.x39.m0[gmbs] @m.x40.m0[vth] @m.x40.m0[vgsteff] @m.x40.m0[vdsat] @m.x40.m0[vdseff] @m.x40.m0[isub] @m.x40.m0[id] @m.x40.m0[gm] @m.x40.m0[gds] @m.x40.m0[gmbs] @m.x41.m0[vth] @m.x41.m0[vgsteff] @m.x41.m0[vdsat] @m.x41.m0[vdseff] @m.x41.m0[isub] @m.x41.m0[id] @m.x41.m0[gm] @m.x41.m0[gds] @m.x41.m0[gmbs] @m.x42.m0[vth] @m.x42.m0[vgsteff] @m.x42.m0[vdsat] @m.x42.m0[vdseff] @m.x42.m0[isub] @m.x42.m0[id] @m.x42.m0[gm] @m.x42.m0[gds] @m.x42.m0[gmbs] @m.x43.m0[vth] @m.x43.m0[vgsteff] @m.x43.m0[vdsat] @m.x43.m0[vdseff] @m.x43.m0[isub] @m.x43.m0[id] @m.x43.m0[gm] @m.x43.m0[gds] @m.x43.m0[gmbs] @m.x44.m0[vth] @m.x44.m0[vgsteff] @m.x44.m0[vdsat] @m.x44.m0[vdseff] @m.x44.m0[isub] @m.x44.m0[id] @m.x44.m0[gm] @m.x44.m0[gds] @m.x44.m0[gmbs]
* reltol: 1e-3
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp -40
x1 d1 g1 0 b1 pfet_03v3_dss w=10u l=1u
vd1 d1 0 -0.1
vg1 g1 0 -0.5
vb1 b1 0 -0.0
x2 d2 g2 0 b2 pfet_03v3_dss w=10u l=1u
vd2 d2 0 -3.3
vg2 g2 0 -0.5
vb2 b2 0 -0.0
x3 d3 g3 0 b3 pfet_03v3_dss w=10u l=1u
vd3 d3 0 -0.1
vg3 g3 0 -0.9
vb3 b3 0 -0.0
x4 d4 g4 0 b4 pfet_03v3_dss w=10u l=1u
vd4 d4 0 -0.1
vg4 g4 0 -3.3
vb4 b4 0 -0.0
x5 d5 g5 0 b5 pfet_03v3_dss w=10u l=1u
vd5 d5 0 -0.1
vg5 g5 0 -3.3
vb5 b5 0 3.3
x6 d6 g6 0 b6 pfet_03v3_dss w=10u l=1u
vd6 d6 0 -3.3
vg6 g6 0 -3.3
vb6 b6 0 -0.0
x7 d7 g7 0 b7 pfet_03v3_dss w=10u l=1u
vd7 d7 0 -3.3
vg7 g7 0 -3.3
vb7 b7 0 3.3
x8 d8 g8 0 b8 pfet_03v3_dss w=10u l=1u
vd8 d8 0 -3.3
vg8 g8 0 -3.3
vb8 b8 0 -0.0
x9 d9 g9 0 b9 pfet_03v3_dss w=10u l=1u
vd9 d9 0 -3.3
vg9 g9 0 -1.8
vb9 b9 0 -0.0
x10 d10 g10 0 b10 pfet_03v3_dss w=10u l=1u
vd10 d10 0 -3.3
vg10 g10 0 -1.0
vb10 b10 0 -0.0
x11 d11 g11 0 b11 pfet_03v3_dss w=10u l=1u
vd11 d11 0 -0.1
vg11 g11 0 -1.8
vb11 b11 0 -0.0
x12 d12 g12 0 b12 pfet_03v3_dss w=10u l=1u
vd12 d12 0 -0.1
vg12 g12 0 -1.8
vb12 b12 0 3.3
x13 d13 g13 0 b13 pfet_03v3_dss w=10u l=0.7u
vd13 d13 0 -0.1
vg13 g13 0 -3.3
vb13 b13 0 -0.0
x14 d14 g14 0 b14 pfet_03v3_dss w=10u l=0.7u
vd14 d14 0 -3.3
vg14 g14 0 -3.3
vb14 b14 0 -0.0
x15 d15 g15 0 b15 pfet_03v3_dss w=10u l=10u
vd15 d15 0 -0.1
vg15 g15 0 -3.3
vb15 b15 0 -0.0
x16 d16 g16 0 b16 pfet_03v3_dss w=10u l=10u
vd16 d16 0 -3.3
vg16 g16 0 -3.3
vb16 b16 0 -0.0
x17 d17 g17 0 b17 pfet_03v3_dss w=1u l=1u
vd17 d17 0 -0.1
vg17 g17 0 -3.3
vb17 b17 0 -0.0
x18 d18 g18 0 b18 pfet_03v3_dss w=1u l=1u
vd18 d18 0 -3.3
vg18 g18 0 -3.3
vb18 b18 0 3.3
x19 d19 g19 0 b19 pfet_03v3_dss w=100u l=1u
vd19 d19 0 -3.3
vg19 g19 0 -3.3
vb19 b19 0 -0.0
x20 d20 g20 0 b20 pfet_03v3_dss w=10u l=0.3u
vd20 d20 0 -3.3
vg20 g20 0 -3.3
vb20 b20 0 -0.0
x21 d21 g21 0 b21 pfet_03v3_dss w=1u l=0.3u
vd21 d21 0 -0.1
vg21 g21 0 -3.3
vb21 b21 0 -0.0
x22 d22 g22 0 b22 pfet_03v3_dss w=40u l=1u nf=4
vd22 d22 0 -3.3
vg22 g22 0 -3.3
vb22 b22 0 -0.0
x23 d23 g23 0 b23 pfet_03v3_dss w=2u l=1u nf=2
vd23 d23 0 -0.1
vg23 g23 0 -3.3
vb23 b23 0 3.3
x24 d24 g24 0 b24 pfet_03v3_dss w=10u l=1u m=3
vd24 d24 0 -3.3
vg24 g24 0 -3.3
vb24 b24 0 -0.0
x25 d25 g25 0 b25 pfet_03v3_dss w=0.3u l=0.3u
vd25 d25 0 -3.3
vg25 g25 0 -3.3
vb25 b25 0 -0.0
x26 d26 g26 0 b26 pfet_03v3_dss w=0.3u l=1u
vd26 d26 0 -0.1
vg26 g26 0 -3.3
vb26 b26 0 -0.0
x27 d27 g27 0 b27 pfet_03v3_dss w=50u l=1u
vd27 d27 0 -3.3
vg27 g27 0 -3.3
vb27 b27 0 -0.0
x28 d28 g28 0 b28 pfet_03v3_dss w=10u l=20u
vd28 d28 0 -3.3
vg28 g28 0 -3.3
vb28 b28 0 -0.0
x29 d29 g29 0 b29 pfet_03v3_dss w=10u l=0.28u
vd29 d29 0 -3.3
vg29 g29 0 -3.3
vb29 b29 0 -0.0
x30 d30 g30 0 b30 pfet_03v3_dss w=10u l=0.28u
vd30 d30 0 -0.1
vg30 g30 0 -3.3
vb30 b30 0 -0.0
x31 d31 g31 0 b31 pfet_03v3_dss w=10u l=1u d_sab=0
vd31 d31 0 -0.1
vg31 g31 0 -3.3
vb31 b31 0 -0.0
x32 d32 g32 0 b32 pfet_03v3_dss w=10u l=1u s_sab=0
vd32 d32 0 -0.1
vg32 g32 0 -3.3
vb32 b32 0 -0.0
x33 d33 g33 0 b33 pfet_03v3_dss w=10u l=1u d_sab=0 s_sab=0
vd33 d33 0 -0.1
vg33 g33 0 -3.3
vb33 b33 0 -0.0
x34 d34 g34 0 b34 pfet_03v3_dss w=10u l=1u d_sab=5u
vd34 d34 0 -0.1
vg34 g34 0 -3.3
vb34 b34 0 -0.0
x35 d35 g35 0 b35 pfet_03v3_dss w=10u l=1u d_sab=5u
vd35 d35 0 -3.3
vg35 g35 0 -3.3
vb35 b35 0 -0.0
x36 d36 g36 0 b36 pfet_03v3_dss w=1u l=1u
vd36 d36 0 -0.1
vg36 g36 0 -3.3
vb36 b36 0 -0.0
x37 d37 g37 0 b37 pfet_03v3_dss w=1u l=0.3u
vd37 d37 0 -0.1
vg37 g37 0 -3.3
vb37 b37 0 -0.0
x38 d38 g38 0 b38 pfet_03v3_dss w=0.3u l=0.3u
vd38 d38 0 -0.1
vg38 g38 0 -3.3
vb38 b38 0 -0.0
x39 d39 g39 0 b39 pfet_03v3_dss w=1u l=1u
vd39 d39 0 -3.3
vg39 g39 0 -3.3
vb39 b39 0 -0.0
x40 d40 g40 0 b40 pfet_03v3_dss w=10u l=1u
vd40 d40 0 -0.1
vg40 g40 0 -3.3
vb40 b40 0 -0.3
x41 d41 g41 0 b41 pfet_03v3_dss w=10u l=1u m=2
vd41 d41 0 -0.1
vg41 g41 0 -3.3
vb41 b41 0 -0.0
x42 d42 g42 0 b42 pfet_03v3_dss w=10u l=1u m=2 nf=2
vd42 d42 0 -0.1
vg42 g42 0 -3.3
vb42 b42 0 -0.0
x43 d43 g43 0 b43 pfet_03v3_dss w=10u l=1u nf=2
vd43 d43 0 -0.1
vg43 g43 0 -3.3
vb43 b43 0 -0.0
x44 d44 g44 0 b44 pfet_03v3_dss w=10u l=0.28u d_sab=0 s_sab=0
vd44 d44 0 -3.3
vg44 g44 0 -3.3
vb44 b44 0 -0.0
.op
.end
