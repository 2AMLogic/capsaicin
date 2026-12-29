* The pinned gf180mcu `pfet_06v0_dss` wrapper at a forward body bias of 0.5 V, `typical` corner, 125 C
* (docs/bsim4.md, the pinned gf180mcu 5 V wrappers and the `_dss` FETs).
* The zero-area body junctions of the card conduct here; on a `_dss` wrapper the source junction's
* current crosses the source block and lifts the intrinsic source.
* 40 instances: 8 geometries at the drain at 0.1 V and at the supply against three gates.
* The nine quantities and the junction currents and conductances use the docs/models.md tolerance.
* observe: @m.x1.m0[vth] @m.x1.m0[vgsteff] @m.x1.m0[vdsat] @m.x1.m0[vdseff] @m.x1.m0[isub] @m.x1.m0[id] @m.x1.m0[gm] @m.x1.m0[gds] @m.x1.m0[gmbs] @m.x1.m0[ibs] @m.x1.m0[ibd] @m.x1.m0[gbs] @m.x1.m0[gbd] @m.x2.m0[vth] @m.x2.m0[vgsteff] @m.x2.m0[vdsat] @m.x2.m0[vdseff] @m.x2.m0[isub] @m.x2.m0[id] @m.x2.m0[gm] @m.x2.m0[gds] @m.x2.m0[gmbs] @m.x2.m0[ibs] @m.x2.m0[ibd] @m.x2.m0[gbs] @m.x2.m0[gbd] @m.x3.m0[vth] @m.x3.m0[vgsteff] @m.x3.m0[vdsat] @m.x3.m0[vdseff] @m.x3.m0[isub] @m.x3.m0[id] @m.x3.m0[gm] @m.x3.m0[gds] @m.x3.m0[gmbs] @m.x3.m0[ibs] @m.x3.m0[ibd] @m.x3.m0[gbs] @m.x3.m0[gbd] @m.x4.m0[vth] @m.x4.m0[vgsteff] @m.x4.m0[vdsat] @m.x4.m0[vdseff] @m.x4.m0[isub] @m.x4.m0[id] @m.x4.m0[gm] @m.x4.m0[gds] @m.x4.m0[gmbs] @m.x4.m0[ibs] @m.x4.m0[ibd] @m.x4.m0[gbs] @m.x4.m0[gbd] @m.x5.m0[vth] @m.x5.m0[vgsteff] @m.x5.m0[vdsat] @m.x5.m0[vdseff] @m.x5.m0[isub] @m.x5.m0[id] @m.x5.m0[gm] @m.x5.m0[gds] @m.x5.m0[gmbs] @m.x5.m0[ibs] @m.x5.m0[ibd] @m.x5.m0[gbs] @m.x5.m0[gbd] @m.x6.m0[vth] @m.x6.m0[vgsteff] @m.x6.m0[vdsat] @m.x6.m0[vdseff] @m.x6.m0[isub] @m.x6.m0[id] @m.x6.m0[gm] @m.x6.m0[gds] @m.x6.m0[gmbs] @m.x6.m0[ibs] @m.x6.m0[ibd] @m.x6.m0[gbs] @m.x6.m0[gbd] @m.x7.m0[vth] @m.x7.m0[vgsteff] @m.x7.m0[vdsat] @m.x7.m0[vdseff] @m.x7.m0[isub] @m.x7.m0[id] @m.x7.m0[gm] @m.x7.m0[gds] @m.x7.m0[gmbs] @m.x7.m0[ibs] @m.x7.m0[ibd] @m.x7.m0[gbs] @m.x7.m0[gbd] @m.x8.m0[vth] @m.x8.m0[vgsteff] @m.x8.m0[vdsat] @m.x8.m0[vdseff] @m.x8.m0[isub] @m.x8.m0[id] @m.x8.m0[gm] @m.x8.m0[gds] @m.x8.m0[gmbs] @m.x8.m0[ibs] @m.x8.m0[ibd] @m.x8.m0[gbs] @m.x8.m0[gbd] @m.x9.m0[vth] @m.x9.m0[vgsteff] @m.x9.m0[vdsat] @m.x9.m0[vdseff] @m.x9.m0[isub] @m.x9.m0[id] @m.x9.m0[gm] @m.x9.m0[gds] @m.x9.m0[gmbs] @m.x9.m0[ibs] @m.x9.m0[ibd] @m.x9.m0[gbs] @m.x9.m0[gbd] @m.x10.m0[vth] @m.x10.m0[vgsteff] @m.x10.m0[vdsat] @m.x10.m0[vdseff] @m.x10.m0[isub] @m.x10.m0[id] @m.x10.m0[gm] @m.x10.m0[gds] @m.x10.m0[gmbs] @m.x10.m0[ibs] @m.x10.m0[ibd] @m.x10.m0[gbs] @m.x10.m0[gbd] @m.x11.m0[vth] @m.x11.m0[vgsteff] @m.x11.m0[vdsat] @m.x11.m0[vdseff] @m.x11.m0[isub] @m.x11.m0[id] @m.x11.m0[gm] @m.x11.m0[gds] @m.x11.m0[gmbs] @m.x11.m0[ibs] @m.x11.m0[ibd] @m.x11.m0[gbs] @m.x11.m0[gbd] @m.x12.m0[vth] @m.x12.m0[vgsteff] @m.x12.m0[vdsat] @m.x12.m0[vdseff] @m.x12.m0[isub] @m.x12.m0[id] @m.x12.m0[gm] @m.x12.m0[gds] @m.x12.m0[gmbs] @m.x12.m0[ibs] @m.x12.m0[ibd] @m.x12.m0[gbs] @m.x12.m0[gbd] @m.x13.m0[vth] @m.x13.m0[vgsteff] @m.x13.m0[vdsat] @m.x13.m0[vdseff] @m.x13.m0[isub] @m.x13.m0[id] @m.x13.m0[gm] @m.x13.m0[gds] @m.x13.m0[gmbs] @m.x13.m0[ibs] @m.x13.m0[ibd] @m.x13.m0[gbs] @m.x13.m0[gbd] @m.x14.m0[vth] @m.x14.m0[vgsteff] @m.x14.m0[vdsat] @m.x14.m0[vdseff] @m.x14.m0[isub] @m.x14.m0[id] @m.x14.m0[gm] @m.x14.m0[gds] @m.x14.m0[gmbs] @m.x14.m0[ibs] @m.x14.m0[ibd] @m.x14.m0[gbs] @m.x14.m0[gbd] @m.x15.m0[vth] @m.x15.m0[vgsteff] @m.x15.m0[vdsat] @m.x15.m0[vdseff] @m.x15.m0[isub] @m.x15.m0[id] @m.x15.m0[gm] @m.x15.m0[gds] @m.x15.m0[gmbs] @m.x15.m0[ibs] @m.x15.m0[ibd] @m.x15.m0[gbs] @m.x15.m0[gbd] @m.x16.m0[vth] @m.x16.m0[vgsteff] @m.x16.m0[vdsat] @m.x16.m0[vdseff] @m.x16.m0[isub] @m.x16.m0[id] @m.x16.m0[gm] @m.x16.m0[gds] @m.x16.m0[gmbs] @m.x16.m0[ibs] @m.x16.m0[ibd] @m.x16.m0[gbs] @m.x16.m0[gbd] @m.x17.m0[vth] @m.x17.m0[vgsteff] @m.x17.m0[vdsat] @m.x17.m0[vdseff] @m.x17.m0[isub] @m.x17.m0[id] @m.x17.m0[gm] @m.x17.m0[gds] @m.x17.m0[gmbs] @m.x17.m0[ibs] @m.x17.m0[ibd] @m.x17.m0[gbs] @m.x17.m0[gbd] @m.x18.m0[vth] @m.x18.m0[vgsteff] @m.x18.m0[vdsat] @m.x18.m0[vdseff] @m.x18.m0[isub] @m.x18.m0[id] @m.x18.m0[gm] @m.x18.m0[gds] @m.x18.m0[gmbs] @m.x18.m0[ibs] @m.x18.m0[ibd] @m.x18.m0[gbs] @m.x18.m0[gbd] @m.x19.m0[vth] @m.x19.m0[vgsteff] @m.x19.m0[vdsat] @m.x19.m0[vdseff] @m.x19.m0[isub] @m.x19.m0[id] @m.x19.m0[gm] @m.x19.m0[gds] @m.x19.m0[gmbs] @m.x19.m0[ibs] @m.x19.m0[ibd] @m.x19.m0[gbs] @m.x19.m0[gbd] @m.x20.m0[vth] @m.x20.m0[vgsteff] @m.x20.m0[vdsat] @m.x20.m0[vdseff] @m.x20.m0[isub] @m.x20.m0[id] @m.x20.m0[gm] @m.x20.m0[gds] @m.x20.m0[gmbs] @m.x20.m0[ibs] @m.x20.m0[ibd] @m.x20.m0[gbs] @m.x20.m0[gbd] @m.x21.m0[vth] @m.x21.m0[vgsteff] @m.x21.m0[vdsat] @m.x21.m0[vdseff] @m.x21.m0[isub] @m.x21.m0[id] @m.x21.m0[gm] @m.x21.m0[gds] @m.x21.m0[gmbs] @m.x21.m0[ibs] @m.x21.m0[ibd] @m.x21.m0[gbs] @m.x21.m0[gbd] @m.x22.m0[vth] @m.x22.m0[vgsteff] @m.x22.m0[vdsat] @m.x22.m0[vdseff] @m.x22.m0[isub] @m.x22.m0[id] @m.x22.m0[gm] @m.x22.m0[gds] @m.x22.m0[gmbs] @m.x22.m0[ibs] @m.x22.m0[ibd] @m.x22.m0[gbs] @m.x22.m0[gbd] @m.x23.m0[vth] @m.x23.m0[vgsteff] @m.x23.m0[vdsat] @m.x23.m0[vdseff] @m.x23.m0[isub] @m.x23.m0[id] @m.x23.m0[gm] @m.x23.m0[gds] @m.x23.m0[gmbs] @m.x23.m0[ibs] @m.x23.m0[ibd] @m.x23.m0[gbs] @m.x23.m0[gbd] @m.x24.m0[vth] @m.x24.m0[vgsteff] @m.x24.m0[vdsat] @m.x24.m0[vdseff] @m.x24.m0[isub] @m.x24.m0[id] @m.x24.m0[gm] @m.x24.m0[gds] @m.x24.m0[gmbs] @m.x24.m0[ibs] @m.x24.m0[ibd] @m.x24.m0[gbs] @m.x24.m0[gbd] @m.x25.m0[vth] @m.x25.m0[vgsteff] @m.x25.m0[vdsat] @m.x25.m0[vdseff] @m.x25.m0[isub] @m.x25.m0[id] @m.x25.m0[gm] @m.x25.m0[gds] @m.x25.m0[gmbs] @m.x25.m0[ibs] @m.x25.m0[ibd] @m.x25.m0[gbs] @m.x25.m0[gbd] @m.x26.m0[vth] @m.x26.m0[vgsteff] @m.x26.m0[vdsat] @m.x26.m0[vdseff] @m.x26.m0[isub] @m.x26.m0[id] @m.x26.m0[gm] @m.x26.m0[gds] @m.x26.m0[gmbs] @m.x26.m0[ibs] @m.x26.m0[ibd] @m.x26.m0[gbs] @m.x26.m0[gbd] @m.x27.m0[vth] @m.x27.m0[vgsteff] @m.x27.m0[vdsat] @m.x27.m0[vdseff] @m.x27.m0[isub] @m.x27.m0[id] @m.x27.m0[gm] @m.x27.m0[gds] @m.x27.m0[gmbs] @m.x27.m0[ibs] @m.x27.m0[ibd] @m.x27.m0[gbs] @m.x27.m0[gbd] @m.x28.m0[vth] @m.x28.m0[vgsteff] @m.x28.m0[vdsat] @m.x28.m0[vdseff] @m.x28.m0[isub] @m.x28.m0[id] @m.x28.m0[gm] @m.x28.m0[gds] @m.x28.m0[gmbs] @m.x28.m0[ibs] @m.x28.m0[ibd] @m.x28.m0[gbs] @m.x28.m0[gbd] @m.x29.m0[vth] @m.x29.m0[vgsteff] @m.x29.m0[vdsat] @m.x29.m0[vdseff] @m.x29.m0[isub] @m.x29.m0[id] @m.x29.m0[gm] @m.x29.m0[gds] @m.x29.m0[gmbs] @m.x29.m0[ibs] @m.x29.m0[ibd] @m.x29.m0[gbs] @m.x29.m0[gbd] @m.x30.m0[vth] @m.x30.m0[vgsteff] @m.x30.m0[vdsat] @m.x30.m0[vdseff] @m.x30.m0[isub] @m.x30.m0[id] @m.x30.m0[gm] @m.x30.m0[gds] @m.x30.m0[gmbs] @m.x30.m0[ibs] @m.x30.m0[ibd] @m.x30.m0[gbs] @m.x30.m0[gbd] @m.x31.m0[vth] @m.x31.m0[vgsteff] @m.x31.m0[vdsat] @m.x31.m0[vdseff] @m.x31.m0[isub] @m.x31.m0[id] @m.x31.m0[gm] @m.x31.m0[gds] @m.x31.m0[gmbs] @m.x31.m0[ibs] @m.x31.m0[ibd] @m.x31.m0[gbs] @m.x31.m0[gbd] @m.x32.m0[vth] @m.x32.m0[vgsteff] @m.x32.m0[vdsat] @m.x32.m0[vdseff] @m.x32.m0[isub] @m.x32.m0[id] @m.x32.m0[gm] @m.x32.m0[gds] @m.x32.m0[gmbs] @m.x32.m0[ibs] @m.x32.m0[ibd] @m.x32.m0[gbs] @m.x32.m0[gbd] @m.x33.m0[vth] @m.x33.m0[vgsteff] @m.x33.m0[vdsat] @m.x33.m0[vdseff] @m.x33.m0[isub] @m.x33.m0[id] @m.x33.m0[gm] @m.x33.m0[gds] @m.x33.m0[gmbs] @m.x33.m0[ibs] @m.x33.m0[ibd] @m.x33.m0[gbs] @m.x33.m0[gbd] @m.x34.m0[vth] @m.x34.m0[vgsteff] @m.x34.m0[vdsat] @m.x34.m0[vdseff] @m.x34.m0[isub] @m.x34.m0[id] @m.x34.m0[gm] @m.x34.m0[gds] @m.x34.m0[gmbs] @m.x34.m0[ibs] @m.x34.m0[ibd] @m.x34.m0[gbs] @m.x34.m0[gbd] @m.x35.m0[vth] @m.x35.m0[vgsteff] @m.x35.m0[vdsat] @m.x35.m0[vdseff] @m.x35.m0[isub] @m.x35.m0[id] @m.x35.m0[gm] @m.x35.m0[gds] @m.x35.m0[gmbs] @m.x35.m0[ibs] @m.x35.m0[ibd] @m.x35.m0[gbs] @m.x35.m0[gbd] @m.x36.m0[vth] @m.x36.m0[vgsteff] @m.x36.m0[vdsat] @m.x36.m0[vdseff] @m.x36.m0[isub] @m.x36.m0[id] @m.x36.m0[gm] @m.x36.m0[gds] @m.x36.m0[gmbs] @m.x36.m0[ibs] @m.x36.m0[ibd] @m.x36.m0[gbs] @m.x36.m0[gbd] @m.x37.m0[vth] @m.x37.m0[vgsteff] @m.x37.m0[vdsat] @m.x37.m0[vdseff] @m.x37.m0[isub] @m.x37.m0[id] @m.x37.m0[gm] @m.x37.m0[gds] @m.x37.m0[gmbs] @m.x37.m0[ibs] @m.x37.m0[ibd] @m.x37.m0[gbs] @m.x37.m0[gbd] @m.x38.m0[vth] @m.x38.m0[vgsteff] @m.x38.m0[vdsat] @m.x38.m0[vdseff] @m.x38.m0[isub] @m.x38.m0[id] @m.x38.m0[gm] @m.x38.m0[gds] @m.x38.m0[gmbs] @m.x38.m0[ibs] @m.x38.m0[ibd] @m.x38.m0[gbs] @m.x38.m0[gbd] @m.x39.m0[vth] @m.x39.m0[vgsteff] @m.x39.m0[vdsat] @m.x39.m0[vdseff] @m.x39.m0[isub] @m.x39.m0[id] @m.x39.m0[gm] @m.x39.m0[gds] @m.x39.m0[gmbs] @m.x39.m0[ibs] @m.x39.m0[ibd] @m.x39.m0[gbs] @m.x39.m0[gbd] @m.x40.m0[vth] @m.x40.m0[vgsteff] @m.x40.m0[vdsat] @m.x40.m0[vdseff] @m.x40.m0[isub] @m.x40.m0[id] @m.x40.m0[gm] @m.x40.m0[gds] @m.x40.m0[gmbs] @m.x40.m0[ibs] @m.x40.m0[ibd] @m.x40.m0[gbs] @m.x40.m0[gbd]
* reltol: 1e-3
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp 125
x1 d1 g1 0 b1 pfet_06v0_dss w=10u l=0.5u
vd1 d1 0 -0.1
vg1 g1 0 -6.0
vb1 b1 0 -0.5
x2 d2 g2 0 b2 pfet_06v0_dss w=10u l=0.5u
vd2 d2 0 -6.0
vg2 g2 0 -6.0
vb2 b2 0 -0.5
x3 d3 g3 0 b3 pfet_06v0_dss w=10u l=0.5u
vd3 d3 0 -0.1
vg3 g3 0 -1.2
vb3 b3 0 -0.5
x4 d4 g4 0 b4 pfet_06v0_dss w=10u l=0.5u
vd4 d4 0 -6.0
vg4 g4 0 -1.2
vb4 b4 0 -0.5
x5 d5 g5 0 b5 pfet_06v0_dss w=10u l=0.5u
vd5 d5 0 -6.0
vg5 g5 0 0
vb5 b5 0 -0.5
x6 d6 g6 0 b6 pfet_06v0_dss w=10u l=0.55u
vd6 d6 0 -0.1
vg6 g6 0 -6.0
vb6 b6 0 -0.5
x7 d7 g7 0 b7 pfet_06v0_dss w=10u l=0.55u
vd7 d7 0 -6.0
vg7 g7 0 -6.0
vb7 b7 0 -0.5
x8 d8 g8 0 b8 pfet_06v0_dss w=10u l=0.55u
vd8 d8 0 -0.1
vg8 g8 0 -1.2
vb8 b8 0 -0.5
x9 d9 g9 0 b9 pfet_06v0_dss w=10u l=0.55u
vd9 d9 0 -6.0
vg9 g9 0 -1.2
vb9 b9 0 -0.5
x10 d10 g10 0 b10 pfet_06v0_dss w=10u l=0.55u
vd10 d10 0 -6.0
vg10 g10 0 0
vb10 b10 0 -0.5
x11 d11 g11 0 b11 pfet_06v0_dss w=10u l=10u
vd11 d11 0 -0.1
vg11 g11 0 -6.0
vb11 b11 0 -0.5
x12 d12 g12 0 b12 pfet_06v0_dss w=10u l=10u
vd12 d12 0 -6.0
vg12 g12 0 -6.0
vb12 b12 0 -0.5
x13 d13 g13 0 b13 pfet_06v0_dss w=10u l=10u
vd13 d13 0 -0.1
vg13 g13 0 -1.2
vb13 b13 0 -0.5
x14 d14 g14 0 b14 pfet_06v0_dss w=10u l=10u
vd14 d14 0 -6.0
vg14 g14 0 -1.2
vb14 b14 0 -0.5
x15 d15 g15 0 b15 pfet_06v0_dss w=10u l=10u
vd15 d15 0 -6.0
vg15 g15 0 0
vb15 b15 0 -0.5
x16 d16 g16 0 b16 pfet_06v0_dss w=1u l=0.55u
vd16 d16 0 -0.1
vg16 g16 0 -6.0
vb16 b16 0 -0.5
x17 d17 g17 0 b17 pfet_06v0_dss w=1u l=0.55u
vd17 d17 0 -6.0
vg17 g17 0 -6.0
vb17 b17 0 -0.5
x18 d18 g18 0 b18 pfet_06v0_dss w=1u l=0.55u
vd18 d18 0 -0.1
vg18 g18 0 -1.2
vb18 b18 0 -0.5
x19 d19 g19 0 b19 pfet_06v0_dss w=1u l=0.55u
vd19 d19 0 -6.0
vg19 g19 0 -1.2
vb19 b19 0 -0.5
x20 d20 g20 0 b20 pfet_06v0_dss w=1u l=0.55u
vd20 d20 0 -6.0
vg20 g20 0 0
vb20 b20 0 -0.5
x21 d21 g21 0 b21 pfet_06v0_dss w=2u l=1u nf=2
vd21 d21 0 -0.1
vg21 g21 0 -6.0
vb21 b21 0 -0.5
x22 d22 g22 0 b22 pfet_06v0_dss w=2u l=1u nf=2
vd22 d22 0 -6.0
vg22 g22 0 -6.0
vb22 b22 0 -0.5
x23 d23 g23 0 b23 pfet_06v0_dss w=2u l=1u nf=2
vd23 d23 0 -0.1
vg23 g23 0 -1.2
vb23 b23 0 -0.5
x24 d24 g24 0 b24 pfet_06v0_dss w=2u l=1u nf=2
vd24 d24 0 -6.0
vg24 g24 0 -1.2
vb24 b24 0 -0.5
x25 d25 g25 0 b25 pfet_06v0_dss w=2u l=1u nf=2
vd25 d25 0 -6.0
vg25 g25 0 0
vb25 b25 0 -0.5
x26 d26 g26 0 b26 pfet_06v0_dss w=10u l=1u m=2
vd26 d26 0 -0.1
vg26 g26 0 -6.0
vb26 b26 0 -0.5
x27 d27 g27 0 b27 pfet_06v0_dss w=10u l=1u m=2
vd27 d27 0 -6.0
vg27 g27 0 -6.0
vb27 b27 0 -0.5
x28 d28 g28 0 b28 pfet_06v0_dss w=10u l=1u m=2
vd28 d28 0 -0.1
vg28 g28 0 -1.2
vb28 b28 0 -0.5
x29 d29 g29 0 b29 pfet_06v0_dss w=10u l=1u m=2
vd29 d29 0 -6.0
vg29 g29 0 -1.2
vb29 b29 0 -0.5
x30 d30 g30 0 b30 pfet_06v0_dss w=10u l=1u m=2
vd30 d30 0 -6.0
vg30 g30 0 0
vb30 b30 0 -0.5
x31 d31 g31 0 b31 pfet_06v0_dss w=10u l=1u s_sab=5u
vd31 d31 0 -0.1
vg31 g31 0 -6.0
vb31 b31 0 -0.5
x32 d32 g32 0 b32 pfet_06v0_dss w=10u l=1u s_sab=5u
vd32 d32 0 -6.0
vg32 g32 0 -6.0
vb32 b32 0 -0.5
x33 d33 g33 0 b33 pfet_06v0_dss w=10u l=1u s_sab=5u
vd33 d33 0 -0.1
vg33 g33 0 -1.2
vb33 b33 0 -0.5
x34 d34 g34 0 b34 pfet_06v0_dss w=10u l=1u s_sab=5u
vd34 d34 0 -6.0
vg34 g34 0 -1.2
vb34 b34 0 -0.5
x35 d35 g35 0 b35 pfet_06v0_dss w=10u l=1u s_sab=5u
vd35 d35 0 -6.0
vg35 g35 0 0
vb35 b35 0 -0.5
x36 d36 g36 0 b36 pfet_06v0_dss w=10u l=0.55u s_sab=5u
vd36 d36 0 -0.1
vg36 g36 0 -6.0
vb36 b36 0 -0.5
x37 d37 g37 0 b37 pfet_06v0_dss w=10u l=0.55u s_sab=5u
vd37 d37 0 -6.0
vg37 g37 0 -6.0
vb37 b37 0 -0.5
x38 d38 g38 0 b38 pfet_06v0_dss w=10u l=0.55u s_sab=5u
vd38 d38 0 -0.1
vg38 g38 0 -1.2
vb38 b38 0 -0.5
x39 d39 g39 0 b39 pfet_06v0_dss w=10u l=0.55u s_sab=5u
vd39 d39 0 -6.0
vg39 g39 0 -1.2
vb39 b39 0 -0.5
x40 d40 g40 0 b40 pfet_06v0_dss w=10u l=0.55u s_sab=5u
vd40 d40 0 -6.0
vg40 g40 0 0
vb40 b40 0 -0.5
.op
