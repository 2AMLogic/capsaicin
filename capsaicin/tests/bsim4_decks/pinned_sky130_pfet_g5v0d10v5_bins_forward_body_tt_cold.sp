* The pinned sky130 `pfet_g5v0d10v5` card at the `tt` corner at -40 C: the instances of
* `pinned_sky130_pfet_g5v0d10v5_bins.sp`, one at the centre of every bin of the card, 88 bins,
* at a forward body bias: the drain at half the supply of the saturation deck, the gate at
* that supply and the body forward (`Vds = -2.25 V`, `Vgs = -4.5 V`, `Vbs = -0.5 V`).
* The body junction conducts here; `ibs`, `ibd`, `gbs` and `gbd` are held beside the channel.
* The MOSFET inside the wrapper is `msky130_fd_pr__pfet_g5v0d10v5`.
* The centre of a bin is the geometric mean of its edges, so that no instance sits on one;
* the sizes are in micrometres, as the library's `.option scale=1u` sets.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin and
* evaluates the bin's expressions and geometry terms.
* The drain, gate and body sources are negated, as the main deck has them.
* Channel and junction quantities use the docs/models.md tolerance; the deck needs
* `CAPSAICIN_PDK_SKY130` and is skipped without it.
* observe: @m.x1.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x1.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x1.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x1.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x1.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x1.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x1.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x1.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x1.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x1.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x1.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x1.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x1.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x2.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x2.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x2.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x2.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x2.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x2.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x2.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x2.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x2.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x2.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x2.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x2.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x2.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x3.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x3.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x3.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x3.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x3.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x3.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x3.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x3.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x3.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x3.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x3.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x3.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x3.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x4.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x4.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x4.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x4.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x4.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x4.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x4.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x4.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x4.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x4.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x4.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x4.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x4.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x5.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x5.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x5.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x5.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x5.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x5.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x5.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x5.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x5.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x5.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x5.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x5.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x5.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x6.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x6.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x6.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x6.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x6.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x6.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x6.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x6.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x6.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x6.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x6.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x6.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x6.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x7.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x7.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x7.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x7.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x7.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x7.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x7.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x7.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x7.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x7.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x7.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x7.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x7.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x8.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x8.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x8.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x8.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x8.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x8.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x8.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x8.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x8.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x8.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x8.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x8.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x8.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x9.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x9.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x9.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x9.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x9.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x9.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x9.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x9.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x9.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x9.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x9.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x9.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x9.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x10.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x10.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x10.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x10.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x10.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x10.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x10.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x10.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x10.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x10.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x10.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x10.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x10.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x11.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x11.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x11.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x11.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x11.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x11.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x11.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x11.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x11.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x11.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x11.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x11.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x11.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x12.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x12.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x12.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x12.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x12.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x12.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x12.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x12.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x12.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x12.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x12.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x12.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x12.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x13.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x13.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x13.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x13.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x13.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x13.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x13.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x13.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x13.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x13.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x13.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x13.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x13.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x14.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x14.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x14.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x14.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x14.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x14.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x14.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x14.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x14.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x14.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x14.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x14.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x14.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x15.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x15.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x15.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x15.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x15.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x15.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x15.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x15.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x15.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x15.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x15.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x15.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x15.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x16.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x17.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x18.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x19.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x20.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x21.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x21.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x21.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x21.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x21.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x21.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x21.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x21.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x21.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x21.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x21.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x21.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x21.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x22.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x22.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x22.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x22.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x22.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x22.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x22.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x22.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x22.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x22.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x22.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x22.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x22.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x23.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x23.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x23.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x23.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x23.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x23.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x23.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x23.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x23.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x23.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x23.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x23.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x23.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x24.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x24.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x24.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x24.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x24.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x24.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x24.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x24.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x24.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x24.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x24.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x24.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x24.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x25.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x25.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x25.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x25.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x25.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x25.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x25.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x25.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x25.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x25.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x25.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x25.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x25.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x26.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x26.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x26.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x26.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x26.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x26.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x26.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x26.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x26.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x26.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x26.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x26.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x26.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x27.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x27.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x27.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x27.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x27.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x27.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x27.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x27.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x27.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x27.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x27.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x27.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x27.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x28.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x28.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x28.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x28.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x28.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x28.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x28.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x28.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x28.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x28.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x28.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x28.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x28.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x29.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x29.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x29.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x29.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x29.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x29.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x29.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x29.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x29.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x29.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x29.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x29.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x29.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x30.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x30.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x30.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x30.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x30.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x30.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x30.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x30.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x30.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x30.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x30.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x30.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x30.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x31.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x31.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x31.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x31.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x31.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x31.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x31.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x31.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x31.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x31.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x31.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x31.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x31.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x32.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x32.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x32.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x32.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x32.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x32.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x32.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x32.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x32.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x32.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x32.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x32.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x32.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x33.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x33.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x33.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x33.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x33.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x33.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x33.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x33.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x33.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x33.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x33.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x33.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x33.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x34.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x34.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x34.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x34.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x34.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x34.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x34.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x34.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x34.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x34.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x34.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x34.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x34.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x35.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x35.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x35.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x35.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x35.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x35.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x35.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x35.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x35.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x35.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x35.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x35.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x35.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x36.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x36.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x36.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x36.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x36.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x36.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x36.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x36.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x36.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x36.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x36.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x36.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x36.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x37.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x37.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x37.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x37.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x37.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x37.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x37.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x37.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x37.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x37.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x37.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x37.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x37.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x38.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x38.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x38.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x38.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x38.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x38.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x38.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x38.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x38.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x38.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x38.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x38.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x38.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x39.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x39.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x39.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x39.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x39.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x39.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x39.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x39.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x39.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x39.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x39.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x39.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x39.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x40.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x40.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x40.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x40.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x40.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x40.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x40.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x40.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x40.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x40.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x40.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x40.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x40.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x41.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x41.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x41.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x41.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x41.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x41.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x41.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x41.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x41.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x41.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x41.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x41.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x41.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x42.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x42.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x42.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x42.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x42.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x42.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x42.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x42.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x42.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x42.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x42.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x42.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x42.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x43.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x43.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x43.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x43.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x43.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x43.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x43.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x43.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x43.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x43.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x43.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x43.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x43.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x44.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x44.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x44.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x44.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x44.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x44.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x44.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x44.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x44.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x44.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x44.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x44.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x44.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x45.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x45.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x45.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x45.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x45.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x45.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x45.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x45.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x45.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x45.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x45.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x45.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x45.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x46.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x46.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x46.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x46.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x46.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x46.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x46.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x46.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x46.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x46.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x46.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x46.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x46.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x47.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x47.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x47.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x47.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x47.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x47.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x47.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x47.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x47.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x47.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x47.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x47.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x47.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x48.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x48.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x48.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x48.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x48.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x48.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x48.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x48.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x48.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x48.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x48.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x48.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x48.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x49.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x49.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x49.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x49.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x49.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x49.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x49.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x49.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x49.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x49.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x49.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x49.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x49.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x50.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x50.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x50.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x50.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x50.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x50.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x50.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x50.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x50.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x50.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x50.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x50.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x50.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x51.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x51.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x51.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x51.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x51.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x51.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x51.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x51.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x51.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x51.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x51.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x51.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x51.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x52.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x52.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x52.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x52.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x52.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x52.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x52.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x52.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x52.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x52.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x52.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x52.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x52.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x53.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x53.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x53.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x53.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x53.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x53.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x53.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x53.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x53.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x53.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x53.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x53.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x53.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x54.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x54.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x54.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x54.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x54.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x54.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x54.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x54.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x54.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x54.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x54.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x54.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x54.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x55.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x55.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x55.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x55.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x55.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x55.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x55.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x55.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x55.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x55.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x55.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x55.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x55.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x56.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x56.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x56.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x56.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x56.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x56.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x56.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x56.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x56.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x56.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x56.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x56.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x56.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x57.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x57.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x57.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x57.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x57.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x57.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x57.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x57.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x57.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x57.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x57.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x57.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x57.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x58.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x58.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x58.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x58.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x58.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x58.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x58.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x58.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x58.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x58.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x58.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x58.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x58.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x59.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x59.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x59.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x59.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x59.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x59.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x59.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x59.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x59.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x59.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x59.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x59.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x59.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x60.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x60.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x60.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x60.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x60.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x60.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x60.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x60.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x60.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x60.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x60.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x60.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x60.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x61.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x61.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x61.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x61.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x61.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x61.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x61.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x61.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x61.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x61.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x61.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x61.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x61.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x62.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x62.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x62.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x62.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x62.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x62.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x62.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x62.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x62.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x62.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x62.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x62.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x62.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x63.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x63.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x63.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x63.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x63.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x63.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x63.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x63.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x63.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x63.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x63.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x63.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x63.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x64.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x64.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x64.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x64.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x64.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x64.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x64.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x64.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x64.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x64.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x64.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x64.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x64.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x65.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x65.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x65.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x65.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x65.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x65.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x65.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x65.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x65.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x65.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x65.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x65.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x65.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x66.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x66.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x66.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x66.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x66.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x66.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x66.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x66.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x66.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x66.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x66.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x66.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x66.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x67.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x67.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x67.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x67.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x67.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x67.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x67.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x67.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x67.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x67.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x67.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x67.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x67.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x68.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x68.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x68.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x68.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x68.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x68.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x68.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x68.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x68.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x68.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x68.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x68.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x68.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x69.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x69.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x69.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x69.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x69.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x69.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x69.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x69.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x69.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x69.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x69.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x69.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x69.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x70.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x70.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x70.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x70.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x70.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x70.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x70.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x70.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x70.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x70.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x70.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x70.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x70.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x71.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x71.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x71.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x71.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x71.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x71.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x71.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x71.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x71.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x71.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x71.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x71.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x71.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x72.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x72.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x72.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x72.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x72.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x72.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x72.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x72.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x72.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x72.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x72.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x72.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x72.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x73.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x73.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x73.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x73.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x73.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x73.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x73.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x73.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x73.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x73.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x73.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x73.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x73.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x74.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x74.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x74.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x74.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x74.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x74.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x74.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x74.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x74.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x74.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x74.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x74.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x74.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x75.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x75.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x75.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x75.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x75.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x75.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x75.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x75.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x75.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x75.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x75.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x75.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x75.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x76.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x76.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x76.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x76.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x76.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x76.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x76.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x76.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x76.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x76.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x76.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x76.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x76.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x77.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x77.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x77.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x77.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x77.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x77.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x77.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x77.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x77.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x77.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x77.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x77.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x77.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x78.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x78.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x78.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x78.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x78.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x78.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x78.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x78.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x78.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x78.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x78.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x78.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x78.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x79.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x79.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x79.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x79.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x79.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x79.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x79.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x79.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x79.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x79.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x79.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x79.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x79.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x80.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x80.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x80.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x80.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x80.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x80.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x80.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x80.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x80.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x80.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x80.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x80.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x80.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x81.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x81.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x81.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x81.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x81.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x81.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x81.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x81.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x81.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x81.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x81.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x81.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x81.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x82.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x82.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x82.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x82.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x82.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x82.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x82.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x82.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x82.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x82.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x82.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x82.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x82.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x83.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x83.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x83.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x83.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x83.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x83.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x83.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x83.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x83.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x83.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x83.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x83.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x83.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x84.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x84.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x84.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x84.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x84.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x84.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x84.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x84.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x84.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x84.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x84.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x84.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x84.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x85.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x85.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x85.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x85.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x85.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x85.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x85.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x85.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x85.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x85.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x85.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x85.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x85.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x86.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x86.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x86.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x86.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x86.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x86.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x86.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x86.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x86.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x86.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x86.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x86.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x86.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x87.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x87.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x87.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x87.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x87.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x87.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x87.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x87.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x87.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x87.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x87.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x87.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x87.msky130_fd_pr__pfet_g5v0d10v5[gbd] @m.x88.msky130_fd_pr__pfet_g5v0d10v5[vth] @m.x88.msky130_fd_pr__pfet_g5v0d10v5[vgsteff] @m.x88.msky130_fd_pr__pfet_g5v0d10v5[vdsat] @m.x88.msky130_fd_pr__pfet_g5v0d10v5[vdseff] @m.x88.msky130_fd_pr__pfet_g5v0d10v5[isub] @m.x88.msky130_fd_pr__pfet_g5v0d10v5[id] @m.x88.msky130_fd_pr__pfet_g5v0d10v5[gm] @m.x88.msky130_fd_pr__pfet_g5v0d10v5[gds] @m.x88.msky130_fd_pr__pfet_g5v0d10v5[gmbs] @m.x88.msky130_fd_pr__pfet_g5v0d10v5[ibs] @m.x88.msky130_fd_pr__pfet_g5v0d10v5[ibd] @m.x88.msky130_fd_pr__pfet_g5v0d10v5[gbs] @m.x88.msky130_fd_pr__pfet_g5v0d10v5[gbd]
* reltol: 1e-3
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp -40
x1 d1 g1 0 b1 sky130_fd_pr__pfet_g5v0d10v5 w=0.5422 l=0.5477
vd1 d1 0 -2.25
vg1 g1 0 -4.5
vb1 b1 0 -0.5
x2 d2 g2 0 b2 sky130_fd_pr__pfet_g5v0d10v5 w=0.7246 l=0.5477
vd2 d2 0 -2.25
vg2 g2 0 -4.5
vb2 b2 0 -0.5
x3 d3 g3 0 b3 sky130_fd_pr__pfet_g5v0d10v5 w=0.866 l=0.5477
vd3 d3 0 -2.25
vg3 g3 0 -4.5
vb3 b3 0 -0.5
x4 d4 g4 0 b4 sky130_fd_pr__pfet_g5v0d10v5 w=1.2247 l=0.5477
vd4 d4 0 -2.25
vg4 g4 0 -4.5
vb4 b4 0 -0.5
x5 d5 g5 0 b5 sky130_fd_pr__pfet_g5v0d10v5 w=2.1213 l=0.5477
vd5 d5 0 -2.25
vg5 g5 0 -4.5
vb5 b5 0 -0.5
x6 d6 g6 0 b6 sky130_fd_pr__pfet_g5v0d10v5 w=3.873 l=0.5477
vd6 d6 0 -2.25
vg6 g6 0 -4.5
vb6 b6 0 -0.5
x7 d7 g7 0 b7 sky130_fd_pr__pfet_g5v0d10v5 w=5.9161 l=0.5477
vd7 d7 0 -2.25
vg7 g7 0 -4.5
vb7 b7 0 -0.5
x8 d8 g8 0 b8 sky130_fd_pr__pfet_g5v0d10v5 w=8.3666 l=0.5477
vd8 d8 0 -2.25
vg8 g8 0 -4.5
vb8 b8 0 -0.5
x9 d9 g9 0 b9 sky130_fd_pr__pfet_g5v0d10v5 w=12.2474 l=0.5477
vd9 d9 0 -2.25
vg9 g9 0 -4.5
vb9 b9 0 -0.5
x10 d10 g10 0 b10 sky130_fd_pr__pfet_g5v0d10v5 w=17.3205 l=0.5477
vd10 d10 0 -2.25
vg10 g10 0 -4.5
vb10 b10 0 -0.5
x11 d11 g11 0 b11 sky130_fd_pr__pfet_g5v0d10v5 w=44.7214 l=0.5477
vd11 d11 0 -2.25
vg11 g11 0 -4.5
vb11 b11 0 -0.5
x12 d12 g12 0 b12 sky130_fd_pr__pfet_g5v0d10v5 w=0.5422 l=0.6928
vd12 d12 0 -2.25
vg12 g12 0 -4.5
vb12 b12 0 -0.5
x13 d13 g13 0 b13 sky130_fd_pr__pfet_g5v0d10v5 w=0.7246 l=0.6928
vd13 d13 0 -2.25
vg13 g13 0 -4.5
vb13 b13 0 -0.5
x14 d14 g14 0 b14 sky130_fd_pr__pfet_g5v0d10v5 w=0.866 l=0.6928
vd14 d14 0 -2.25
vg14 g14 0 -4.5
vb14 b14 0 -0.5
x15 d15 g15 0 b15 sky130_fd_pr__pfet_g5v0d10v5 w=1.2247 l=0.6928
vd15 d15 0 -2.25
vg15 g15 0 -4.5
vb15 b15 0 -0.5
x16 d16 g16 0 b16 sky130_fd_pr__pfet_g5v0d10v5 w=2.1213 l=0.6928
vd16 d16 0 -2.25
vg16 g16 0 -4.5
vb16 b16 0 -0.5
x17 d17 g17 0 b17 sky130_fd_pr__pfet_g5v0d10v5 w=3.873 l=0.6928
vd17 d17 0 -2.25
vg17 g17 0 -4.5
vb17 b17 0 -0.5
x18 d18 g18 0 b18 sky130_fd_pr__pfet_g5v0d10v5 w=5.9161 l=0.6928
vd18 d18 0 -2.25
vg18 g18 0 -4.5
vb18 b18 0 -0.5
x19 d19 g19 0 b19 sky130_fd_pr__pfet_g5v0d10v5 w=8.3666 l=0.6928
vd19 d19 0 -2.25
vg19 g19 0 -4.5
vb19 b19 0 -0.5
x20 d20 g20 0 b20 sky130_fd_pr__pfet_g5v0d10v5 w=12.2474 l=0.6928
vd20 d20 0 -2.25
vg20 g20 0 -4.5
vb20 b20 0 -0.5
x21 d21 g21 0 b21 sky130_fd_pr__pfet_g5v0d10v5 w=17.3205 l=0.6928
vd21 d21 0 -2.25
vg21 g21 0 -4.5
vb21 b21 0 -0.5
x22 d22 g22 0 b22 sky130_fd_pr__pfet_g5v0d10v5 w=44.7214 l=0.6928
vd22 d22 0 -2.25
vg22 g22 0 -4.5
vb22 b22 0 -0.5
x23 d23 g23 0 b23 sky130_fd_pr__pfet_g5v0d10v5 w=0.5422 l=0.8944
vd23 d23 0 -2.25
vg23 g23 0 -4.5
vb23 b23 0 -0.5
x24 d24 g24 0 b24 sky130_fd_pr__pfet_g5v0d10v5 w=0.7246 l=0.8944
vd24 d24 0 -2.25
vg24 g24 0 -4.5
vb24 b24 0 -0.5
x25 d25 g25 0 b25 sky130_fd_pr__pfet_g5v0d10v5 w=0.866 l=0.8944
vd25 d25 0 -2.25
vg25 g25 0 -4.5
vb25 b25 0 -0.5
x26 d26 g26 0 b26 sky130_fd_pr__pfet_g5v0d10v5 w=1.2247 l=0.8944
vd26 d26 0 -2.25
vg26 g26 0 -4.5
vb26 b26 0 -0.5
x27 d27 g27 0 b27 sky130_fd_pr__pfet_g5v0d10v5 w=2.1213 l=0.8944
vd27 d27 0 -2.25
vg27 g27 0 -4.5
vb27 b27 0 -0.5
x28 d28 g28 0 b28 sky130_fd_pr__pfet_g5v0d10v5 w=3.873 l=0.8944
vd28 d28 0 -2.25
vg28 g28 0 -4.5
vb28 b28 0 -0.5
x29 d29 g29 0 b29 sky130_fd_pr__pfet_g5v0d10v5 w=5.9161 l=0.8944
vd29 d29 0 -2.25
vg29 g29 0 -4.5
vb29 b29 0 -0.5
x30 d30 g30 0 b30 sky130_fd_pr__pfet_g5v0d10v5 w=8.3666 l=0.8944
vd30 d30 0 -2.25
vg30 g30 0 -4.5
vb30 b30 0 -0.5
x31 d31 g31 0 b31 sky130_fd_pr__pfet_g5v0d10v5 w=12.2474 l=0.8944
vd31 d31 0 -2.25
vg31 g31 0 -4.5
vb31 b31 0 -0.5
x32 d32 g32 0 b32 sky130_fd_pr__pfet_g5v0d10v5 w=17.3205 l=0.8944
vd32 d32 0 -2.25
vg32 g32 0 -4.5
vb32 b32 0 -0.5
x33 d33 g33 0 b33 sky130_fd_pr__pfet_g5v0d10v5 w=44.7214 l=0.8944
vd33 d33 0 -2.25
vg33 g33 0 -4.5
vb33 b33 0 -0.5
x34 d34 g34 0 b34 sky130_fd_pr__pfet_g5v0d10v5 w=0.5422 l=1.4142
vd34 d34 0 -2.25
vg34 g34 0 -4.5
vb34 b34 0 -0.5
x35 d35 g35 0 b35 sky130_fd_pr__pfet_g5v0d10v5 w=0.7246 l=1.4142
vd35 d35 0 -2.25
vg35 g35 0 -4.5
vb35 b35 0 -0.5
x36 d36 g36 0 b36 sky130_fd_pr__pfet_g5v0d10v5 w=0.866 l=1.4142
vd36 d36 0 -2.25
vg36 g36 0 -4.5
vb36 b36 0 -0.5
x37 d37 g37 0 b37 sky130_fd_pr__pfet_g5v0d10v5 w=1.2247 l=1.4142
vd37 d37 0 -2.25
vg37 g37 0 -4.5
vb37 b37 0 -0.5
x38 d38 g38 0 b38 sky130_fd_pr__pfet_g5v0d10v5 w=2.1213 l=1.4142
vd38 d38 0 -2.25
vg38 g38 0 -4.5
vb38 b38 0 -0.5
x39 d39 g39 0 b39 sky130_fd_pr__pfet_g5v0d10v5 w=3.873 l=1.4142
vd39 d39 0 -2.25
vg39 g39 0 -4.5
vb39 b39 0 -0.5
x40 d40 g40 0 b40 sky130_fd_pr__pfet_g5v0d10v5 w=5.9161 l=1.4142
vd40 d40 0 -2.25
vg40 g40 0 -4.5
vb40 b40 0 -0.5
x41 d41 g41 0 b41 sky130_fd_pr__pfet_g5v0d10v5 w=8.3666 l=1.4142
vd41 d41 0 -2.25
vg41 g41 0 -4.5
vb41 b41 0 -0.5
x42 d42 g42 0 b42 sky130_fd_pr__pfet_g5v0d10v5 w=12.2474 l=1.4142
vd42 d42 0 -2.25
vg42 g42 0 -4.5
vb42 b42 0 -0.5
x43 d43 g43 0 b43 sky130_fd_pr__pfet_g5v0d10v5 w=17.3205 l=1.4142
vd43 d43 0 -2.25
vg43 g43 0 -4.5
vb43 b43 0 -0.5
x44 d44 g44 0 b44 sky130_fd_pr__pfet_g5v0d10v5 w=44.7214 l=1.4142
vd44 d44 0 -2.25
vg44 g44 0 -4.5
vb44 b44 0 -0.5
x45 d45 g45 0 b45 sky130_fd_pr__pfet_g5v0d10v5 w=0.5422 l=2.8284
vd45 d45 0 -2.25
vg45 g45 0 -4.5
vb45 b45 0 -0.5
x46 d46 g46 0 b46 sky130_fd_pr__pfet_g5v0d10v5 w=0.7246 l=2.8284
vd46 d46 0 -2.25
vg46 g46 0 -4.5
vb46 b46 0 -0.5
x47 d47 g47 0 b47 sky130_fd_pr__pfet_g5v0d10v5 w=0.866 l=2.8284
vd47 d47 0 -2.25
vg47 g47 0 -4.5
vb47 b47 0 -0.5
x48 d48 g48 0 b48 sky130_fd_pr__pfet_g5v0d10v5 w=1.2247 l=2.8284
vd48 d48 0 -2.25
vg48 g48 0 -4.5
vb48 b48 0 -0.5
x49 d49 g49 0 b49 sky130_fd_pr__pfet_g5v0d10v5 w=2.1213 l=2.8284
vd49 d49 0 -2.25
vg49 g49 0 -4.5
vb49 b49 0 -0.5
x50 d50 g50 0 b50 sky130_fd_pr__pfet_g5v0d10v5 w=3.873 l=2.8284
vd50 d50 0 -2.25
vg50 g50 0 -4.5
vb50 b50 0 -0.5
x51 d51 g51 0 b51 sky130_fd_pr__pfet_g5v0d10v5 w=5.9161 l=2.8284
vd51 d51 0 -2.25
vg51 g51 0 -4.5
vb51 b51 0 -0.5
x52 d52 g52 0 b52 sky130_fd_pr__pfet_g5v0d10v5 w=8.3666 l=2.8284
vd52 d52 0 -2.25
vg52 g52 0 -4.5
vb52 b52 0 -0.5
x53 d53 g53 0 b53 sky130_fd_pr__pfet_g5v0d10v5 w=12.2474 l=2.8284
vd53 d53 0 -2.25
vg53 g53 0 -4.5
vb53 b53 0 -0.5
x54 d54 g54 0 b54 sky130_fd_pr__pfet_g5v0d10v5 w=17.3205 l=2.8284
vd54 d54 0 -2.25
vg54 g54 0 -4.5
vb54 b54 0 -0.5
x55 d55 g55 0 b55 sky130_fd_pr__pfet_g5v0d10v5 w=44.7214 l=2.8284
vd55 d55 0 -2.25
vg55 g55 0 -4.5
vb55 b55 0 -0.5
x56 d56 g56 0 b56 sky130_fd_pr__pfet_g5v0d10v5 w=0.5422 l=5.6569
vd56 d56 0 -2.25
vg56 g56 0 -4.5
vb56 b56 0 -0.5
x57 d57 g57 0 b57 sky130_fd_pr__pfet_g5v0d10v5 w=0.7246 l=5.6569
vd57 d57 0 -2.25
vg57 g57 0 -4.5
vb57 b57 0 -0.5
x58 d58 g58 0 b58 sky130_fd_pr__pfet_g5v0d10v5 w=0.866 l=5.6569
vd58 d58 0 -2.25
vg58 g58 0 -4.5
vb58 b58 0 -0.5
x59 d59 g59 0 b59 sky130_fd_pr__pfet_g5v0d10v5 w=1.2247 l=5.6569
vd59 d59 0 -2.25
vg59 g59 0 -4.5
vb59 b59 0 -0.5
x60 d60 g60 0 b60 sky130_fd_pr__pfet_g5v0d10v5 w=2.1213 l=5.6569
vd60 d60 0 -2.25
vg60 g60 0 -4.5
vb60 b60 0 -0.5
x61 d61 g61 0 b61 sky130_fd_pr__pfet_g5v0d10v5 w=3.873 l=5.6569
vd61 d61 0 -2.25
vg61 g61 0 -4.5
vb61 b61 0 -0.5
x62 d62 g62 0 b62 sky130_fd_pr__pfet_g5v0d10v5 w=5.9161 l=5.6569
vd62 d62 0 -2.25
vg62 g62 0 -4.5
vb62 b62 0 -0.5
x63 d63 g63 0 b63 sky130_fd_pr__pfet_g5v0d10v5 w=8.3666 l=5.6569
vd63 d63 0 -2.25
vg63 g63 0 -4.5
vb63 b63 0 -0.5
x64 d64 g64 0 b64 sky130_fd_pr__pfet_g5v0d10v5 w=12.2474 l=5.6569
vd64 d64 0 -2.25
vg64 g64 0 -4.5
vb64 b64 0 -0.5
x65 d65 g65 0 b65 sky130_fd_pr__pfet_g5v0d10v5 w=17.3205 l=5.6569
vd65 d65 0 -2.25
vg65 g65 0 -4.5
vb65 b65 0 -0.5
x66 d66 g66 0 b66 sky130_fd_pr__pfet_g5v0d10v5 w=44.7214 l=5.6569
vd66 d66 0 -2.25
vg66 g66 0 -4.5
vb66 b66 0 -0.5
x67 d67 g67 0 b67 sky130_fd_pr__pfet_g5v0d10v5 w=0.5422 l=12.6491
vd67 d67 0 -2.25
vg67 g67 0 -4.5
vb67 b67 0 -0.5
x68 d68 g68 0 b68 sky130_fd_pr__pfet_g5v0d10v5 w=0.7246 l=12.6491
vd68 d68 0 -2.25
vg68 g68 0 -4.5
vb68 b68 0 -0.5
x69 d69 g69 0 b69 sky130_fd_pr__pfet_g5v0d10v5 w=0.866 l=12.6491
vd69 d69 0 -2.25
vg69 g69 0 -4.5
vb69 b69 0 -0.5
x70 d70 g70 0 b70 sky130_fd_pr__pfet_g5v0d10v5 w=1.2247 l=12.6491
vd70 d70 0 -2.25
vg70 g70 0 -4.5
vb70 b70 0 -0.5
x71 d71 g71 0 b71 sky130_fd_pr__pfet_g5v0d10v5 w=2.1213 l=12.6491
vd71 d71 0 -2.25
vg71 g71 0 -4.5
vb71 b71 0 -0.5
x72 d72 g72 0 b72 sky130_fd_pr__pfet_g5v0d10v5 w=3.873 l=12.6491
vd72 d72 0 -2.25
vg72 g72 0 -4.5
vb72 b72 0 -0.5
x73 d73 g73 0 b73 sky130_fd_pr__pfet_g5v0d10v5 w=5.9161 l=12.6491
vd73 d73 0 -2.25
vg73 g73 0 -4.5
vb73 b73 0 -0.5
x74 d74 g74 0 b74 sky130_fd_pr__pfet_g5v0d10v5 w=8.3666 l=12.6491
vd74 d74 0 -2.25
vg74 g74 0 -4.5
vb74 b74 0 -0.5
x75 d75 g75 0 b75 sky130_fd_pr__pfet_g5v0d10v5 w=12.2474 l=12.6491
vd75 d75 0 -2.25
vg75 g75 0 -4.5
vb75 b75 0 -0.5
x76 d76 g76 0 b76 sky130_fd_pr__pfet_g5v0d10v5 w=17.3205 l=12.6491
vd76 d76 0 -2.25
vg76 g76 0 -4.5
vb76 b76 0 -0.5
x77 d77 g77 0 b77 sky130_fd_pr__pfet_g5v0d10v5 w=44.7214 l=12.6491
vd77 d77 0 -2.25
vg77 g77 0 -4.5
vb77 b77 0 -0.5
x78 d78 g78 0 b78 sky130_fd_pr__pfet_g5v0d10v5 w=0.5422 l=44.7214
vd78 d78 0 -2.25
vg78 g78 0 -4.5
vb78 b78 0 -0.5
x79 d79 g79 0 b79 sky130_fd_pr__pfet_g5v0d10v5 w=0.7246 l=44.7214
vd79 d79 0 -2.25
vg79 g79 0 -4.5
vb79 b79 0 -0.5
x80 d80 g80 0 b80 sky130_fd_pr__pfet_g5v0d10v5 w=0.866 l=44.7214
vd80 d80 0 -2.25
vg80 g80 0 -4.5
vb80 b80 0 -0.5
x81 d81 g81 0 b81 sky130_fd_pr__pfet_g5v0d10v5 w=1.2247 l=44.7214
vd81 d81 0 -2.25
vg81 g81 0 -4.5
vb81 b81 0 -0.5
x82 d82 g82 0 b82 sky130_fd_pr__pfet_g5v0d10v5 w=2.1213 l=44.7214
vd82 d82 0 -2.25
vg82 g82 0 -4.5
vb82 b82 0 -0.5
x83 d83 g83 0 b83 sky130_fd_pr__pfet_g5v0d10v5 w=3.873 l=44.7214
vd83 d83 0 -2.25
vg83 g83 0 -4.5
vb83 b83 0 -0.5
x84 d84 g84 0 b84 sky130_fd_pr__pfet_g5v0d10v5 w=5.9161 l=44.7214
vd84 d84 0 -2.25
vg84 g84 0 -4.5
vb84 b84 0 -0.5
x85 d85 g85 0 b85 sky130_fd_pr__pfet_g5v0d10v5 w=8.3666 l=44.7214
vd85 d85 0 -2.25
vg85 g85 0 -4.5
vb85 b85 0 -0.5
x86 d86 g86 0 b86 sky130_fd_pr__pfet_g5v0d10v5 w=12.2474 l=44.7214
vd86 d86 0 -2.25
vg86 g86 0 -4.5
vb86 b86 0 -0.5
x87 d87 g87 0 b87 sky130_fd_pr__pfet_g5v0d10v5 w=17.3205 l=44.7214
vd87 d87 0 -2.25
vg87 g87 0 -4.5
vb87 b87 0 -0.5
x88 d88 g88 0 b88 sky130_fd_pr__pfet_g5v0d10v5 w=44.7214 l=44.7214
vd88 d88 0 -2.25
vg88 g88 0 -4.5
vb88 b88 0 -0.5
.op
.end
