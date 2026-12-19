* The pinned gf180mcu `pfet_10v0_asym` wrapper at the `typical` corner and 27 C: the p-channel 10 V asymmetric device,
* the core `*_10v0_asym_core` between a drift resistor with its fingers as its multiplier and
* temperature coefficients, and a resistor whose expression reads the voltage between the drain
* and the source port, the circuit temperature and the instance's `dtemp` (docs/bsim4.md, the
* pinned gf180mcu 10 V pair). The library gives the pair in `smbb000149.spice` alone. The
* model-card reader (`capsaicin-modelcard`) follows both resistors, and the comparison solves the
* biases of the MOSFET behind them at the port biases and the temperature of the deck. The MOSFET
* inside the wrapper is `m0`. It holds 35 instances: the drain from 0.1 V to the 10 V of the device and the gate from
* off to 10 V, in the linear region, at saturation and in subthreshold; a reverse body bias of
* 5 V and 2 V, a forward body bias of 0.3 V and reverse operation at -0.1 V and -0.5 V; the
* narrowest, the widest and the longest sizes of the card, 2, 4 and 8 fingers and `m` of 2
* and 3.
* Channel current and conductances use the docs/models.md tolerance and floors.
* observe: @m.x1.m0[vth] @m.x1.m0[vgsteff] @m.x1.m0[vdsat] @m.x1.m0[vdseff] @m.x1.m0[isub] @m.x1.m0[id] @m.x1.m0[gm] @m.x1.m0[gds] @m.x1.m0[gmbs] @m.x2.m0[vth] @m.x2.m0[vgsteff] @m.x2.m0[vdsat] @m.x2.m0[vdseff] @m.x2.m0[isub] @m.x2.m0[id] @m.x2.m0[gm] @m.x2.m0[gds] @m.x2.m0[gmbs] @m.x3.m0[vth] @m.x3.m0[vgsteff] @m.x3.m0[vdsat] @m.x3.m0[vdseff] @m.x3.m0[isub] @m.x3.m0[id] @m.x3.m0[gm] @m.x3.m0[gds] @m.x3.m0[gmbs] @m.x4.m0[vth] @m.x4.m0[vgsteff] @m.x4.m0[vdsat] @m.x4.m0[vdseff] @m.x4.m0[isub] @m.x4.m0[id] @m.x4.m0[gm] @m.x4.m0[gds] @m.x4.m0[gmbs] @m.x5.m0[vth] @m.x5.m0[vgsteff] @m.x5.m0[vdsat] @m.x5.m0[vdseff] @m.x5.m0[isub] @m.x5.m0[id] @m.x5.m0[gm] @m.x5.m0[gds] @m.x5.m0[gmbs] @m.x6.m0[vth] @m.x6.m0[vgsteff] @m.x6.m0[vdsat] @m.x6.m0[vdseff] @m.x6.m0[isub] @m.x6.m0[id] @m.x6.m0[gm] @m.x6.m0[gds] @m.x6.m0[gmbs] @m.x7.m0[vth] @m.x7.m0[vgsteff] @m.x7.m0[vdsat] @m.x7.m0[vdseff] @m.x7.m0[isub] @m.x7.m0[id] @m.x7.m0[gm] @m.x7.m0[gds] @m.x7.m0[gmbs] @m.x8.m0[vth] @m.x8.m0[vgsteff] @m.x8.m0[vdsat] @m.x8.m0[vdseff] @m.x8.m0[isub] @m.x8.m0[id] @m.x8.m0[gm] @m.x8.m0[gds] @m.x8.m0[gmbs] @m.x9.m0[vth] @m.x9.m0[vgsteff] @m.x9.m0[vdsat] @m.x9.m0[vdseff] @m.x9.m0[isub] @m.x9.m0[id] @m.x9.m0[gm] @m.x9.m0[gds] @m.x9.m0[gmbs] @m.x10.m0[vth] @m.x10.m0[vgsteff] @m.x10.m0[vdsat] @m.x10.m0[vdseff] @m.x10.m0[isub] @m.x10.m0[id] @m.x10.m0[gm] @m.x10.m0[gds] @m.x10.m0[gmbs] @m.x11.m0[vth] @m.x11.m0[vgsteff] @m.x11.m0[vdsat] @m.x11.m0[vdseff] @m.x11.m0[isub] @m.x11.m0[id] @m.x11.m0[gm] @m.x11.m0[gds] @m.x11.m0[gmbs] @m.x12.m0[vth] @m.x12.m0[vgsteff] @m.x12.m0[vdsat] @m.x12.m0[vdseff] @m.x12.m0[isub] @m.x12.m0[id] @m.x12.m0[gm] @m.x12.m0[gds] @m.x12.m0[gmbs] @m.x13.m0[vth] @m.x13.m0[vgsteff] @m.x13.m0[vdsat] @m.x13.m0[vdseff] @m.x13.m0[isub] @m.x13.m0[id] @m.x13.m0[gm] @m.x13.m0[gds] @m.x13.m0[gmbs] @m.x14.m0[vth] @m.x14.m0[vgsteff] @m.x14.m0[vdsat] @m.x14.m0[vdseff] @m.x14.m0[isub] @m.x14.m0[id] @m.x14.m0[gm] @m.x14.m0[gds] @m.x14.m0[gmbs] @m.x15.m0[vth] @m.x15.m0[vgsteff] @m.x15.m0[vdsat] @m.x15.m0[vdseff] @m.x15.m0[isub] @m.x15.m0[id] @m.x15.m0[gm] @m.x15.m0[gds] @m.x15.m0[gmbs] @m.x16.m0[vth] @m.x16.m0[vgsteff] @m.x16.m0[vdsat] @m.x16.m0[vdseff] @m.x16.m0[isub] @m.x16.m0[id] @m.x16.m0[gm] @m.x16.m0[gds] @m.x16.m0[gmbs] @m.x17.m0[vth] @m.x17.m0[vgsteff] @m.x17.m0[vdsat] @m.x17.m0[vdseff] @m.x17.m0[isub] @m.x17.m0[id] @m.x17.m0[gm] @m.x17.m0[gds] @m.x17.m0[gmbs] @m.x18.m0[vth] @m.x18.m0[vgsteff] @m.x18.m0[vdsat] @m.x18.m0[vdseff] @m.x18.m0[isub] @m.x18.m0[id] @m.x18.m0[gm] @m.x18.m0[gds] @m.x18.m0[gmbs] @m.x19.m0[vth] @m.x19.m0[vgsteff] @m.x19.m0[vdsat] @m.x19.m0[vdseff] @m.x19.m0[isub] @m.x19.m0[id] @m.x19.m0[gm] @m.x19.m0[gds] @m.x19.m0[gmbs] @m.x20.m0[vth] @m.x20.m0[vgsteff] @m.x20.m0[vdsat] @m.x20.m0[vdseff] @m.x20.m0[isub] @m.x20.m0[id] @m.x20.m0[gm] @m.x20.m0[gds] @m.x20.m0[gmbs] @m.x21.m0[vth] @m.x21.m0[vgsteff] @m.x21.m0[vdsat] @m.x21.m0[vdseff] @m.x21.m0[isub] @m.x21.m0[id] @m.x21.m0[gm] @m.x21.m0[gds] @m.x21.m0[gmbs] @m.x22.m0[vth] @m.x22.m0[vgsteff] @m.x22.m0[vdsat] @m.x22.m0[vdseff] @m.x22.m0[isub] @m.x22.m0[id] @m.x22.m0[gm] @m.x22.m0[gds] @m.x22.m0[gmbs] @m.x23.m0[vth] @m.x23.m0[vgsteff] @m.x23.m0[vdsat] @m.x23.m0[vdseff] @m.x23.m0[isub] @m.x23.m0[id] @m.x23.m0[gm] @m.x23.m0[gds] @m.x23.m0[gmbs] @m.x24.m0[vth] @m.x24.m0[vgsteff] @m.x24.m0[vdsat] @m.x24.m0[vdseff] @m.x24.m0[isub] @m.x24.m0[id] @m.x24.m0[gm] @m.x24.m0[gds] @m.x24.m0[gmbs] @m.x25.m0[vth] @m.x25.m0[vgsteff] @m.x25.m0[vdsat] @m.x25.m0[vdseff] @m.x25.m0[isub] @m.x25.m0[id] @m.x25.m0[gm] @m.x25.m0[gds] @m.x25.m0[gmbs] @m.x26.m0[vth] @m.x26.m0[vgsteff] @m.x26.m0[vdsat] @m.x26.m0[vdseff] @m.x26.m0[isub] @m.x26.m0[id] @m.x26.m0[gm] @m.x26.m0[gds] @m.x26.m0[gmbs] @m.x27.m0[vth] @m.x27.m0[vgsteff] @m.x27.m0[vdsat] @m.x27.m0[vdseff] @m.x27.m0[isub] @m.x27.m0[id] @m.x27.m0[gm] @m.x27.m0[gds] @m.x27.m0[gmbs] @m.x28.m0[vth] @m.x28.m0[vgsteff] @m.x28.m0[vdsat] @m.x28.m0[vdseff] @m.x28.m0[isub] @m.x28.m0[id] @m.x28.m0[gm] @m.x28.m0[gds] @m.x28.m0[gmbs] @m.x29.m0[vth] @m.x29.m0[vgsteff] @m.x29.m0[vdsat] @m.x29.m0[vdseff] @m.x29.m0[isub] @m.x29.m0[id] @m.x29.m0[gm] @m.x29.m0[gds] @m.x29.m0[gmbs] @m.x30.m0[vth] @m.x30.m0[vgsteff] @m.x30.m0[vdsat] @m.x30.m0[vdseff] @m.x30.m0[isub] @m.x30.m0[id] @m.x30.m0[gm] @m.x30.m0[gds] @m.x30.m0[gmbs] @m.x31.m0[vth] @m.x31.m0[vgsteff] @m.x31.m0[vdsat] @m.x31.m0[vdseff] @m.x31.m0[isub] @m.x31.m0[id] @m.x31.m0[gm] @m.x31.m0[gds] @m.x31.m0[gmbs] @m.x32.m0[vth] @m.x32.m0[vgsteff] @m.x32.m0[vdsat] @m.x32.m0[vdseff] @m.x32.m0[isub] @m.x32.m0[id] @m.x32.m0[gm] @m.x32.m0[gds] @m.x32.m0[gmbs] @m.x33.m0[vth] @m.x33.m0[vgsteff] @m.x33.m0[vdsat] @m.x33.m0[vdseff] @m.x33.m0[isub] @m.x33.m0[id] @m.x33.m0[gm] @m.x33.m0[gds] @m.x33.m0[gmbs] @m.x34.m0[vth] @m.x34.m0[vgsteff] @m.x34.m0[vdsat] @m.x34.m0[vdseff] @m.x34.m0[isub] @m.x34.m0[id] @m.x34.m0[gm] @m.x34.m0[gds] @m.x34.m0[gmbs] @m.x35.m0[vth] @m.x35.m0[vgsteff] @m.x35.m0[vdsat] @m.x35.m0[vdseff] @m.x35.m0[isub] @m.x35.m0[id] @m.x35.m0[gm] @m.x35.m0[gds] @m.x35.m0[gmbs]
* reltol: 1e-3
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/smbb000149.spice" typical
.temp 27
x1 d1 g1 0 b1 pfet_10v0_asym w=2.5e-5 l=6e-7
vd1 d1 0 -0.1
vg1 g1 0 -10
vb1 b1 0 0
x2 d2 g2 0 b2 pfet_10v0_asym w=2.5e-5 l=6e-7
vd2 d2 0 -0.5
vg2 g2 0 -5
vb2 b2 0 0
x3 d3 g3 0 b3 pfet_10v0_asym w=2.5e-5 l=6e-7
vd3 d3 0 -1
vg3 g3 0 -10
vb3 b3 0 0
x4 d4 g4 0 b4 pfet_10v0_asym w=2.5e-5 l=6e-7
vd4 d4 0 -2
vg4 g4 0 -5
vb4 b4 0 0
x5 d5 g5 0 b5 pfet_10v0_asym w=2.5e-5 l=6e-7
vd5 d5 0 -3
vg5 g5 0 -10
vb5 b5 0 0
x6 d6 g6 0 b6 pfet_10v0_asym w=2.5e-5 l=6e-7
vd6 d6 0 -5
vg6 g6 0 -5
vb6 b6 0 0
x7 d7 g7 0 b7 pfet_10v0_asym w=2.5e-5 l=6e-7
vd7 d7 0 -7
vg7 g7 0 -10
vb7 b7 0 0
x8 d8 g8 0 b8 pfet_10v0_asym w=2.5e-5 l=6e-7
vd8 d8 0 -10
vg8 g8 0 -10
vb8 b8 0 0
x9 d9 g9 0 b9 pfet_10v0_asym w=2.5e-5 l=6e-7
vd9 d9 0 -10
vg9 g9 0 -5
vb9 b9 0 0
x10 d10 g10 0 b10 pfet_10v0_asym w=2.5e-5 l=6e-7
vd10 d10 0 -10
vg10 g10 0 -3
vb10 b10 0 0
x11 d11 g11 0 b11 pfet_10v0_asym w=2.5e-5 l=6e-7
vd11 d11 0 -10
vg11 g11 0 -1
vb11 b11 0 0
x12 d12 g12 0 b12 pfet_10v0_asym w=2.5e-5 l=6e-7
vd12 d12 0 -10
vg12 g12 0 -0.5
vb12 b12 0 0
x13 d13 g13 0 b13 pfet_10v0_asym w=2.5e-5 l=6e-7
vd13 d13 0 -5
vg13 g13 0 -0.3
vb13 b13 0 0
x14 d14 g14 0 b14 pfet_10v0_asym w=2.5e-5 l=6e-7
vd14 d14 0 -10
vg14 g14 0 0
vb14 b14 0 0
x15 d15 g15 0 b15 pfet_10v0_asym w=2.5e-5 l=6e-7
vd15 d15 0 -5
vg15 g15 0 -5
vb15 b15 0 5
x16 d16 g16 0 b16 pfet_10v0_asym w=2.5e-5 l=6e-7
vd16 d16 0 -10
vg16 g16 0 -10
vb16 b16 0 5
x17 d17 g17 0 b17 pfet_10v0_asym w=2.5e-5 l=6e-7
vd17 d17 0 -10
vg17 g17 0 -5
vb17 b17 0 2
x18 d18 g18 0 b18 pfet_10v0_asym w=2.5e-5 l=6e-7
vd18 d18 0 -1
vg18 g18 0 -10
vb18 b18 0 5
x19 d19 g19 0 b19 pfet_10v0_asym w=2.5e-5 l=6e-7
vd19 d19 0 -5
vg19 g19 0 -5
vb19 b19 0 -0.3
x20 d20 g20 0 b20 pfet_10v0_asym w=2.5e-5 l=6e-7
vd20 d20 0 -3
vg20 g20 0 -3
vb20 b20 0 -0.3
x21 d21 g21 0 b21 pfet_10v0_asym w=2.5e-5 l=6e-7
vd21 d21 0 0.1
vg21 g21 0 -10
vb21 b21 0 0
x22 d22 g22 0 b22 pfet_10v0_asym w=2.5e-5 l=6e-7
vd22 d22 0 0.1
vg22 g22 0 -3
vb22 b22 0 0
x23 d23 g23 0 b23 pfet_10v0_asym w=2.5e-5 l=6e-7
vd23 d23 0 0.5
vg23 g23 0 -10
vb23 b23 0 0
x24 d24 g24 0 b24 pfet_10v0_asym w=4e-6 l=0.6e-6
vd24 d24 0 -10
vg24 g24 0 -10
vb24 b24 0 0
x25 d25 g25 0 b25 pfet_10v0_asym w=50e-6 l=0.6e-6
vd25 d25 0 -10
vg25 g25 0 -10
vb25 b25 0 0
x26 d26 g26 0 b26 pfet_10v0_asym w=25e-6 l=1e-6
vd26 d26 0 -10
vg26 g26 0 -10
vb26 b26 0 0
x27 d27 g27 0 b27 pfet_10v0_asym w=25e-6 l=2e-6
vd27 d27 0 -10
vg27 g27 0 -10
vb27 b27 0 0
x28 d28 g28 0 b28 pfet_10v0_asym w=25e-6 l=5e-6
vd28 d28 0 -10
vg28 g28 0 -10
vb28 b28 0 0
x29 d29 g29 0 b29 pfet_10v0_asym w=25e-6 l=20e-6
vd29 d29 0 -10
vg29 g29 0 -10
vb29 b29 0 0
x30 d30 g30 0 b30 pfet_10v0_asym w=4e-6 l=20e-6
vd30 d30 0 -10
vg30 g30 0 -10
vb30 b30 0 0
x31 d31 g31 0 b31 pfet_10v0_asym w=25e-6 l=0.6e-6 nf=2
vd31 d31 0 -10
vg31 g31 0 -10
vb31 b31 0 0
x32 d32 g32 0 b32 pfet_10v0_asym w=50e-6 l=0.6e-6 nf=8
vd32 d32 0 -10
vg32 g32 0 -10
vb32 b32 0 0
x33 d33 g33 0 b33 pfet_10v0_asym w=10e-6 l=1e-6 nf=4
vd33 d33 0 -10
vg33 g33 0 -10
vb33 b33 0 0
x34 d34 g34 0 b34 pfet_10v0_asym w=25e-6 l=0.6e-6 m=3
vd34 d34 0 -10
vg34 g34 0 -10
vb34 b34 0 0
x35 d35 g35 0 b35 pfet_10v0_asym w=50e-6 l=5e-6 nf=2 m=2
vd35 d35 0 -10
vg35 g35 0 -10
vb35 b35 0 0
.op
.end
