* The pinned sky130 `nfet_01v8_lvt` card at the `tt` corner at 125 C: the instances of
* `pinned_sky130_nfet_01v8_lvt_bins.sp`, one at the centre of every bin of the card, 88 bins,
* at a forward body bias: the drain at half the supply of the saturation deck, the gate at
* that supply and the body forward (`Vds = 0.9 V`, `Vgs = 1.8 V`, `Vbs = 0.5 V`).
* The body junction conducts here; `ibs`, `ibd`, `gbs` and `gbd` are held beside the channel.
* The MOSFET inside the wrapper is `msky130_fd_pr__nfet_01v8_lvt`.
* The centre of a bin is the geometric mean of its edges, so that no instance sits on one;
* the sizes are in micrometres, as the library's `.option scale=1u` sets.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin and
* evaluates the bin's expressions and geometry terms.
* Channel and junction quantities use the docs/models.md tolerance; the deck needs
* `CAPSAICIN_PDK_SKY130` and is skipped without it.
* observe: @m.x1.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x1.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x1.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x1.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x1.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x1.msky130_fd_pr__nfet_01v8_lvt[id] @m.x1.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x1.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x1.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x1.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x1.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x1.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x1.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x2.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x2.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x2.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x2.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x2.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x2.msky130_fd_pr__nfet_01v8_lvt[id] @m.x2.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x2.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x2.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x2.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x2.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x2.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x2.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x3.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x3.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x3.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x3.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x3.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x3.msky130_fd_pr__nfet_01v8_lvt[id] @m.x3.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x3.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x3.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x3.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x3.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x3.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x3.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x4.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x4.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x4.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x4.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x4.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x4.msky130_fd_pr__nfet_01v8_lvt[id] @m.x4.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x4.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x4.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x4.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x4.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x4.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x4.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x5.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x5.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x5.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x5.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x5.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x5.msky130_fd_pr__nfet_01v8_lvt[id] @m.x5.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x5.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x5.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x5.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x5.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x5.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x5.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x6.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x6.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x6.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x6.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x6.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x6.msky130_fd_pr__nfet_01v8_lvt[id] @m.x6.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x6.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x6.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x6.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x6.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x6.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x6.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x7.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x7.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x7.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x7.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x7.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x7.msky130_fd_pr__nfet_01v8_lvt[id] @m.x7.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x7.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x7.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x7.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x7.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x7.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x7.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x8.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x8.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x8.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x8.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x8.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x8.msky130_fd_pr__nfet_01v8_lvt[id] @m.x8.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x8.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x8.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x8.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x8.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x8.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x8.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x9.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x9.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x9.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x9.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x9.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x9.msky130_fd_pr__nfet_01v8_lvt[id] @m.x9.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x9.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x9.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x9.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x9.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x9.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x9.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x10.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x10.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x10.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x10.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x10.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x10.msky130_fd_pr__nfet_01v8_lvt[id] @m.x10.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x10.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x10.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x10.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x10.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x10.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x10.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x11.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x11.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x11.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x11.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x11.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x11.msky130_fd_pr__nfet_01v8_lvt[id] @m.x11.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x11.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x11.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x11.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x11.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x11.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x11.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x12.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x12.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x12.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x12.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x12.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x12.msky130_fd_pr__nfet_01v8_lvt[id] @m.x12.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x12.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x12.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x12.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x12.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x12.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x12.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x13.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x13.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x13.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x13.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x13.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x13.msky130_fd_pr__nfet_01v8_lvt[id] @m.x13.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x13.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x13.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x13.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x13.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x13.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x13.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x14.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x14.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x14.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x14.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x14.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x14.msky130_fd_pr__nfet_01v8_lvt[id] @m.x14.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x14.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x14.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x14.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x14.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x14.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x14.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x15.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x15.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x15.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x15.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x15.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x15.msky130_fd_pr__nfet_01v8_lvt[id] @m.x15.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x15.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x15.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x15.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x15.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x15.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x15.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x16.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x16.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x16.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x16.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x16.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x16.msky130_fd_pr__nfet_01v8_lvt[id] @m.x16.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x16.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x16.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x16.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x16.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x16.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x16.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x17.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x17.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x17.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x17.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x17.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x17.msky130_fd_pr__nfet_01v8_lvt[id] @m.x17.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x17.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x17.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x17.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x17.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x17.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x17.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x18.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x18.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x18.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x18.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x18.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x18.msky130_fd_pr__nfet_01v8_lvt[id] @m.x18.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x18.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x18.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x18.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x18.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x18.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x18.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x19.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x19.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x19.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x19.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x19.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x19.msky130_fd_pr__nfet_01v8_lvt[id] @m.x19.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x19.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x19.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x19.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x19.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x19.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x19.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x20.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x20.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x20.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x20.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x20.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x20.msky130_fd_pr__nfet_01v8_lvt[id] @m.x20.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x20.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x20.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x20.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x20.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x20.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x20.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x21.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x21.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x21.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x21.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x21.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x21.msky130_fd_pr__nfet_01v8_lvt[id] @m.x21.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x21.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x21.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x21.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x21.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x21.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x21.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x22.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x22.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x22.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x22.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x22.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x22.msky130_fd_pr__nfet_01v8_lvt[id] @m.x22.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x22.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x22.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x22.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x22.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x22.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x22.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x23.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x23.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x23.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x23.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x23.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x23.msky130_fd_pr__nfet_01v8_lvt[id] @m.x23.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x23.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x23.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x23.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x23.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x23.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x23.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x24.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x24.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x24.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x24.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x24.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x24.msky130_fd_pr__nfet_01v8_lvt[id] @m.x24.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x24.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x24.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x24.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x24.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x24.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x24.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x25.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x25.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x25.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x25.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x25.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x25.msky130_fd_pr__nfet_01v8_lvt[id] @m.x25.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x25.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x25.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x25.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x25.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x25.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x25.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x26.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x26.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x26.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x26.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x26.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x26.msky130_fd_pr__nfet_01v8_lvt[id] @m.x26.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x26.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x26.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x26.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x26.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x26.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x26.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x27.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x27.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x27.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x27.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x27.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x27.msky130_fd_pr__nfet_01v8_lvt[id] @m.x27.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x27.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x27.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x27.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x27.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x27.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x27.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x28.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x28.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x28.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x28.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x28.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x28.msky130_fd_pr__nfet_01v8_lvt[id] @m.x28.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x28.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x28.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x28.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x28.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x28.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x28.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x29.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x29.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x29.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x29.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x29.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x29.msky130_fd_pr__nfet_01v8_lvt[id] @m.x29.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x29.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x29.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x29.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x29.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x29.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x29.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x30.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x30.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x30.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x30.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x30.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x30.msky130_fd_pr__nfet_01v8_lvt[id] @m.x30.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x30.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x30.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x30.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x30.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x30.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x30.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x31.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x31.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x31.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x31.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x31.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x31.msky130_fd_pr__nfet_01v8_lvt[id] @m.x31.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x31.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x31.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x31.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x31.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x31.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x31.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x32.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x32.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x32.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x32.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x32.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x32.msky130_fd_pr__nfet_01v8_lvt[id] @m.x32.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x32.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x32.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x32.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x32.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x32.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x32.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x33.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x33.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x33.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x33.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x33.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x33.msky130_fd_pr__nfet_01v8_lvt[id] @m.x33.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x33.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x33.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x33.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x33.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x33.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x33.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x34.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x34.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x34.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x34.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x34.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x34.msky130_fd_pr__nfet_01v8_lvt[id] @m.x34.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x34.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x34.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x34.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x34.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x34.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x34.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x35.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x35.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x35.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x35.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x35.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x35.msky130_fd_pr__nfet_01v8_lvt[id] @m.x35.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x35.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x35.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x35.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x35.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x35.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x35.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x36.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x36.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x36.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x36.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x36.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x36.msky130_fd_pr__nfet_01v8_lvt[id] @m.x36.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x36.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x36.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x36.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x36.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x36.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x36.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x37.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x37.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x37.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x37.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x37.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x37.msky130_fd_pr__nfet_01v8_lvt[id] @m.x37.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x37.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x37.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x37.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x37.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x37.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x37.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x38.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x38.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x38.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x38.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x38.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x38.msky130_fd_pr__nfet_01v8_lvt[id] @m.x38.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x38.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x38.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x38.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x38.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x38.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x38.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x39.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x39.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x39.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x39.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x39.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x39.msky130_fd_pr__nfet_01v8_lvt[id] @m.x39.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x39.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x39.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x39.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x39.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x39.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x39.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x40.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x40.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x40.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x40.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x40.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x40.msky130_fd_pr__nfet_01v8_lvt[id] @m.x40.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x40.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x40.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x40.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x40.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x40.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x40.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x41.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x41.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x41.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x41.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x41.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x41.msky130_fd_pr__nfet_01v8_lvt[id] @m.x41.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x41.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x41.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x41.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x41.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x41.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x41.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x42.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x42.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x42.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x42.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x42.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x42.msky130_fd_pr__nfet_01v8_lvt[id] @m.x42.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x42.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x42.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x42.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x42.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x42.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x42.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x43.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x43.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x43.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x43.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x43.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x43.msky130_fd_pr__nfet_01v8_lvt[id] @m.x43.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x43.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x43.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x43.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x43.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x43.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x43.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x44.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x44.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x44.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x44.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x44.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x44.msky130_fd_pr__nfet_01v8_lvt[id] @m.x44.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x44.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x44.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x44.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x44.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x44.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x44.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x45.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x45.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x45.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x45.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x45.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x45.msky130_fd_pr__nfet_01v8_lvt[id] @m.x45.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x45.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x45.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x45.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x45.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x45.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x45.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x46.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x46.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x46.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x46.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x46.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x46.msky130_fd_pr__nfet_01v8_lvt[id] @m.x46.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x46.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x46.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x46.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x46.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x46.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x46.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x47.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x47.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x47.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x47.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x47.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x47.msky130_fd_pr__nfet_01v8_lvt[id] @m.x47.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x47.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x47.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x47.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x47.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x47.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x47.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x48.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x48.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x48.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x48.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x48.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x48.msky130_fd_pr__nfet_01v8_lvt[id] @m.x48.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x48.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x48.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x48.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x48.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x48.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x48.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x49.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x49.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x49.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x49.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x49.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x49.msky130_fd_pr__nfet_01v8_lvt[id] @m.x49.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x49.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x49.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x49.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x49.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x49.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x49.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x50.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x50.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x50.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x50.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x50.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x50.msky130_fd_pr__nfet_01v8_lvt[id] @m.x50.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x50.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x50.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x50.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x50.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x50.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x50.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x51.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x51.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x51.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x51.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x51.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x51.msky130_fd_pr__nfet_01v8_lvt[id] @m.x51.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x51.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x51.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x51.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x51.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x51.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x51.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x52.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x52.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x52.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x52.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x52.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x52.msky130_fd_pr__nfet_01v8_lvt[id] @m.x52.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x52.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x52.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x52.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x52.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x52.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x52.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x53.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x53.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x53.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x53.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x53.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x53.msky130_fd_pr__nfet_01v8_lvt[id] @m.x53.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x53.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x53.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x53.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x53.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x53.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x53.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x54.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x54.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x54.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x54.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x54.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x54.msky130_fd_pr__nfet_01v8_lvt[id] @m.x54.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x54.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x54.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x54.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x54.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x54.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x54.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x55.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x55.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x55.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x55.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x55.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x55.msky130_fd_pr__nfet_01v8_lvt[id] @m.x55.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x55.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x55.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x55.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x55.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x55.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x55.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x56.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x56.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x56.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x56.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x56.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x56.msky130_fd_pr__nfet_01v8_lvt[id] @m.x56.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x56.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x56.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x56.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x56.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x56.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x56.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x57.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x57.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x57.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x57.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x57.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x57.msky130_fd_pr__nfet_01v8_lvt[id] @m.x57.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x57.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x57.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x57.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x57.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x57.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x57.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x58.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x58.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x58.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x58.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x58.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x58.msky130_fd_pr__nfet_01v8_lvt[id] @m.x58.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x58.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x58.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x58.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x58.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x58.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x58.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x59.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x59.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x59.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x59.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x59.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x59.msky130_fd_pr__nfet_01v8_lvt[id] @m.x59.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x59.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x59.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x59.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x59.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x59.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x59.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x60.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x60.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x60.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x60.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x60.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x60.msky130_fd_pr__nfet_01v8_lvt[id] @m.x60.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x60.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x60.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x60.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x60.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x60.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x60.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x61.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x61.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x61.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x61.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x61.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x61.msky130_fd_pr__nfet_01v8_lvt[id] @m.x61.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x61.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x61.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x61.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x61.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x61.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x61.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x62.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x62.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x62.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x62.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x62.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x62.msky130_fd_pr__nfet_01v8_lvt[id] @m.x62.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x62.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x62.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x62.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x62.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x62.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x62.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x63.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x63.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x63.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x63.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x63.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x63.msky130_fd_pr__nfet_01v8_lvt[id] @m.x63.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x63.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x63.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x63.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x63.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x63.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x63.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x64.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x64.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x64.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x64.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x64.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x64.msky130_fd_pr__nfet_01v8_lvt[id] @m.x64.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x64.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x64.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x64.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x64.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x64.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x64.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x65.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x65.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x65.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x65.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x65.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x65.msky130_fd_pr__nfet_01v8_lvt[id] @m.x65.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x65.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x65.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x65.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x65.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x65.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x65.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x66.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x66.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x66.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x66.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x66.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x66.msky130_fd_pr__nfet_01v8_lvt[id] @m.x66.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x66.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x66.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x66.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x66.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x66.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x66.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x67.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x67.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x67.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x67.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x67.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x67.msky130_fd_pr__nfet_01v8_lvt[id] @m.x67.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x67.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x67.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x67.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x67.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x67.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x67.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x68.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x68.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x68.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x68.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x68.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x68.msky130_fd_pr__nfet_01v8_lvt[id] @m.x68.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x68.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x68.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x68.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x68.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x68.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x68.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x69.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x69.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x69.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x69.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x69.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x69.msky130_fd_pr__nfet_01v8_lvt[id] @m.x69.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x69.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x69.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x69.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x69.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x69.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x69.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x70.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x70.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x70.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x70.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x70.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x70.msky130_fd_pr__nfet_01v8_lvt[id] @m.x70.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x70.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x70.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x70.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x70.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x70.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x70.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x71.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x71.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x71.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x71.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x71.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x71.msky130_fd_pr__nfet_01v8_lvt[id] @m.x71.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x71.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x71.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x71.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x71.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x71.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x71.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x72.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x72.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x72.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x72.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x72.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x72.msky130_fd_pr__nfet_01v8_lvt[id] @m.x72.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x72.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x72.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x72.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x72.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x72.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x72.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x73.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x73.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x73.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x73.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x73.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x73.msky130_fd_pr__nfet_01v8_lvt[id] @m.x73.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x73.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x73.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x73.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x73.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x73.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x73.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x74.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x74.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x74.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x74.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x74.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x74.msky130_fd_pr__nfet_01v8_lvt[id] @m.x74.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x74.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x74.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x74.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x74.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x74.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x74.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x75.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x75.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x75.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x75.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x75.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x75.msky130_fd_pr__nfet_01v8_lvt[id] @m.x75.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x75.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x75.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x75.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x75.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x75.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x75.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x76.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x76.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x76.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x76.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x76.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x76.msky130_fd_pr__nfet_01v8_lvt[id] @m.x76.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x76.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x76.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x76.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x76.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x76.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x76.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x77.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x77.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x77.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x77.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x77.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x77.msky130_fd_pr__nfet_01v8_lvt[id] @m.x77.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x77.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x77.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x77.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x77.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x77.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x77.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x78.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x78.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x78.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x78.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x78.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x78.msky130_fd_pr__nfet_01v8_lvt[id] @m.x78.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x78.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x78.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x78.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x78.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x78.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x78.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x79.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x79.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x79.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x79.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x79.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x79.msky130_fd_pr__nfet_01v8_lvt[id] @m.x79.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x79.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x79.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x79.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x79.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x79.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x79.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x80.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x80.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x80.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x80.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x80.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x80.msky130_fd_pr__nfet_01v8_lvt[id] @m.x80.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x80.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x80.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x80.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x80.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x80.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x80.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x81.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x81.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x81.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x81.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x81.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x81.msky130_fd_pr__nfet_01v8_lvt[id] @m.x81.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x81.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x81.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x81.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x81.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x81.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x81.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x82.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x82.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x82.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x82.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x82.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x82.msky130_fd_pr__nfet_01v8_lvt[id] @m.x82.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x82.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x82.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x82.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x82.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x82.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x82.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x83.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x83.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x83.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x83.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x83.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x83.msky130_fd_pr__nfet_01v8_lvt[id] @m.x83.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x83.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x83.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x83.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x83.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x83.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x83.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x84.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x84.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x84.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x84.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x84.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x84.msky130_fd_pr__nfet_01v8_lvt[id] @m.x84.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x84.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x84.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x84.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x84.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x84.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x84.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x85.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x85.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x85.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x85.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x85.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x85.msky130_fd_pr__nfet_01v8_lvt[id] @m.x85.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x85.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x85.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x85.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x85.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x85.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x85.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x86.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x86.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x86.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x86.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x86.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x86.msky130_fd_pr__nfet_01v8_lvt[id] @m.x86.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x86.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x86.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x86.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x86.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x86.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x86.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x87.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x87.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x87.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x87.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x87.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x87.msky130_fd_pr__nfet_01v8_lvt[id] @m.x87.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x87.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x87.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x87.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x87.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x87.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x87.msky130_fd_pr__nfet_01v8_lvt[gbd] @m.x88.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x88.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x88.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x88.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x88.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x88.msky130_fd_pr__nfet_01v8_lvt[id] @m.x88.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x88.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x88.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x88.msky130_fd_pr__nfet_01v8_lvt[ibs] @m.x88.msky130_fd_pr__nfet_01v8_lvt[ibd] @m.x88.msky130_fd_pr__nfet_01v8_lvt[gbs] @m.x88.msky130_fd_pr__nfet_01v8_lvt[gbd]
* reltol: 1e-3
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 125
x1 d1 g1 0 b1 sky130_fd_pr__nfet_01v8_lvt w=0.4806 l=0.1643
vd1 d1 0 0.9
vg1 g1 0 1.8
vb1 b1 0 0.5
x2 d2 g2 0 b2 sky130_fd_pr__nfet_01v8_lvt w=0.5933 l=0.1643
vd2 d2 0 0.9
vg2 g2 0 1.8
vb2 b2 0 0.5
x3 d3 g3 0 b3 sky130_fd_pr__nfet_01v8_lvt w=0.7332 l=0.1643
vd3 d3 0 0.9
vg3 g3 0 1.8
vb3 b3 0 0.5
x4 d4 g4 0 b4 sky130_fd_pr__nfet_01v8_lvt w=0.9165 l=0.1643
vd4 d4 0 0.9
vg4 g4 0 1.8
vb4 b4 0 0.5
x5 d5 g5 0 b5 sky130_fd_pr__nfet_01v8_lvt w=1.2845 l=0.1643
vd5 d5 0 0.9
vg5 g5 0 1.8
vb5 b5 0 0.5
x6 d6 g6 0 b6 sky130_fd_pr__nfet_01v8_lvt w=2.2249 l=0.1643
vd6 d6 0 0.9
vg6 g6 0 1.8
vb6 b6 0 0.5
x7 d7 g7 0 b7 sky130_fd_pr__nfet_01v8_lvt w=3.005 l=0.1643
vd7 d7 0 0.9
vg7 g7 0 1.8
vb7 b7 0 0.5
x8 d8 g8 0 b8 sky130_fd_pr__nfet_01v8_lvt w=3.8794 l=0.1643
vd8 d8 0 0.9
vg8 g8 0 1.8
vb8 b8 0 0.5
x9 d9 g9 0 b9 sky130_fd_pr__nfet_01v8_lvt w=5.0249 l=0.1643
vd9 d9 0 0.9
vg9 g9 0 1.8
vb9 b9 0 0.5
x10 d10 g10 0 b10 sky130_fd_pr__nfet_01v8_lvt w=5.9456 l=0.1643
vd10 d10 0 0.9
vg10 g10 0 1.8
vb10 b10 0 0.5
x11 d11 g11 0 b11 sky130_fd_pr__nfet_01v8_lvt w=26.4575 l=0.1643
vd11 d11 0 0.9
vg11 g11 0 1.8
vb11 b11 0 0.5
x12 d12 g12 0 b12 sky130_fd_pr__nfet_01v8_lvt w=0.4806 l=0.2121
vd12 d12 0 0.9
vg12 g12 0 1.8
vb12 b12 0 0.5
x13 d13 g13 0 b13 sky130_fd_pr__nfet_01v8_lvt w=0.5933 l=0.2121
vd13 d13 0 0.9
vg13 g13 0 1.8
vb13 b13 0 0.5
x14 d14 g14 0 b14 sky130_fd_pr__nfet_01v8_lvt w=0.7332 l=0.2121
vd14 d14 0 0.9
vg14 g14 0 1.8
vb14 b14 0 0.5
x15 d15 g15 0 b15 sky130_fd_pr__nfet_01v8_lvt w=0.9165 l=0.2121
vd15 d15 0 0.9
vg15 g15 0 1.8
vb15 b15 0 0.5
x16 d16 g16 0 b16 sky130_fd_pr__nfet_01v8_lvt w=1.2845 l=0.2121
vd16 d16 0 0.9
vg16 g16 0 1.8
vb16 b16 0 0.5
x17 d17 g17 0 b17 sky130_fd_pr__nfet_01v8_lvt w=2.2249 l=0.2121
vd17 d17 0 0.9
vg17 g17 0 1.8
vb17 b17 0 0.5
x18 d18 g18 0 b18 sky130_fd_pr__nfet_01v8_lvt w=3.005 l=0.2121
vd18 d18 0 0.9
vg18 g18 0 1.8
vb18 b18 0 0.5
x19 d19 g19 0 b19 sky130_fd_pr__nfet_01v8_lvt w=3.8794 l=0.2121
vd19 d19 0 0.9
vg19 g19 0 1.8
vb19 b19 0 0.5
x20 d20 g20 0 b20 sky130_fd_pr__nfet_01v8_lvt w=5.0249 l=0.2121
vd20 d20 0 0.9
vg20 g20 0 1.8
vb20 b20 0 0.5
x21 d21 g21 0 b21 sky130_fd_pr__nfet_01v8_lvt w=5.9456 l=0.2121
vd21 d21 0 0.9
vg21 g21 0 1.8
vb21 b21 0 0.5
x22 d22 g22 0 b22 sky130_fd_pr__nfet_01v8_lvt w=26.4575 l=0.2121
vd22 d22 0 0.9
vg22 g22 0 1.8
vb22 b22 0 0.5
x23 d23 g23 0 b23 sky130_fd_pr__nfet_01v8_lvt w=0.4806 l=0.3536
vd23 d23 0 0.9
vg23 g23 0 1.8
vb23 b23 0 0.5
x24 d24 g24 0 b24 sky130_fd_pr__nfet_01v8_lvt w=0.5933 l=0.3536
vd24 d24 0 0.9
vg24 g24 0 1.8
vb24 b24 0 0.5
x25 d25 g25 0 b25 sky130_fd_pr__nfet_01v8_lvt w=0.7332 l=0.3536
vd25 d25 0 0.9
vg25 g25 0 1.8
vb25 b25 0 0.5
x26 d26 g26 0 b26 sky130_fd_pr__nfet_01v8_lvt w=0.9165 l=0.3536
vd26 d26 0 0.9
vg26 g26 0 1.8
vb26 b26 0 0.5
x27 d27 g27 0 b27 sky130_fd_pr__nfet_01v8_lvt w=1.2845 l=0.3536
vd27 d27 0 0.9
vg27 g27 0 1.8
vb27 b27 0 0.5
x28 d28 g28 0 b28 sky130_fd_pr__nfet_01v8_lvt w=2.2249 l=0.3536
vd28 d28 0 0.9
vg28 g28 0 1.8
vb28 b28 0 0.5
x29 d29 g29 0 b29 sky130_fd_pr__nfet_01v8_lvt w=3.005 l=0.3536
vd29 d29 0 0.9
vg29 g29 0 1.8
vb29 b29 0 0.5
x30 d30 g30 0 b30 sky130_fd_pr__nfet_01v8_lvt w=3.8794 l=0.3536
vd30 d30 0 0.9
vg30 g30 0 1.8
vb30 b30 0 0.5
x31 d31 g31 0 b31 sky130_fd_pr__nfet_01v8_lvt w=5.0249 l=0.3536
vd31 d31 0 0.9
vg31 g31 0 1.8
vb31 b31 0 0.5
x32 d32 g32 0 b32 sky130_fd_pr__nfet_01v8_lvt w=5.9456 l=0.3536
vd32 d32 0 0.9
vg32 g32 0 1.8
vb32 b32 0 0.5
x33 d33 g33 0 b33 sky130_fd_pr__nfet_01v8_lvt w=26.4575 l=0.3536
vd33 d33 0 0.9
vg33 g33 0 1.8
vb33 b33 0 0.5
x34 d34 g34 0 b34 sky130_fd_pr__nfet_01v8_lvt w=0.4806 l=0.7071
vd34 d34 0 0.9
vg34 g34 0 1.8
vb34 b34 0 0.5
x35 d35 g35 0 b35 sky130_fd_pr__nfet_01v8_lvt w=0.5933 l=0.7071
vd35 d35 0 0.9
vg35 g35 0 1.8
vb35 b35 0 0.5
x36 d36 g36 0 b36 sky130_fd_pr__nfet_01v8_lvt w=0.7332 l=0.7071
vd36 d36 0 0.9
vg36 g36 0 1.8
vb36 b36 0 0.5
x37 d37 g37 0 b37 sky130_fd_pr__nfet_01v8_lvt w=0.9165 l=0.7071
vd37 d37 0 0.9
vg37 g37 0 1.8
vb37 b37 0 0.5
x38 d38 g38 0 b38 sky130_fd_pr__nfet_01v8_lvt w=1.2845 l=0.7071
vd38 d38 0 0.9
vg38 g38 0 1.8
vb38 b38 0 0.5
x39 d39 g39 0 b39 sky130_fd_pr__nfet_01v8_lvt w=2.2249 l=0.7071
vd39 d39 0 0.9
vg39 g39 0 1.8
vb39 b39 0 0.5
x40 d40 g40 0 b40 sky130_fd_pr__nfet_01v8_lvt w=3.005 l=0.7071
vd40 d40 0 0.9
vg40 g40 0 1.8
vb40 b40 0 0.5
x41 d41 g41 0 b41 sky130_fd_pr__nfet_01v8_lvt w=3.8794 l=0.7071
vd41 d41 0 0.9
vg41 g41 0 1.8
vb41 b41 0 0.5
x42 d42 g42 0 b42 sky130_fd_pr__nfet_01v8_lvt w=5.0249 l=0.7071
vd42 d42 0 0.9
vg42 g42 0 1.8
vb42 b42 0 0.5
x43 d43 g43 0 b43 sky130_fd_pr__nfet_01v8_lvt w=5.9456 l=0.7071
vd43 d43 0 0.9
vg43 g43 0 1.8
vb43 b43 0 0.5
x44 d44 g44 0 b44 sky130_fd_pr__nfet_01v8_lvt w=26.4575 l=0.7071
vd44 d44 0 0.9
vg44 g44 0 1.8
vb44 b44 0 0.5
x45 d45 g45 0 b45 sky130_fd_pr__nfet_01v8_lvt w=0.4806 l=1.4142
vd45 d45 0 0.9
vg45 g45 0 1.8
vb45 b45 0 0.5
x46 d46 g46 0 b46 sky130_fd_pr__nfet_01v8_lvt w=0.5933 l=1.4142
vd46 d46 0 0.9
vg46 g46 0 1.8
vb46 b46 0 0.5
x47 d47 g47 0 b47 sky130_fd_pr__nfet_01v8_lvt w=0.7332 l=1.4142
vd47 d47 0 0.9
vg47 g47 0 1.8
vb47 b47 0 0.5
x48 d48 g48 0 b48 sky130_fd_pr__nfet_01v8_lvt w=0.9165 l=1.4142
vd48 d48 0 0.9
vg48 g48 0 1.8
vb48 b48 0 0.5
x49 d49 g49 0 b49 sky130_fd_pr__nfet_01v8_lvt w=1.2845 l=1.4142
vd49 d49 0 0.9
vg49 g49 0 1.8
vb49 b49 0 0.5
x50 d50 g50 0 b50 sky130_fd_pr__nfet_01v8_lvt w=2.2249 l=1.4142
vd50 d50 0 0.9
vg50 g50 0 1.8
vb50 b50 0 0.5
x51 d51 g51 0 b51 sky130_fd_pr__nfet_01v8_lvt w=3.005 l=1.4142
vd51 d51 0 0.9
vg51 g51 0 1.8
vb51 b51 0 0.5
x52 d52 g52 0 b52 sky130_fd_pr__nfet_01v8_lvt w=3.8794 l=1.4142
vd52 d52 0 0.9
vg52 g52 0 1.8
vb52 b52 0 0.5
x53 d53 g53 0 b53 sky130_fd_pr__nfet_01v8_lvt w=5.0249 l=1.4142
vd53 d53 0 0.9
vg53 g53 0 1.8
vb53 b53 0 0.5
x54 d54 g54 0 b54 sky130_fd_pr__nfet_01v8_lvt w=5.9456 l=1.4142
vd54 d54 0 0.9
vg54 g54 0 1.8
vb54 b54 0 0.5
x55 d55 g55 0 b55 sky130_fd_pr__nfet_01v8_lvt w=26.4575 l=1.4142
vd55 d55 0 0.9
vg55 g55 0 1.8
vb55 b55 0 0.5
x56 d56 g56 0 b56 sky130_fd_pr__nfet_01v8_lvt w=0.4806 l=2.8284
vd56 d56 0 0.9
vg56 g56 0 1.8
vb56 b56 0 0.5
x57 d57 g57 0 b57 sky130_fd_pr__nfet_01v8_lvt w=0.5933 l=2.8284
vd57 d57 0 0.9
vg57 g57 0 1.8
vb57 b57 0 0.5
x58 d58 g58 0 b58 sky130_fd_pr__nfet_01v8_lvt w=0.7332 l=2.8284
vd58 d58 0 0.9
vg58 g58 0 1.8
vb58 b58 0 0.5
x59 d59 g59 0 b59 sky130_fd_pr__nfet_01v8_lvt w=0.9165 l=2.8284
vd59 d59 0 0.9
vg59 g59 0 1.8
vb59 b59 0 0.5
x60 d60 g60 0 b60 sky130_fd_pr__nfet_01v8_lvt w=1.2845 l=2.8284
vd60 d60 0 0.9
vg60 g60 0 1.8
vb60 b60 0 0.5
x61 d61 g61 0 b61 sky130_fd_pr__nfet_01v8_lvt w=2.2249 l=2.8284
vd61 d61 0 0.9
vg61 g61 0 1.8
vb61 b61 0 0.5
x62 d62 g62 0 b62 sky130_fd_pr__nfet_01v8_lvt w=3.005 l=2.8284
vd62 d62 0 0.9
vg62 g62 0 1.8
vb62 b62 0 0.5
x63 d63 g63 0 b63 sky130_fd_pr__nfet_01v8_lvt w=3.8794 l=2.8284
vd63 d63 0 0.9
vg63 g63 0 1.8
vb63 b63 0 0.5
x64 d64 g64 0 b64 sky130_fd_pr__nfet_01v8_lvt w=5.0249 l=2.8284
vd64 d64 0 0.9
vg64 g64 0 1.8
vb64 b64 0 0.5
x65 d65 g65 0 b65 sky130_fd_pr__nfet_01v8_lvt w=5.9456 l=2.8284
vd65 d65 0 0.9
vg65 g65 0 1.8
vb65 b65 0 0.5
x66 d66 g66 0 b66 sky130_fd_pr__nfet_01v8_lvt w=26.4575 l=2.8284
vd66 d66 0 0.9
vg66 g66 0 1.8
vb66 b66 0 0.5
x67 d67 g67 0 b67 sky130_fd_pr__nfet_01v8_lvt w=0.4806 l=5.6569
vd67 d67 0 0.9
vg67 g67 0 1.8
vb67 b67 0 0.5
x68 d68 g68 0 b68 sky130_fd_pr__nfet_01v8_lvt w=0.5933 l=5.6569
vd68 d68 0 0.9
vg68 g68 0 1.8
vb68 b68 0 0.5
x69 d69 g69 0 b69 sky130_fd_pr__nfet_01v8_lvt w=0.7332 l=5.6569
vd69 d69 0 0.9
vg69 g69 0 1.8
vb69 b69 0 0.5
x70 d70 g70 0 b70 sky130_fd_pr__nfet_01v8_lvt w=0.9165 l=5.6569
vd70 d70 0 0.9
vg70 g70 0 1.8
vb70 b70 0 0.5
x71 d71 g71 0 b71 sky130_fd_pr__nfet_01v8_lvt w=1.2845 l=5.6569
vd71 d71 0 0.9
vg71 g71 0 1.8
vb71 b71 0 0.5
x72 d72 g72 0 b72 sky130_fd_pr__nfet_01v8_lvt w=2.2249 l=5.6569
vd72 d72 0 0.9
vg72 g72 0 1.8
vb72 b72 0 0.5
x73 d73 g73 0 b73 sky130_fd_pr__nfet_01v8_lvt w=3.005 l=5.6569
vd73 d73 0 0.9
vg73 g73 0 1.8
vb73 b73 0 0.5
x74 d74 g74 0 b74 sky130_fd_pr__nfet_01v8_lvt w=3.8794 l=5.6569
vd74 d74 0 0.9
vg74 g74 0 1.8
vb74 b74 0 0.5
x75 d75 g75 0 b75 sky130_fd_pr__nfet_01v8_lvt w=5.0249 l=5.6569
vd75 d75 0 0.9
vg75 g75 0 1.8
vb75 b75 0 0.5
x76 d76 g76 0 b76 sky130_fd_pr__nfet_01v8_lvt w=5.9456 l=5.6569
vd76 d76 0 0.9
vg76 g76 0 1.8
vb76 b76 0 0.5
x77 d77 g77 0 b77 sky130_fd_pr__nfet_01v8_lvt w=26.4575 l=5.6569
vd77 d77 0 0.9
vg77 g77 0 1.8
vb77 b77 0 0.5
x78 d78 g78 0 b78 sky130_fd_pr__nfet_01v8_lvt w=0.4806 l=28.2843
vd78 d78 0 0.9
vg78 g78 0 1.8
vb78 b78 0 0.5
x79 d79 g79 0 b79 sky130_fd_pr__nfet_01v8_lvt w=0.5933 l=28.2843
vd79 d79 0 0.9
vg79 g79 0 1.8
vb79 b79 0 0.5
x80 d80 g80 0 b80 sky130_fd_pr__nfet_01v8_lvt w=0.7332 l=28.2843
vd80 d80 0 0.9
vg80 g80 0 1.8
vb80 b80 0 0.5
x81 d81 g81 0 b81 sky130_fd_pr__nfet_01v8_lvt w=0.9165 l=28.2843
vd81 d81 0 0.9
vg81 g81 0 1.8
vb81 b81 0 0.5
x82 d82 g82 0 b82 sky130_fd_pr__nfet_01v8_lvt w=1.2845 l=28.2843
vd82 d82 0 0.9
vg82 g82 0 1.8
vb82 b82 0 0.5
x83 d83 g83 0 b83 sky130_fd_pr__nfet_01v8_lvt w=2.2249 l=28.2843
vd83 d83 0 0.9
vg83 g83 0 1.8
vb83 b83 0 0.5
x84 d84 g84 0 b84 sky130_fd_pr__nfet_01v8_lvt w=3.005 l=28.2843
vd84 d84 0 0.9
vg84 g84 0 1.8
vb84 b84 0 0.5
x85 d85 g85 0 b85 sky130_fd_pr__nfet_01v8_lvt w=3.8794 l=28.2843
vd85 d85 0 0.9
vg85 g85 0 1.8
vb85 b85 0 0.5
x86 d86 g86 0 b86 sky130_fd_pr__nfet_01v8_lvt w=5.0249 l=28.2843
vd86 d86 0 0.9
vg86 g86 0 1.8
vb86 b86 0 0.5
x87 d87 g87 0 b87 sky130_fd_pr__nfet_01v8_lvt w=5.9456 l=28.2843
vd87 d87 0 0.9
vg87 g87 0 1.8
vb87 b87 0 0.5
x88 d88 g88 0 b88 sky130_fd_pr__nfet_01v8_lvt w=26.4575 l=28.2843
vd88 d88 0 0.9
vg88 g88 0 1.8
vb88 b88 0 0.5
.op
.end
