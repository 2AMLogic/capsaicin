* The pinned sky130 `pfet_01v8_lvt` card at the `tt` corner at 125 C: the instances of
* `pinned_sky130_pfet_01v8_lvt_bins.sp`, one at the centre of every bin of the card, 48 bins,
* at a forward body bias: the drain at half the supply of the saturation deck, the gate at
* that supply and the body forward (`Vds = -0.9 V`, `Vgs = -1.8 V`, `Vbs = -0.5 V`).
* The body junction conducts here; `ibs`, `ibd`, `gbs` and `gbd` are held beside the channel.
* The MOSFET inside the wrapper is `msky130_fd_pr__pfet_01v8_lvt`.
* The centre of a bin is the geometric mean of its edges, so that no instance sits on one;
* the sizes are in micrometres, as the library's `.option scale=1u` sets.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin and
* evaluates the bin's expressions and geometry terms.
* The drain, gate and body sources are negated, as the main deck has them.
* Channel and junction quantities use the docs/models.md tolerance; the deck needs
* `CAPSAICIN_PDK_SKY130` and is skipped without it.
* observe: @m.x1.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x1.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x1.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x1.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x1.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x1.msky130_fd_pr__pfet_01v8_lvt[id] @m.x1.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x1.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x1.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x1.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x1.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x1.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x1.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x2.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x2.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x2.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x2.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x2.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x2.msky130_fd_pr__pfet_01v8_lvt[id] @m.x2.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x2.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x2.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x2.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x2.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x2.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x2.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x3.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x3.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x3.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x3.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x3.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x3.msky130_fd_pr__pfet_01v8_lvt[id] @m.x3.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x3.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x3.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x3.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x3.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x3.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x3.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x4.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x4.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x4.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x4.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x4.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x4.msky130_fd_pr__pfet_01v8_lvt[id] @m.x4.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x4.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x4.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x4.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x4.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x4.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x4.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x5.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x5.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x5.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x5.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x5.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x5.msky130_fd_pr__pfet_01v8_lvt[id] @m.x5.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x5.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x5.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x5.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x5.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x5.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x5.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x6.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x6.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x6.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x6.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x6.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x6.msky130_fd_pr__pfet_01v8_lvt[id] @m.x6.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x6.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x6.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x6.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x6.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x6.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x6.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x7.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x7.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x7.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x7.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x7.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x7.msky130_fd_pr__pfet_01v8_lvt[id] @m.x7.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x7.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x7.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x7.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x7.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x7.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x7.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x8.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x8.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x8.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x8.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x8.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x8.msky130_fd_pr__pfet_01v8_lvt[id] @m.x8.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x8.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x8.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x8.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x8.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x8.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x8.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x9.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x9.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x9.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x9.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x9.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x9.msky130_fd_pr__pfet_01v8_lvt[id] @m.x9.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x9.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x9.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x9.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x9.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x9.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x9.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x10.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x10.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x10.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x10.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x10.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x10.msky130_fd_pr__pfet_01v8_lvt[id] @m.x10.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x10.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x10.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x10.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x10.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x10.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x10.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x11.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x11.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x11.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x11.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x11.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x11.msky130_fd_pr__pfet_01v8_lvt[id] @m.x11.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x11.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x11.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x11.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x11.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x11.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x11.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x12.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x12.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x12.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x12.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x12.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x12.msky130_fd_pr__pfet_01v8_lvt[id] @m.x12.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x12.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x12.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x12.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x12.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x12.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x12.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x13.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x13.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x13.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x13.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x13.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x13.msky130_fd_pr__pfet_01v8_lvt[id] @m.x13.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x13.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x13.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x13.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x13.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x13.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x13.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x14.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x14.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x14.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x14.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x14.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x14.msky130_fd_pr__pfet_01v8_lvt[id] @m.x14.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x14.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x14.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x14.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x14.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x14.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x14.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x15.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x15.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x15.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x15.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x15.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x15.msky130_fd_pr__pfet_01v8_lvt[id] @m.x15.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x15.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x15.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x15.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x15.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x15.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x15.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x16.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x16.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x16.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x16.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x16.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x16.msky130_fd_pr__pfet_01v8_lvt[id] @m.x16.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x16.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x16.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x16.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x16.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x16.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x16.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x17.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x17.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x17.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x17.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x17.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x17.msky130_fd_pr__pfet_01v8_lvt[id] @m.x17.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x17.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x17.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x17.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x17.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x17.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x17.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x18.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x18.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x18.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x18.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x18.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x18.msky130_fd_pr__pfet_01v8_lvt[id] @m.x18.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x18.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x18.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x18.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x18.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x18.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x18.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x19.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x19.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x19.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x19.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x19.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x19.msky130_fd_pr__pfet_01v8_lvt[id] @m.x19.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x19.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x19.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x19.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x19.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x19.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x19.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x20.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x20.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x20.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x20.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x20.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x20.msky130_fd_pr__pfet_01v8_lvt[id] @m.x20.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x20.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x20.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x20.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x20.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x20.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x20.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x21.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x21.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x21.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x21.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x21.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x21.msky130_fd_pr__pfet_01v8_lvt[id] @m.x21.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x21.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x21.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x21.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x21.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x21.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x21.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x22.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x22.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x22.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x22.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x22.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x22.msky130_fd_pr__pfet_01v8_lvt[id] @m.x22.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x22.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x22.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x22.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x22.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x22.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x22.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x23.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x23.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x23.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x23.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x23.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x23.msky130_fd_pr__pfet_01v8_lvt[id] @m.x23.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x23.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x23.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x23.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x23.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x23.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x23.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x24.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x24.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x24.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x24.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x24.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x24.msky130_fd_pr__pfet_01v8_lvt[id] @m.x24.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x24.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x24.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x24.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x24.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x24.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x24.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x25.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x25.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x25.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x25.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x25.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x25.msky130_fd_pr__pfet_01v8_lvt[id] @m.x25.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x25.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x25.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x25.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x25.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x25.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x25.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x26.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x26.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x26.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x26.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x26.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x26.msky130_fd_pr__pfet_01v8_lvt[id] @m.x26.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x26.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x26.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x26.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x26.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x26.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x26.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x27.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x27.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x27.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x27.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x27.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x27.msky130_fd_pr__pfet_01v8_lvt[id] @m.x27.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x27.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x27.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x27.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x27.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x27.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x27.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x28.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x28.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x28.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x28.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x28.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x28.msky130_fd_pr__pfet_01v8_lvt[id] @m.x28.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x28.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x28.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x28.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x28.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x28.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x28.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x29.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x29.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x29.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x29.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x29.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x29.msky130_fd_pr__pfet_01v8_lvt[id] @m.x29.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x29.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x29.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x29.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x29.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x29.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x29.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x30.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x30.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x30.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x30.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x30.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x30.msky130_fd_pr__pfet_01v8_lvt[id] @m.x30.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x30.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x30.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x30.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x30.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x30.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x30.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x31.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x31.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x31.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x31.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x31.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x31.msky130_fd_pr__pfet_01v8_lvt[id] @m.x31.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x31.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x31.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x31.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x31.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x31.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x31.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x32.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x32.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x32.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x32.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x32.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x32.msky130_fd_pr__pfet_01v8_lvt[id] @m.x32.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x32.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x32.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x32.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x32.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x32.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x32.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x33.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x33.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x33.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x33.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x33.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x33.msky130_fd_pr__pfet_01v8_lvt[id] @m.x33.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x33.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x33.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x33.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x33.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x33.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x33.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x34.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x34.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x34.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x34.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x34.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x34.msky130_fd_pr__pfet_01v8_lvt[id] @m.x34.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x34.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x34.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x34.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x34.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x34.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x34.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x35.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x35.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x35.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x35.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x35.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x35.msky130_fd_pr__pfet_01v8_lvt[id] @m.x35.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x35.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x35.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x35.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x35.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x35.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x35.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x36.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x36.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x36.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x36.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x36.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x36.msky130_fd_pr__pfet_01v8_lvt[id] @m.x36.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x36.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x36.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x36.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x36.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x36.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x36.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x37.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x37.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x37.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x37.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x37.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x37.msky130_fd_pr__pfet_01v8_lvt[id] @m.x37.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x37.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x37.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x37.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x37.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x37.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x37.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x38.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x38.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x38.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x38.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x38.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x38.msky130_fd_pr__pfet_01v8_lvt[id] @m.x38.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x38.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x38.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x38.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x38.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x38.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x38.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x39.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x39.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x39.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x39.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x39.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x39.msky130_fd_pr__pfet_01v8_lvt[id] @m.x39.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x39.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x39.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x39.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x39.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x39.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x39.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x40.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x40.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x40.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x40.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x40.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x40.msky130_fd_pr__pfet_01v8_lvt[id] @m.x40.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x40.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x40.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x40.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x40.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x40.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x40.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x41.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x41.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x41.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x41.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x41.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x41.msky130_fd_pr__pfet_01v8_lvt[id] @m.x41.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x41.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x41.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x41.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x41.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x41.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x41.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x42.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x42.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x42.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x42.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x42.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x42.msky130_fd_pr__pfet_01v8_lvt[id] @m.x42.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x42.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x42.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x42.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x42.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x42.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x42.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x43.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x43.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x43.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x43.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x43.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x43.msky130_fd_pr__pfet_01v8_lvt[id] @m.x43.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x43.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x43.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x43.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x43.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x43.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x43.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x44.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x44.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x44.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x44.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x44.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x44.msky130_fd_pr__pfet_01v8_lvt[id] @m.x44.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x44.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x44.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x44.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x44.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x44.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x44.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x45.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x45.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x45.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x45.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x45.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x45.msky130_fd_pr__pfet_01v8_lvt[id] @m.x45.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x45.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x45.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x45.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x45.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x45.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x45.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x46.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x46.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x46.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x46.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x46.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x46.msky130_fd_pr__pfet_01v8_lvt[id] @m.x46.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x46.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x46.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x46.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x46.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x46.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x46.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x47.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x47.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x47.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x47.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x47.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x47.msky130_fd_pr__pfet_01v8_lvt[id] @m.x47.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x47.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x47.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x47.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x47.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x47.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x47.msky130_fd_pr__pfet_01v8_lvt[gbd] @m.x48.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x48.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x48.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x48.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x48.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x48.msky130_fd_pr__pfet_01v8_lvt[id] @m.x48.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x48.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x48.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x48.msky130_fd_pr__pfet_01v8_lvt[ibs] @m.x48.msky130_fd_pr__pfet_01v8_lvt[ibd] @m.x48.msky130_fd_pr__pfet_01v8_lvt[gbs] @m.x48.msky130_fd_pr__pfet_01v8_lvt[gbd]
* reltol: 1e-3
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 125
x1 d1 g1 0 b1 sky130_fd_pr__pfet_01v8_lvt w=0.4806 l=0.4183
vd1 d1 0 -0.9
vg1 g1 0 -1.8
vb1 b1 0 -0.5
x2 d2 g2 0 b2 sky130_fd_pr__pfet_01v8_lvt w=0.7416 l=0.4183
vd2 d2 0 -0.9
vg2 g2 0 -1.8
vb2 b2 0 -0.5
x3 d3 g3 0 b3 sky130_fd_pr__pfet_01v8_lvt w=1.7321 l=0.4183
vd3 d3 0 -0.9
vg3 g3 0 -1.8
vb3 b3 0 -0.5
x4 d4 g4 0 b4 sky130_fd_pr__pfet_01v8_lvt w=3.873 l=0.4183
vd4 d4 0 -0.9
vg4 g4 0 -1.8
vb4 b4 0 -0.5
x5 d5 g5 0 b5 sky130_fd_pr__pfet_01v8_lvt w=5.9161 l=0.4183
vd5 d5 0 -0.9
vg5 g5 0 -1.8
vb5 b5 0 -0.5
x6 d6 g6 0 b6 sky130_fd_pr__pfet_01v8_lvt w=26.4575 l=0.4183
vd6 d6 0 -0.9
vg6 g6 0 -1.8
vb6 b6 0 -0.5
x7 d7 g7 0 b7 sky130_fd_pr__pfet_01v8_lvt w=0.4806 l=0.7071
vd7 d7 0 -0.9
vg7 g7 0 -1.8
vb7 b7 0 -0.5
x8 d8 g8 0 b8 sky130_fd_pr__pfet_01v8_lvt w=0.7416 l=0.7071
vd8 d8 0 -0.9
vg8 g8 0 -1.8
vb8 b8 0 -0.5
x9 d9 g9 0 b9 sky130_fd_pr__pfet_01v8_lvt w=1.7321 l=0.7071
vd9 d9 0 -0.9
vg9 g9 0 -1.8
vb9 b9 0 -0.5
x10 d10 g10 0 b10 sky130_fd_pr__pfet_01v8_lvt w=3.873 l=0.7071
vd10 d10 0 -0.9
vg10 g10 0 -1.8
vb10 b10 0 -0.5
x11 d11 g11 0 b11 sky130_fd_pr__pfet_01v8_lvt w=5.9161 l=0.7071
vd11 d11 0 -0.9
vg11 g11 0 -1.8
vb11 b11 0 -0.5
x12 d12 g12 0 b12 sky130_fd_pr__pfet_01v8_lvt w=26.4575 l=0.7071
vd12 d12 0 -0.9
vg12 g12 0 -1.8
vb12 b12 0 -0.5
x13 d13 g13 0 b13 sky130_fd_pr__pfet_01v8_lvt w=0.4806 l=1.2247
vd13 d13 0 -0.9
vg13 g13 0 -1.8
vb13 b13 0 -0.5
x14 d14 g14 0 b14 sky130_fd_pr__pfet_01v8_lvt w=0.7416 l=1.2247
vd14 d14 0 -0.9
vg14 g14 0 -1.8
vb14 b14 0 -0.5
x15 d15 g15 0 b15 sky130_fd_pr__pfet_01v8_lvt w=1.7321 l=1.2247
vd15 d15 0 -0.9
vg15 g15 0 -1.8
vb15 b15 0 -0.5
x16 d16 g16 0 b16 sky130_fd_pr__pfet_01v8_lvt w=3.873 l=1.2247
vd16 d16 0 -0.9
vg16 g16 0 -1.8
vb16 b16 0 -0.5
x17 d17 g17 0 b17 sky130_fd_pr__pfet_01v8_lvt w=5.9161 l=1.2247
vd17 d17 0 -0.9
vg17 g17 0 -1.8
vb17 b17 0 -0.5
x18 d18 g18 0 b18 sky130_fd_pr__pfet_01v8_lvt w=26.4575 l=1.2247
vd18 d18 0 -0.9
vg18 g18 0 -1.8
vb18 b18 0 -0.5
x19 d19 g19 0 b19 sky130_fd_pr__pfet_01v8_lvt w=0.4806 l=1.7321
vd19 d19 0 -0.9
vg19 g19 0 -1.8
vb19 b19 0 -0.5
x20 d20 g20 0 b20 sky130_fd_pr__pfet_01v8_lvt w=0.7416 l=1.7321
vd20 d20 0 -0.9
vg20 g20 0 -1.8
vb20 b20 0 -0.5
x21 d21 g21 0 b21 sky130_fd_pr__pfet_01v8_lvt w=1.7321 l=1.7321
vd21 d21 0 -0.9
vg21 g21 0 -1.8
vb21 b21 0 -0.5
x22 d22 g22 0 b22 sky130_fd_pr__pfet_01v8_lvt w=3.873 l=1.7321
vd22 d22 0 -0.9
vg22 g22 0 -1.8
vb22 b22 0 -0.5
x23 d23 g23 0 b23 sky130_fd_pr__pfet_01v8_lvt w=5.9161 l=1.7321
vd23 d23 0 -0.9
vg23 g23 0 -1.8
vb23 b23 0 -0.5
x24 d24 g24 0 b24 sky130_fd_pr__pfet_01v8_lvt w=26.4575 l=1.7321
vd24 d24 0 -0.9
vg24 g24 0 -1.8
vb24 b24 0 -0.5
x25 d25 g25 0 b25 sky130_fd_pr__pfet_01v8_lvt w=0.4806 l=2.8284
vd25 d25 0 -0.9
vg25 g25 0 -1.8
vb25 b25 0 -0.5
x26 d26 g26 0 b26 sky130_fd_pr__pfet_01v8_lvt w=0.7416 l=2.8284
vd26 d26 0 -0.9
vg26 g26 0 -1.8
vb26 b26 0 -0.5
x27 d27 g27 0 b27 sky130_fd_pr__pfet_01v8_lvt w=1.7321 l=2.8284
vd27 d27 0 -0.9
vg27 g27 0 -1.8
vb27 b27 0 -0.5
x28 d28 g28 0 b28 sky130_fd_pr__pfet_01v8_lvt w=3.873 l=2.8284
vd28 d28 0 -0.9
vg28 g28 0 -1.8
vb28 b28 0 -0.5
x29 d29 g29 0 b29 sky130_fd_pr__pfet_01v8_lvt w=5.9161 l=2.8284
vd29 d29 0 -0.9
vg29 g29 0 -1.8
vb29 b29 0 -0.5
x30 d30 g30 0 b30 sky130_fd_pr__pfet_01v8_lvt w=26.4575 l=2.8284
vd30 d30 0 -0.9
vg30 g30 0 -1.8
vb30 b30 0 -0.5
x31 d31 g31 0 b31 sky130_fd_pr__pfet_01v8_lvt w=0.4806 l=5.6569
vd31 d31 0 -0.9
vg31 g31 0 -1.8
vb31 b31 0 -0.5
x32 d32 g32 0 b32 sky130_fd_pr__pfet_01v8_lvt w=0.7416 l=5.6569
vd32 d32 0 -0.9
vg32 g32 0 -1.8
vb32 b32 0 -0.5
x33 d33 g33 0 b33 sky130_fd_pr__pfet_01v8_lvt w=1.7321 l=5.6569
vd33 d33 0 -0.9
vg33 g33 0 -1.8
vb33 b33 0 -0.5
x34 d34 g34 0 b34 sky130_fd_pr__pfet_01v8_lvt w=3.873 l=5.6569
vd34 d34 0 -0.9
vg34 g34 0 -1.8
vb34 b34 0 -0.5
x35 d35 g35 0 b35 sky130_fd_pr__pfet_01v8_lvt w=5.9161 l=5.6569
vd35 d35 0 -0.9
vg35 g35 0 -1.8
vb35 b35 0 -0.5
x36 d36 g36 0 b36 sky130_fd_pr__pfet_01v8_lvt w=26.4575 l=5.6569
vd36 d36 0 -0.9
vg36 g36 0 -1.8
vb36 b36 0 -0.5
x37 d37 g37 0 b37 sky130_fd_pr__pfet_01v8_lvt w=0.4806 l=12.6491
vd37 d37 0 -0.9
vg37 g37 0 -1.8
vb37 b37 0 -0.5
x38 d38 g38 0 b38 sky130_fd_pr__pfet_01v8_lvt w=0.7416 l=12.6491
vd38 d38 0 -0.9
vg38 g38 0 -1.8
vb38 b38 0 -0.5
x39 d39 g39 0 b39 sky130_fd_pr__pfet_01v8_lvt w=1.7321 l=12.6491
vd39 d39 0 -0.9
vg39 g39 0 -1.8
vb39 b39 0 -0.5
x40 d40 g40 0 b40 sky130_fd_pr__pfet_01v8_lvt w=3.873 l=12.6491
vd40 d40 0 -0.9
vg40 g40 0 -1.8
vb40 b40 0 -0.5
x41 d41 g41 0 b41 sky130_fd_pr__pfet_01v8_lvt w=5.9161 l=12.6491
vd41 d41 0 -0.9
vg41 g41 0 -1.8
vb41 b41 0 -0.5
x42 d42 g42 0 b42 sky130_fd_pr__pfet_01v8_lvt w=26.4575 l=12.6491
vd42 d42 0 -0.9
vg42 g42 0 -1.8
vb42 b42 0 -0.5
x43 d43 g43 0 b43 sky130_fd_pr__pfet_01v8_lvt w=0.4806 l=44.7214
vd43 d43 0 -0.9
vg43 g43 0 -1.8
vb43 b43 0 -0.5
x44 d44 g44 0 b44 sky130_fd_pr__pfet_01v8_lvt w=0.7416 l=44.7214
vd44 d44 0 -0.9
vg44 g44 0 -1.8
vb44 b44 0 -0.5
x45 d45 g45 0 b45 sky130_fd_pr__pfet_01v8_lvt w=1.7321 l=44.7214
vd45 d45 0 -0.9
vg45 g45 0 -1.8
vb45 b45 0 -0.5
x46 d46 g46 0 b46 sky130_fd_pr__pfet_01v8_lvt w=3.873 l=44.7214
vd46 d46 0 -0.9
vg46 g46 0 -1.8
vb46 b46 0 -0.5
x47 d47 g47 0 b47 sky130_fd_pr__pfet_01v8_lvt w=5.9161 l=44.7214
vd47 d47 0 -0.9
vg47 g47 0 -1.8
vb47 b47 0 -0.5
x48 d48 g48 0 b48 sky130_fd_pr__pfet_01v8_lvt w=26.4575 l=44.7214
vd48 d48 0 -0.9
vg48 g48 0 -1.8
vb48 b48 0 -0.5
.op
.end
