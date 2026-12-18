* The pinned gf180mcu `nfet_03v3` card at the `typical` corner and 27 C with diffusion resistances:
* the instances of `pinned_gf180mcu_nfet_03v3.sp` with `nrs` and `nrd` on the wrapper, which passes
* both to its MOSFET (`m0`). The card writes `rsh = 7`; the oracle puts `7 Ω` times the squares of a
* terminal in series with it, in ohms per device, and reports the intrinsic device behind them
* (docs/bsim4.md, "The diffusion resistance"). The instances carry one square at each terminal,
* except x5, x14 and x18, which have unequal squares, and x25, which uses all the wrapper defaults
* (`nrs = nrd = 0`) and has no resistance. The bulk has its source. The threshold, the gate overdrive,
* `Vdsat`, `Vdseff`, the current and all three conductances are held at the docs/models.md tolerance
* and floors.
* observe: @m.x1.m0[vth] @m.x1.m0[vgsteff] @m.x1.m0[vdsat] @m.x1.m0[vdseff] @m.x1.m0[id] @m.x1.m0[gm] @m.x1.m0[gds] @m.x1.m0[gmbs] @m.x2.m0[vth] @m.x2.m0[vgsteff] @m.x2.m0[vdsat] @m.x2.m0[vdseff] @m.x2.m0[id] @m.x2.m0[gm] @m.x2.m0[gds] @m.x2.m0[gmbs] @m.x3.m0[vth] @m.x3.m0[vgsteff] @m.x3.m0[vdsat] @m.x3.m0[vdseff] @m.x3.m0[id] @m.x3.m0[gm] @m.x3.m0[gds] @m.x3.m0[gmbs] @m.x4.m0[vth] @m.x4.m0[vgsteff] @m.x4.m0[vdsat] @m.x4.m0[vdseff] @m.x4.m0[id] @m.x4.m0[gm] @m.x4.m0[gds] @m.x4.m0[gmbs] @m.x5.m0[vth] @m.x5.m0[vgsteff] @m.x5.m0[vdsat] @m.x5.m0[vdseff] @m.x5.m0[id] @m.x5.m0[gm] @m.x5.m0[gds] @m.x5.m0[gmbs] @m.x6.m0[vth] @m.x6.m0[vgsteff] @m.x6.m0[vdsat] @m.x6.m0[vdseff] @m.x6.m0[id] @m.x6.m0[gm] @m.x6.m0[gds] @m.x6.m0[gmbs] @m.x7.m0[vth] @m.x7.m0[vgsteff] @m.x7.m0[vdsat] @m.x7.m0[vdseff] @m.x7.m0[id] @m.x7.m0[gm] @m.x7.m0[gds] @m.x7.m0[gmbs] @m.x8.m0[vth] @m.x8.m0[vgsteff] @m.x8.m0[vdsat] @m.x8.m0[vdseff] @m.x8.m0[id] @m.x8.m0[gm] @m.x8.m0[gds] @m.x8.m0[gmbs] @m.x9.m0[vth] @m.x9.m0[vgsteff] @m.x9.m0[vdsat] @m.x9.m0[vdseff] @m.x9.m0[id] @m.x9.m0[gm] @m.x9.m0[gds] @m.x9.m0[gmbs] @m.x10.m0[vth] @m.x10.m0[vgsteff] @m.x10.m0[vdsat] @m.x10.m0[vdseff] @m.x10.m0[id] @m.x10.m0[gm] @m.x10.m0[gds] @m.x10.m0[gmbs] @m.x11.m0[vth] @m.x11.m0[vgsteff] @m.x11.m0[vdsat] @m.x11.m0[vdseff] @m.x11.m0[id] @m.x11.m0[gm] @m.x11.m0[gds] @m.x11.m0[gmbs] @m.x12.m0[vth] @m.x12.m0[vgsteff] @m.x12.m0[vdsat] @m.x12.m0[vdseff] @m.x12.m0[id] @m.x12.m0[gm] @m.x12.m0[gds] @m.x12.m0[gmbs] @m.x13.m0[vth] @m.x13.m0[vgsteff] @m.x13.m0[vdsat] @m.x13.m0[vdseff] @m.x13.m0[id] @m.x13.m0[gm] @m.x13.m0[gds] @m.x13.m0[gmbs] @m.x14.m0[vth] @m.x14.m0[vgsteff] @m.x14.m0[vdsat] @m.x14.m0[vdseff] @m.x14.m0[id] @m.x14.m0[gm] @m.x14.m0[gds] @m.x14.m0[gmbs] @m.x15.m0[vth] @m.x15.m0[vgsteff] @m.x15.m0[vdsat] @m.x15.m0[vdseff] @m.x15.m0[id] @m.x15.m0[gm] @m.x15.m0[gds] @m.x15.m0[gmbs] @m.x16.m0[vth] @m.x16.m0[vgsteff] @m.x16.m0[vdsat] @m.x16.m0[vdseff] @m.x16.m0[id] @m.x16.m0[gm] @m.x16.m0[gds] @m.x16.m0[gmbs] @m.x17.m0[vth] @m.x17.m0[vgsteff] @m.x17.m0[vdsat] @m.x17.m0[vdseff] @m.x17.m0[id] @m.x17.m0[gm] @m.x17.m0[gds] @m.x17.m0[gmbs] @m.x18.m0[vth] @m.x18.m0[vgsteff] @m.x18.m0[vdsat] @m.x18.m0[vdseff] @m.x18.m0[id] @m.x18.m0[gm] @m.x18.m0[gds] @m.x18.m0[gmbs] @m.x19.m0[vth] @m.x19.m0[vgsteff] @m.x19.m0[vdsat] @m.x19.m0[vdseff] @m.x19.m0[id] @m.x19.m0[gm] @m.x19.m0[gds] @m.x19.m0[gmbs] @m.x20.m0[vth] @m.x20.m0[vgsteff] @m.x20.m0[vdsat] @m.x20.m0[vdseff] @m.x20.m0[id] @m.x20.m0[gm] @m.x20.m0[gds] @m.x20.m0[gmbs] @m.x21.m0[vth] @m.x21.m0[vgsteff] @m.x21.m0[vdsat] @m.x21.m0[vdseff] @m.x21.m0[id] @m.x21.m0[gm] @m.x21.m0[gds] @m.x21.m0[gmbs] @m.x22.m0[vth] @m.x22.m0[vgsteff] @m.x22.m0[vdsat] @m.x22.m0[vdseff] @m.x22.m0[id] @m.x22.m0[gm] @m.x22.m0[gds] @m.x22.m0[gmbs] @m.x23.m0[vth] @m.x23.m0[vgsteff] @m.x23.m0[vdsat] @m.x23.m0[vdseff] @m.x23.m0[id] @m.x23.m0[gm] @m.x23.m0[gds] @m.x23.m0[gmbs] @m.x24.m0[vth] @m.x24.m0[vgsteff] @m.x24.m0[vdsat] @m.x24.m0[vdseff] @m.x24.m0[id] @m.x24.m0[gm] @m.x24.m0[gds] @m.x24.m0[gmbs] @m.x25.m0[vth] @m.x25.m0[vgsteff] @m.x25.m0[vdsat] @m.x25.m0[vdseff] @m.x25.m0[id] @m.x25.m0[gm] @m.x25.m0[gds] @m.x25.m0[gmbs] @m.x26.m0[vth] @m.x26.m0[vgsteff] @m.x26.m0[vdsat] @m.x26.m0[vdseff] @m.x26.m0[id] @m.x26.m0[gm] @m.x26.m0[gds] @m.x26.m0[gmbs] @m.x27.m0[vth] @m.x27.m0[vgsteff] @m.x27.m0[vdsat] @m.x27.m0[vdseff] @m.x27.m0[id] @m.x27.m0[gm] @m.x27.m0[gds] @m.x27.m0[gmbs] @m.x28.m0[vth] @m.x28.m0[vgsteff] @m.x28.m0[vdsat] @m.x28.m0[vdseff] @m.x28.m0[id] @m.x28.m0[gm] @m.x28.m0[gds] @m.x28.m0[gmbs] @m.x29.m0[vth] @m.x29.m0[vgsteff] @m.x29.m0[vdsat] @m.x29.m0[vdseff] @m.x29.m0[id] @m.x29.m0[gm] @m.x29.m0[gds] @m.x29.m0[gmbs]
* reltol: 1e-3
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp 27
x1 d1 g1 0 b1 nfet_03v3 w=10u l=1u nrs=1 nrd=1
vd1 d1 0 0.1
vg1 g1 0 0.5
vb1 b1 0 0.0
x2 d2 g2 0 b2 nfet_03v3 w=10u l=1u nrs=1 nrd=1
vd2 d2 0 3.3
vg2 g2 0 0.5
vb2 b2 0 0.0
x3 d3 g3 0 b3 nfet_03v3 w=10u l=1u nrs=1 nrd=1
vd3 d3 0 0.1
vg3 g3 0 0.9
vb3 b3 0 0.0
x4 d4 g4 0 b4 nfet_03v3 w=10u l=1u nrs=1 nrd=1
vd4 d4 0 0.1
vg4 g4 0 3.3
vb4 b4 0 0.0
x5 d5 g5 0 b5 nfet_03v3 w=10u l=1u nrs=2 nrd=0
vd5 d5 0 0.1
vg5 g5 0 3.3
vb5 b5 0 -3.3
x6 d6 g6 0 b6 nfet_03v3 w=10u l=1u nrs=1 nrd=1
vd6 d6 0 3.3
vg6 g6 0 3.3
vb6 b6 0 0.0
x7 d7 g7 0 b7 nfet_03v3 w=10u l=1u nrs=1 nrd=1
vd7 d7 0 3.3
vg7 g7 0 3.3
vb7 b7 0 -3.3
x8 d8 g8 0 b8 nfet_03v3 w=10u l=1u nrs=1 nrd=1
vd8 d8 0 3.3
vg8 g8 0 3.3
vb8 b8 0 0.0
x9 d9 g9 0 b9 nfet_03v3 w=10u l=1u nrs=1 nrd=1
vd9 d9 0 3.3
vg9 g9 0 1.8
vb9 b9 0 0.0
x10 d10 g10 0 b10 nfet_03v3 w=10u l=1u nrs=1 nrd=1
vd10 d10 0 3.3
vg10 g10 0 1.0
vb10 b10 0 0.0
x11 d11 g11 0 b11 nfet_03v3 w=10u l=1u nrs=1 nrd=1
vd11 d11 0 0.1
vg11 g11 0 1.8
vb11 b11 0 0.0
x12 d12 g12 0 b12 nfet_03v3 w=10u l=1u nrs=1 nrd=1
vd12 d12 0 0.1
vg12 g12 0 1.8
vb12 b12 0 -3.3
x13 d13 g13 0 b13 nfet_03v3 w=10u l=0.7u nrs=1 nrd=1
vd13 d13 0 0.1
vg13 g13 0 3.3
vb13 b13 0 0.0
x14 d14 g14 0 b14 nfet_03v3 w=10u l=0.7u nrs=3 nrd=0.5
vd14 d14 0 3.3
vg14 g14 0 3.3
vb14 b14 0 0.0
x15 d15 g15 0 b15 nfet_03v3 w=10u l=10u nrs=1 nrd=1
vd15 d15 0 0.1
vg15 g15 0 3.3
vb15 b15 0 0.0
x16 d16 g16 0 b16 nfet_03v3 w=10u l=10u nrs=1 nrd=1
vd16 d16 0 3.3
vg16 g16 0 3.3
vb16 b16 0 0.0
x17 d17 g17 0 b17 nfet_03v3 w=1u l=1u nrs=1 nrd=1
vd17 d17 0 0.1
vg17 g17 0 3.3
vb17 b17 0 0.0
x18 d18 g18 0 b18 nfet_03v3 w=1u l=1u nrs=0 nrd=2
vd18 d18 0 3.3
vg18 g18 0 3.3
vb18 b18 0 -3.3
x19 d19 g19 0 b19 nfet_03v3 w=100u l=1u nrs=1 nrd=1
vd19 d19 0 3.3
vg19 g19 0 3.3
vb19 b19 0 0.0
x20 d20 g20 0 b20 nfet_03v3 w=10u l=0.3u nrs=1 nrd=1
vd20 d20 0 3.3
vg20 g20 0 3.3
vb20 b20 0 0.0
x21 d21 g21 0 b21 nfet_03v3 w=1u l=0.3u nrs=1 nrd=1
vd21 d21 0 0.1
vg21 g21 0 3.3
vb21 b21 0 0.0
x22 d22 g22 0 b22 nfet_03v3 w=40u l=1u nf=4 nrs=1 nrd=1
vd22 d22 0 3.3
vg22 g22 0 3.3
vb22 b22 0 0.0
x23 d23 g23 0 b23 nfet_03v3 w=2u l=1u nf=2 nrs=1 nrd=1
vd23 d23 0 0.1
vg23 g23 0 3.3
vb23 b23 0 -3.3
x24 d24 g24 0 b24 nfet_03v3 w=10u l=1u m=3 nrs=1 nrd=1
vd24 d24 0 3.3
vg24 g24 0 3.3
vb24 b24 0 0.0
x26 d26 g26 0 b26 nfet_03v3 w=0.3u l=0.3u nrs=1 nrd=1
vd26 d26 0 3.3
vg26 g26 0 3.3
vb26 b26 0 0.0
x27 d27 g27 0 b27 nfet_03v3 w=0.3u l=1u nrs=1 nrd=1
vd27 d27 0 0.1
vg27 g27 0 3.3
vb27 b27 0 0.0
x28 d28 g28 0 b28 nfet_03v3 w=50u l=1u nrs=1 nrd=1
vd28 d28 0 3.3
vg28 g28 0 3.3
vb28 b28 0 0.0
x29 d29 g29 0 b29 nfet_03v3 w=10u l=20u nrs=1 nrd=1
vd29 d29 0 3.3
vg29 g29 0 3.3
vb29 b29 0 0.0
x25 d25 g25 0 0 nfet_03v3
vd25 d25 0 0.1
vg25 g25 0 0.5
.op
.end


