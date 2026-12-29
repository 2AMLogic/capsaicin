* The pinned sky130 `special_nfet_pass_lvt` wrapper at the `tt` corner and -40 C: the
* instances of the `tt` deck at 27 C, 70 C below the `tnom` of 30 C of the
* card.
* The forward body bias of `x7` is 0.5 V: the body source of the oracle carries 2.3 uA there
* at -40 C. The junction currents and conductances are held beside the channel quantities.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin
* and evaluates the bin's expressions and geometry terms.
* Channel current and conductances use the docs/models.md tolerance and floors; the deck
* needs `CAPSAICIN_PDK_SKY130` and is skipped without it.
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp -40
* observe: @m.x1.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[ibs] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[ibd] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[gbs] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[gbd] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[ibs] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[ibd] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[gbs] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[gbd] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[ibs] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[ibd] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[gbs] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[gbd] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[ibs] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[ibd] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[gbs] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[gbd] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[ibs] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[ibd] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[gbs] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[gbd] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[ibs] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[ibd] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[gbs] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[gbd] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[ibs] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[ibd] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[gbs] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[gbd] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[ibs] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[ibd] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[gbs] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[gbd] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[ibs] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[ibd] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[gbs] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[gbd] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[ibs] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[ibd] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[gbs] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[gbd] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[ibs] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[ibd] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[gbs] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[gbd] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[ibs] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[ibd] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[gbs] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[gbd]
* reltol: 1e-3
x1 d1 g1 0 b1 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd1 d1 0 0.05
vg1 g1 0 1.8
vb1 b1 0 0
x2 d2 g2 0 b2 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd2 d2 0 1.8
vg2 g2 0 1.8
vb2 b2 0 0
x3 d3 g3 0 b3 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd3 d3 0 1.8
vg3 g3 0 0.9
vb3 b3 0 0
x4 d4 g4 0 b4 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd4 d4 0 0.05
vg4 g4 0 0.9
vb4 b4 0 0
x5 d5 g5 0 b5 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd5 d5 0 1.8
vg5 g5 0 1.8
vb5 b5 0 -0.9
x6 d6 g6 0 b6 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd6 d6 0 0.05
vg6 g6 0 1.8
vb6 b6 0 -0.9
x7 d7 g7 0 b7 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd7 d7 0 0.9
vg7 g7 0 1.8
vb7 b7 0 0.5
x8 d8 g8 0 b8 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd8 d8 0 1.8
vg8 g8 0 0
vb8 b8 0 0
x9 d9 g9 0 b9 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd9 d9 0 1.8
vg9 g9 0 0.5
vb9 b9 0 0
x10 d10 g10 0 b10 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15 sa=0.3 sb=0.6
vd10 d10 0 1.8
vg10 g10 0 1.8
vb10 b10 0 0
x11 d11 g11 0 b11 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15 sa=0.2 sb=0.2
vd11 d11 0 1.8
vg11 g11 0 1.8
vb11 b11 0 0
x12 d12 g12 0 b12 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15 nrs=2 nrd=1
vd12 d12 0 0.05
vg12 g12 0 1.8
vb12 b12 0 0
.op
.end
