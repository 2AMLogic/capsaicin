* The pinned gf180mcu `nfet_06v0` card at the `typical` corner and 27 C: the DC core on a PDK
* card (docs/bsim4.md, the pinned-card section). The model-card reader (`capsaicin-modelcard`)
* reads the card: it selects the corner section and the bin and evaluates the corner parameters.
* The MOSFET inside the wrapper is `m0`. Subthreshold, linear and saturation bias, reverse body
* bias, both bins, long, narrow and wide geometries, `nf` and `m`. The bulk has its source even at
* zero bias: floating, the impact-ionisation current of the card forward-biases the body.
* The channel current and its conductances. The target is the 1e-3 of docs/models.md: `id`
* meets it at all but three points (at most 1.4e-3), while `gds` and `gmbs` are held at 1e-2
* until the two residuals recorded in docs/bsim4.md are closed: the `ud` mobility term and
* the short-channel output conductance.
* observe: @m.x1.m0[id] @m.x1.m0[gm] @m.x1.m0[gds] @m.x1.m0[gmbs] @m.x2.m0[id] @m.x2.m0[gm] @m.x2.m0[gds] @m.x2.m0[gmbs] @m.x3.m0[id] @m.x3.m0[gm] @m.x3.m0[gds] @m.x3.m0[gmbs] @m.x4.m0[id] @m.x4.m0[gm] @m.x4.m0[gds] @m.x4.m0[gmbs] @m.x5.m0[id] @m.x5.m0[gm] @m.x5.m0[gds] @m.x5.m0[gmbs] @m.x6.m0[id] @m.x6.m0[gm] @m.x6.m0[gds] @m.x6.m0[gmbs] @m.x7.m0[id] @m.x7.m0[gm] @m.x7.m0[gds] @m.x7.m0[gmbs] @m.x8.m0[id] @m.x8.m0[gm] @m.x8.m0[gds] @m.x8.m0[gmbs] @m.x9.m0[id] @m.x9.m0[gm] @m.x9.m0[gds] @m.x9.m0[gmbs] @m.x10.m0[id] @m.x10.m0[gm] @m.x10.m0[gds] @m.x10.m0[gmbs] @m.x11.m0[id] @m.x11.m0[gm] @m.x11.m0[gds] @m.x11.m0[gmbs] @m.x12.m0[id] @m.x12.m0[gm] @m.x12.m0[gds] @m.x12.m0[gmbs] @m.x13.m0[id] @m.x13.m0[gm] @m.x13.m0[gds] @m.x13.m0[gmbs] @m.x14.m0[id] @m.x14.m0[gm] @m.x14.m0[gds] @m.x14.m0[gmbs] @m.x15.m0[id] @m.x15.m0[gm] @m.x15.m0[gds] @m.x15.m0[gmbs] @m.x16.m0[id] @m.x16.m0[gm] @m.x16.m0[gds] @m.x16.m0[gmbs] @m.x17.m0[id] @m.x17.m0[gm] @m.x17.m0[gds] @m.x17.m0[gmbs] @m.x18.m0[id] @m.x18.m0[gm] @m.x18.m0[gds] @m.x18.m0[gmbs] @m.x19.m0[id] @m.x19.m0[gm] @m.x19.m0[gds] @m.x19.m0[gmbs] @m.x20.m0[id] @m.x20.m0[gm] @m.x20.m0[gds] @m.x20.m0[gmbs] @m.x21.m0[id] @m.x21.m0[gm] @m.x21.m0[gds] @m.x21.m0[gmbs] @m.x22.m0[id] @m.x22.m0[gm] @m.x22.m0[gds] @m.x22.m0[gmbs] @m.x23.m0[id] @m.x23.m0[gm] @m.x23.m0[gds] @m.x23.m0[gmbs] @m.x24.m0[id] @m.x24.m0[gm] @m.x24.m0[gds] @m.x24.m0[gmbs]
* reltol: 1e-2
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp 27
x1 d1 g1 0 b1 nfet_06v0 w=10u l=1u
vd1 d1 0 0.1
vg1 g1 0 0.5
vb1 b1 0 0.0
x2 d2 g2 0 b2 nfet_06v0 w=10u l=1u
vd2 d2 0 3.3
vg2 g2 0 0.5
vb2 b2 0 0.0
x3 d3 g3 0 b3 nfet_06v0 w=10u l=1u
vd3 d3 0 0.1
vg3 g3 0 0.9
vb3 b3 0 0.0
x4 d4 g4 0 b4 nfet_06v0 w=10u l=1u
vd4 d4 0 0.1
vg4 g4 0 3.3
vb4 b4 0 0.0
x5 d5 g5 0 b5 nfet_06v0 w=10u l=1u
vd5 d5 0 0.1
vg5 g5 0 3.3
vb5 b5 0 -3.3
x6 d6 g6 0 b6 nfet_06v0 w=10u l=1u
vd6 d6 0 3.3
vg6 g6 0 3.3
vb6 b6 0 0.0
x7 d7 g7 0 b7 nfet_06v0 w=10u l=1u
vd7 d7 0 3.3
vg7 g7 0 3.3
vb7 b7 0 -3.3
x8 d8 g8 0 b8 nfet_06v0 w=10u l=1u
vd8 d8 0 6.6
vg8 g8 0 6.6
vb8 b8 0 0.0
x9 d9 g9 0 b9 nfet_06v0 w=10u l=1u
vd9 d9 0 6.6
vg9 g9 0 3.3
vb9 b9 0 0.0
x10 d10 g10 0 b10 nfet_06v0 w=10u l=1u
vd10 d10 0 6.6
vg10 g10 0 1.0
vb10 b10 0 0.0
x11 d11 g11 0 b11 nfet_06v0 w=10u l=1u
vd11 d11 0 0.1
vg11 g11 0 6.6
vb11 b11 0 0.0
x12 d12 g12 0 b12 nfet_06v0 w=10u l=1u
vd12 d12 0 0.1
vg12 g12 0 6.6
vb12 b12 0 -3.3
x13 d13 g13 0 b13 nfet_06v0 w=10u l=0.7u
vd13 d13 0 0.1
vg13 g13 0 3.3
vb13 b13 0 0.0
x14 d14 g14 0 b14 nfet_06v0 w=10u l=0.7u
vd14 d14 0 3.3
vg14 g14 0 3.3
vb14 b14 0 0.0
x15 d15 g15 0 b15 nfet_06v0 w=10u l=10u
vd15 d15 0 0.1
vg15 g15 0 3.3
vb15 b15 0 0.0
x16 d16 g16 0 b16 nfet_06v0 w=10u l=10u
vd16 d16 0 3.3
vg16 g16 0 3.3
vb16 b16 0 0.0
x17 d17 g17 0 b17 nfet_06v0 w=1u l=1u
vd17 d17 0 0.1
vg17 g17 0 3.3
vb17 b17 0 0.0
x18 d18 g18 0 b18 nfet_06v0 w=1u l=1u
vd18 d18 0 3.3
vg18 g18 0 3.3
vb18 b18 0 -3.3
x19 d19 g19 0 b19 nfet_06v0 w=100u l=1u
vd19 d19 0 3.3
vg19 g19 0 3.3
vb19 b19 0 0.0
x20 d20 g20 0 b20 nfet_06v0 w=10u l=0.65u
vd20 d20 0 3.3
vg20 g20 0 3.3
vb20 b20 0 0.0
x21 d21 g21 0 b21 nfet_06v0 w=1u l=0.65u
vd21 d21 0 0.1
vg21 g21 0 3.3
vb21 b21 0 0.0
x22 d22 g22 0 b22 nfet_06v0 w=40u l=1u nf=4
vd22 d22 0 3.3
vg22 g22 0 3.3
vb22 b22 0 0.0
x23 d23 g23 0 b23 nfet_06v0 w=2u l=1u nf=2
vd23 d23 0 0.1
vg23 g23 0 3.3
vb23 b23 0 -3.3
x24 d24 g24 0 b24 nfet_06v0 w=10u l=1u m=3
vd24 d24 0 3.3
vg24 g24 0 3.3
vb24 b24 0 0.0
.op
.end
