* The pinned gf180mcu `pfet_03v3` wrapper at a forward body bias of 0.5 V, the `typical` corner, -40 C
* (docs/bsim4.md, the gf180mcu 3.3 V and 6 V standard devices at a forward body bias).
* The zero-area body junction of this 4.5 card conducts here: its current and conductance
* are held beside the nine channel quantities.
* 25 instances: the same instances as `pinned_gf180mcu_pfet_03v3_forward_body.sp` at the body 0.5 V forward of the source,
* which the p-channel card takes at a body source of -0.5 V.
* The nine quantities and the junction currents and conductances use the docs/models.md tolerance.
* observe: @m.x1.m0[vth] @m.x1.m0[vgsteff] @m.x1.m0[vdsat] @m.x1.m0[vdseff] @m.x1.m0[isub] @m.x1.m0[id] @m.x1.m0[gm] @m.x1.m0[gds] @m.x1.m0[gmbs] @m.x1.m0[ibs] @m.x1.m0[ibd] @m.x1.m0[gbs] @m.x1.m0[gbd] @m.x2.m0[vth] @m.x2.m0[vgsteff] @m.x2.m0[vdsat] @m.x2.m0[vdseff] @m.x2.m0[isub] @m.x2.m0[id] @m.x2.m0[gm] @m.x2.m0[gds] @m.x2.m0[gmbs] @m.x2.m0[ibs] @m.x2.m0[ibd] @m.x2.m0[gbs] @m.x2.m0[gbd] @m.x3.m0[vth] @m.x3.m0[vgsteff] @m.x3.m0[vdsat] @m.x3.m0[vdseff] @m.x3.m0[isub] @m.x3.m0[id] @m.x3.m0[gm] @m.x3.m0[gds] @m.x3.m0[gmbs] @m.x3.m0[ibs] @m.x3.m0[ibd] @m.x3.m0[gbs] @m.x3.m0[gbd] @m.x4.m0[vth] @m.x4.m0[vgsteff] @m.x4.m0[vdsat] @m.x4.m0[vdseff] @m.x4.m0[isub] @m.x4.m0[id] @m.x4.m0[gm] @m.x4.m0[gds] @m.x4.m0[gmbs] @m.x4.m0[ibs] @m.x4.m0[ibd] @m.x4.m0[gbs] @m.x4.m0[gbd] @m.x5.m0[vth] @m.x5.m0[vgsteff] @m.x5.m0[vdsat] @m.x5.m0[vdseff] @m.x5.m0[isub] @m.x5.m0[id] @m.x5.m0[gm] @m.x5.m0[gds] @m.x5.m0[gmbs] @m.x5.m0[ibs] @m.x5.m0[ibd] @m.x5.m0[gbs] @m.x5.m0[gbd] @m.x6.m0[vth] @m.x6.m0[vgsteff] @m.x6.m0[vdsat] @m.x6.m0[vdseff] @m.x6.m0[isub] @m.x6.m0[id] @m.x6.m0[gm] @m.x6.m0[gds] @m.x6.m0[gmbs] @m.x6.m0[ibs] @m.x6.m0[ibd] @m.x6.m0[gbs] @m.x6.m0[gbd] @m.x7.m0[vth] @m.x7.m0[vgsteff] @m.x7.m0[vdsat] @m.x7.m0[vdseff] @m.x7.m0[isub] @m.x7.m0[id] @m.x7.m0[gm] @m.x7.m0[gds] @m.x7.m0[gmbs] @m.x7.m0[ibs] @m.x7.m0[ibd] @m.x7.m0[gbs] @m.x7.m0[gbd] @m.x8.m0[vth] @m.x8.m0[vgsteff] @m.x8.m0[vdsat] @m.x8.m0[vdseff] @m.x8.m0[isub] @m.x8.m0[id] @m.x8.m0[gm] @m.x8.m0[gds] @m.x8.m0[gmbs] @m.x8.m0[ibs] @m.x8.m0[ibd] @m.x8.m0[gbs] @m.x8.m0[gbd] @m.x9.m0[vth] @m.x9.m0[vgsteff] @m.x9.m0[vdsat] @m.x9.m0[vdseff] @m.x9.m0[isub] @m.x9.m0[id] @m.x9.m0[gm] @m.x9.m0[gds] @m.x9.m0[gmbs] @m.x9.m0[ibs] @m.x9.m0[ibd] @m.x9.m0[gbs] @m.x9.m0[gbd] @m.x10.m0[vth] @m.x10.m0[vgsteff] @m.x10.m0[vdsat] @m.x10.m0[vdseff] @m.x10.m0[isub] @m.x10.m0[id] @m.x10.m0[gm] @m.x10.m0[gds] @m.x10.m0[gmbs] @m.x10.m0[ibs] @m.x10.m0[ibd] @m.x10.m0[gbs] @m.x10.m0[gbd] @m.x11.m0[vth] @m.x11.m0[vgsteff] @m.x11.m0[vdsat] @m.x11.m0[vdseff] @m.x11.m0[isub] @m.x11.m0[id] @m.x11.m0[gm] @m.x11.m0[gds] @m.x11.m0[gmbs] @m.x11.m0[ibs] @m.x11.m0[ibd] @m.x11.m0[gbs] @m.x11.m0[gbd] @m.x12.m0[vth] @m.x12.m0[vgsteff] @m.x12.m0[vdsat] @m.x12.m0[vdseff] @m.x12.m0[isub] @m.x12.m0[id] @m.x12.m0[gm] @m.x12.m0[gds] @m.x12.m0[gmbs] @m.x12.m0[ibs] @m.x12.m0[ibd] @m.x12.m0[gbs] @m.x12.m0[gbd] @m.x13.m0[vth] @m.x13.m0[vgsteff] @m.x13.m0[vdsat] @m.x13.m0[vdseff] @m.x13.m0[isub] @m.x13.m0[id] @m.x13.m0[gm] @m.x13.m0[gds] @m.x13.m0[gmbs] @m.x13.m0[ibs] @m.x13.m0[ibd] @m.x13.m0[gbs] @m.x13.m0[gbd] @m.x14.m0[vth] @m.x14.m0[vgsteff] @m.x14.m0[vdsat] @m.x14.m0[vdseff] @m.x14.m0[isub] @m.x14.m0[id] @m.x14.m0[gm] @m.x14.m0[gds] @m.x14.m0[gmbs] @m.x14.m0[ibs] @m.x14.m0[ibd] @m.x14.m0[gbs] @m.x14.m0[gbd] @m.x15.m0[vth] @m.x15.m0[vgsteff] @m.x15.m0[vdsat] @m.x15.m0[vdseff] @m.x15.m0[isub] @m.x15.m0[id] @m.x15.m0[gm] @m.x15.m0[gds] @m.x15.m0[gmbs] @m.x15.m0[ibs] @m.x15.m0[ibd] @m.x15.m0[gbs] @m.x15.m0[gbd] @m.x16.m0[vth] @m.x16.m0[vgsteff] @m.x16.m0[vdsat] @m.x16.m0[vdseff] @m.x16.m0[isub] @m.x16.m0[id] @m.x16.m0[gm] @m.x16.m0[gds] @m.x16.m0[gmbs] @m.x16.m0[ibs] @m.x16.m0[ibd] @m.x16.m0[gbs] @m.x16.m0[gbd] @m.x17.m0[vth] @m.x17.m0[vgsteff] @m.x17.m0[vdsat] @m.x17.m0[vdseff] @m.x17.m0[isub] @m.x17.m0[id] @m.x17.m0[gm] @m.x17.m0[gds] @m.x17.m0[gmbs] @m.x17.m0[ibs] @m.x17.m0[ibd] @m.x17.m0[gbs] @m.x17.m0[gbd] @m.x18.m0[vth] @m.x18.m0[vgsteff] @m.x18.m0[vdsat] @m.x18.m0[vdseff] @m.x18.m0[isub] @m.x18.m0[id] @m.x18.m0[gm] @m.x18.m0[gds] @m.x18.m0[gmbs] @m.x18.m0[ibs] @m.x18.m0[ibd] @m.x18.m0[gbs] @m.x18.m0[gbd] @m.x19.m0[vth] @m.x19.m0[vgsteff] @m.x19.m0[vdsat] @m.x19.m0[vdseff] @m.x19.m0[isub] @m.x19.m0[id] @m.x19.m0[gm] @m.x19.m0[gds] @m.x19.m0[gmbs] @m.x19.m0[ibs] @m.x19.m0[ibd] @m.x19.m0[gbs] @m.x19.m0[gbd] @m.x20.m0[vth] @m.x20.m0[vgsteff] @m.x20.m0[vdsat] @m.x20.m0[vdseff] @m.x20.m0[isub] @m.x20.m0[id] @m.x20.m0[gm] @m.x20.m0[gds] @m.x20.m0[gmbs] @m.x20.m0[ibs] @m.x20.m0[ibd] @m.x20.m0[gbs] @m.x20.m0[gbd] @m.x21.m0[vth] @m.x21.m0[vgsteff] @m.x21.m0[vdsat] @m.x21.m0[vdseff] @m.x21.m0[isub] @m.x21.m0[id] @m.x21.m0[gm] @m.x21.m0[gds] @m.x21.m0[gmbs] @m.x21.m0[ibs] @m.x21.m0[ibd] @m.x21.m0[gbs] @m.x21.m0[gbd] @m.x22.m0[vth] @m.x22.m0[vgsteff] @m.x22.m0[vdsat] @m.x22.m0[vdseff] @m.x22.m0[isub] @m.x22.m0[id] @m.x22.m0[gm] @m.x22.m0[gds] @m.x22.m0[gmbs] @m.x22.m0[ibs] @m.x22.m0[ibd] @m.x22.m0[gbs] @m.x22.m0[gbd] @m.x23.m0[vth] @m.x23.m0[vgsteff] @m.x23.m0[vdsat] @m.x23.m0[vdseff] @m.x23.m0[isub] @m.x23.m0[id] @m.x23.m0[gm] @m.x23.m0[gds] @m.x23.m0[gmbs] @m.x23.m0[ibs] @m.x23.m0[ibd] @m.x23.m0[gbs] @m.x23.m0[gbd] @m.x24.m0[vth] @m.x24.m0[vgsteff] @m.x24.m0[vdsat] @m.x24.m0[vdseff] @m.x24.m0[isub] @m.x24.m0[id] @m.x24.m0[gm] @m.x24.m0[gds] @m.x24.m0[gmbs] @m.x24.m0[ibs] @m.x24.m0[ibd] @m.x24.m0[gbs] @m.x24.m0[gbd] @m.x25.m0[vth] @m.x25.m0[vgsteff] @m.x25.m0[vdsat] @m.x25.m0[vdseff] @m.x25.m0[isub] @m.x25.m0[id] @m.x25.m0[gm] @m.x25.m0[gds] @m.x25.m0[gmbs] @m.x25.m0[ibs] @m.x25.m0[ibd] @m.x25.m0[gbs] @m.x25.m0[gbd]
* reltol: 1e-3
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp -40
x1 d1 g1 0 b1 pfet_03v3 w=10u l=1u
vd1 d1 0 -0.1
vg1 g1 0 -0.5
vb1 b1 0 -0.5
x2 d2 g2 0 b2 pfet_03v3 w=10u l=1u
vd2 d2 0 -3.3
vg2 g2 0 -0.5
vb2 b2 0 -0.5
x3 d3 g3 0 b3 pfet_03v3 w=10u l=1u
vd3 d3 0 -0.1
vg3 g3 0 -0.9
vb3 b3 0 -0.5
x4 d4 g4 0 b4 pfet_03v3 w=10u l=1u
vd4 d4 0 -0.1
vg4 g4 0 -3.3
vb4 b4 0 -0.5
x5 d5 g5 0 b5 pfet_03v3 w=10u l=1u
vd5 d5 0 -3.3
vg5 g5 0 -3.3
vb5 b5 0 -0.5
x6 d6 g6 0 b6 pfet_03v3 w=10u l=1u
vd6 d6 0 -3.3
vg6 g6 0 -1.8
vb6 b6 0 -0.5
x7 d7 g7 0 b7 pfet_03v3 w=10u l=1u
vd7 d7 0 -3.3
vg7 g7 0 -1
vb7 b7 0 -0.5
x8 d8 g8 0 b8 pfet_03v3 w=10u l=1u
vd8 d8 0 -0.1
vg8 g8 0 -1.8
vb8 b8 0 -0.5
x9 d9 g9 0 b9 pfet_03v3 w=10u l=0.7u
vd9 d9 0 -0.1
vg9 g9 0 -3.3
vb9 b9 0 -0.5
x10 d10 g10 0 b10 pfet_03v3 w=10u l=0.7u
vd10 d10 0 -3.3
vg10 g10 0 -3.3
vb10 b10 0 -0.5
x11 d11 g11 0 b11 pfet_03v3 w=10u l=10u
vd11 d11 0 -0.1
vg11 g11 0 -3.3
vb11 b11 0 -0.5
x12 d12 g12 0 b12 pfet_03v3 w=10u l=10u
vd12 d12 0 -3.3
vg12 g12 0 -3.3
vb12 b12 0 -0.5
x13 d13 g13 0 b13 pfet_03v3 w=1u l=1u
vd13 d13 0 -0.1
vg13 g13 0 -3.3
vb13 b13 0 -0.5
x14 d14 g14 0 b14 pfet_03v3 w=1u l=1u
vd14 d14 0 -3.3
vg14 g14 0 -3.3
vb14 b14 0 -0.5
x15 d15 g15 0 b15 pfet_03v3 w=100u l=1u
vd15 d15 0 -3.3
vg15 g15 0 -3.3
vb15 b15 0 -0.5
x16 d16 g16 0 b16 pfet_03v3 w=10u l=0.3u
vd16 d16 0 -3.3
vg16 g16 0 -3.3
vb16 b16 0 -0.5
x17 d17 g17 0 b17 pfet_03v3 w=1u l=0.3u
vd17 d17 0 -0.1
vg17 g17 0 -3.3
vb17 b17 0 -0.5
x18 d18 g18 0 b18 pfet_03v3 w=40u l=1u nf=4
vd18 d18 0 -3.3
vg18 g18 0 -3.3
vb18 b18 0 -0.5
x19 d19 g19 0 b19 pfet_03v3 w=2u l=1u nf=2
vd19 d19 0 -0.1
vg19 g19 0 -3.3
vb19 b19 0 -0.5
x20 d20 g20 0 b20 pfet_03v3 w=10u l=1u m=3
vd20 d20 0 -3.3
vg20 g20 0 -3.3
vb20 b20 0 -0.5
x21 d21 g21 0 b21 pfet_03v3 w=0.3u l=0.3u
vd21 d21 0 -3.3
vg21 g21 0 -3.3
vb21 b21 0 -0.5
x22 d22 g22 0 b22 pfet_03v3 w=0.3u l=1u
vd22 d22 0 -0.1
vg22 g22 0 -3.3
vb22 b22 0 -0.5
x23 d23 g23 0 b23 pfet_03v3 w=50u l=1u
vd23 d23 0 -3.3
vg23 g23 0 -3.3
vb23 b23 0 -0.5
x24 d24 g24 0 b24 pfet_03v3 w=10u l=20u
vd24 d24 0 -3.3
vg24 g24 0 -3.3
vb24 b24 0 -0.5
x25 d25 g25 0 b25 pfet_03v3
vd25 d25 0 -0.1
vg25 g25 0 -0.5
vb25 b25 0 -0.5
.op
.end
