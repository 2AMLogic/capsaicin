* The pinned sky130 `esd_nfet_g5v0d10v5` card at the `tt` corner and -40 C: the instances of
* `pinned_sky130_esd_nfet_g5v0d10v5.sp` at another temperature, 70 C below the `tnom` of 30 C of
* the card.
* At x7 (`Vds = 2.25 V`, `Vgs = 4.5 V`) the body is 0.5 V forward and the magnitude of the
* current through `vb7` is 94.14 uA. The junction currents and conductances are held beside
* the channel quantities.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin and
* evaluates the bin's expressions and geometry terms.
* Channel current and conductances use the docs/models.md tolerance and floors.
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp -40
* observe: @m.x1.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x1.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x1.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x1.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x1.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x1.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x1.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x1.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x1.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x1.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x1.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x1.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x1.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x2.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x2.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x2.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x2.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x2.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x2.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x2.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x2.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x2.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x2.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x2.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x2.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x2.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x3.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x3.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x3.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x3.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x3.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x3.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x3.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x3.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x3.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x3.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x3.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x3.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x3.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x4.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x4.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x4.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x4.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x4.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x4.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x4.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x4.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x4.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x4.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x4.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x4.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x4.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x5.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x5.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x5.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x5.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x5.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x5.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x5.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x5.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x5.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x5.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x5.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x5.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x5.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x6.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x6.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x6.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x6.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x6.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x6.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x6.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x6.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x6.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x6.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x6.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x6.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x6.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x7.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x7.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x7.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x7.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x7.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x7.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x7.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x7.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x7.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x7.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x7.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x7.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x7.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x8.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x8.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x8.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x8.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x8.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x8.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x8.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x8.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x8.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x8.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x8.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x8.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x8.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x9.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x9.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x9.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x9.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x9.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x9.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x9.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x9.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x9.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x9.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x9.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x9.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x9.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x10.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x10.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x10.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x10.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x10.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x10.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x10.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x10.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x10.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x10.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x10.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x10.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x10.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x11.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x11.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x11.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x11.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x11.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x11.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x11.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x11.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x11.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x11.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x11.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x11.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x11.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x12.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x12.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x12.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x12.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x12.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x12.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x12.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x12.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x12.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x12.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x12.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x12.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x12.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x13.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x13.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x13.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x13.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x13.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x13.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x13.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x13.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x13.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x13.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x13.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x13.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x13.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x14.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x14.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x14.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x14.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x14.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x14.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x14.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x14.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x14.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x14.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x14.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x14.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x14.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x15.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x15.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x15.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x15.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x15.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x15.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x15.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x15.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x15.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x15.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x15.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x15.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x15.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x16.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x16.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x16.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x16.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x16.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x16.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x16.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x16.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x16.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x16.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x16.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x16.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x16.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x17.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x17.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x17.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x17.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x17.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x17.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x17.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x17.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x17.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x17.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x17.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x17.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x17.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x18.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x18.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x18.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x18.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x18.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x18.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x18.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x18.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x18.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x18.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x18.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x18.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x18.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x19.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x19.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x19.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x19.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x19.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x19.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x19.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x19.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x19.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x19.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x19.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x19.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x19.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x20.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x20.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x20.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x20.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x20.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x20.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x20.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x20.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x20.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x20.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x20.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x20.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x20.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x21.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x21.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x21.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x21.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x21.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x21.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x21.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x21.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x21.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x21.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x21.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x21.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x21.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x22.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x22.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x22.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x22.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x22.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x22.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x22.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x22.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x22.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x22.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x22.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x22.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x22.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd] @m.x23.msky130_fd_pr__esd_nfet_g5v0d10v5[vth] @m.x23.msky130_fd_pr__esd_nfet_g5v0d10v5[vgsteff] @m.x23.msky130_fd_pr__esd_nfet_g5v0d10v5[vdsat] @m.x23.msky130_fd_pr__esd_nfet_g5v0d10v5[vdseff] @m.x23.msky130_fd_pr__esd_nfet_g5v0d10v5[isub] @m.x23.msky130_fd_pr__esd_nfet_g5v0d10v5[id] @m.x23.msky130_fd_pr__esd_nfet_g5v0d10v5[gm] @m.x23.msky130_fd_pr__esd_nfet_g5v0d10v5[gds] @m.x23.msky130_fd_pr__esd_nfet_g5v0d10v5[gmbs] @m.x23.msky130_fd_pr__esd_nfet_g5v0d10v5[ibs] @m.x23.msky130_fd_pr__esd_nfet_g5v0d10v5[ibd] @m.x23.msky130_fd_pr__esd_nfet_g5v0d10v5[gbs] @m.x23.msky130_fd_pr__esd_nfet_g5v0d10v5[gbd]
* reltol: 1e-3
x1 d1 g1 0 b1 sky130_fd_pr__esd_nfet_g5v0d10v5 w=17.5 l=0.55
vd1 d1 0 0.125
vg1 g1 0 4.5
vb1 b1 0 0
x2 d2 g2 0 b2 sky130_fd_pr__esd_nfet_g5v0d10v5 w=17.5 l=0.55
vd2 d2 0 4.5
vg2 g2 0 4.5
vb2 b2 0 0
x3 d3 g3 0 b3 sky130_fd_pr__esd_nfet_g5v0d10v5 w=17.5 l=0.55
vd3 d3 0 4.5
vg3 g3 0 2.25
vb3 b3 0 0
x4 d4 g4 0 b4 sky130_fd_pr__esd_nfet_g5v0d10v5 w=17.5 l=0.55
vd4 d4 0 0.125
vg4 g4 0 2.25
vb4 b4 0 0
x5 d5 g5 0 b5 sky130_fd_pr__esd_nfet_g5v0d10v5 w=17.5 l=0.55
vd5 d5 0 4.5
vg5 g5 0 4.5
vb5 b5 0 -2.25
x6 d6 g6 0 b6 sky130_fd_pr__esd_nfet_g5v0d10v5 w=17.5 l=0.55
vd6 d6 0 0.125
vg6 g6 0 4.5
vb6 b6 0 -2.25
x7 d7 g7 0 b7 sky130_fd_pr__esd_nfet_g5v0d10v5 w=17.5 l=0.55
vd7 d7 0 2.25
vg7 g7 0 4.5
vb7 b7 0 0.5
x8 d8 g8 0 b8 sky130_fd_pr__esd_nfet_g5v0d10v5 w=17.5 l=0.55
vd8 d8 0 4.5
vg8 g8 0 0
vb8 b8 0 0
x9 d9 g9 0 b9 sky130_fd_pr__esd_nfet_g5v0d10v5 w=17.5 l=0.55
vd9 d9 0 4.5
vg9 g9 0 1.25
vb9 b9 0 0
x10 d10 g10 0 b10 sky130_fd_pr__esd_nfet_g5v0d10v5 w=19.5 l=0.55
vd10 d10 0 4.5
vg10 g10 0 4.5
vb10 b10 0 0
x11 d11 g11 0 b11 sky130_fd_pr__esd_nfet_g5v0d10v5 w=21.5 l=0.55
vd11 d11 0 4.5
vg11 g11 0 4.5
vb11 b11 0 0
x12 d12 g12 0 b12 sky130_fd_pr__esd_nfet_g5v0d10v5 w=23.5 l=0.55
vd12 d12 0 4.5
vg12 g12 0 4.5
vb12 b12 0 0
x13 d13 g13 0 b13 sky130_fd_pr__esd_nfet_g5v0d10v5 w=26.5 l=0.55
vd13 d13 0 4.5
vg13 g13 0 4.5
vb13 b13 0 0
x14 d14 g14 0 b14 sky130_fd_pr__esd_nfet_g5v0d10v5 w=30.25 l=1
vd14 d14 0 4.5
vg14 g14 0 4.5
vb14 b14 0 0
x15 d15 g15 0 b15 sky130_fd_pr__esd_nfet_g5v0d10v5 w=30.25 l=0.55
vd15 d15 0 4.5
vg15 g15 0 4.5
vb15 b15 0 0
x16 d16 g16 0 b16 sky130_fd_pr__esd_nfet_g5v0d10v5 w=40.31 l=0.55
vd16 d16 0 4.5
vg16 g16 0 4.5
vb16 b16 0 0
x17 d17 g17 0 b17 sky130_fd_pr__esd_nfet_g5v0d10v5 w=50.99 l=1
vd17 d17 0 4.5
vg17 g17 0 4.5
vb17 b17 0 0
x18 d18 g18 0 b18 sky130_fd_pr__esd_nfet_g5v0d10v5 w=50.99 l=0.55
vd18 d18 0 4.5
vg18 g18 0 4.5
vb18 b18 0 0
x19 d19 g19 0 b19 sky130_fd_pr__esd_nfet_g5v0d10v5 w=5.4 l=0.6
vd19 d19 0 4.5
vg19 g19 0 4.5
vb19 b19 0 0
x20 d20 g20 0 b20 sky130_fd_pr__esd_nfet_g5v0d10v5 w=17.5 l=0.55 nf=2
vd20 d20 0 4.5
vg20 g20 0 4.5
vb20 b20 0 0
x21 d21 g21 0 b21 sky130_fd_pr__esd_nfet_g5v0d10v5 w=17.5 l=0.55 sa=0.3 sb=0.6
vd21 d21 0 4.5
vg21 g21 0 4.5
vb21 b21 0 0
x22 d22 g22 0 b22 sky130_fd_pr__esd_nfet_g5v0d10v5 w=17.5 l=0.55 nf=2 sa=0.2 sb=0.2 sd=0.3
vd22 d22 0 0.125
vg22 g22 0 4.5
vb22 b22 0 0
x23 d23 g23 0 b23 sky130_fd_pr__esd_nfet_g5v0d10v5 w=17.5 l=0.55 nrs=2 nrd=1
vd23 d23 0 0.125
vg23 g23 0 4.5
vb23 b23 0 0
.op
.end
