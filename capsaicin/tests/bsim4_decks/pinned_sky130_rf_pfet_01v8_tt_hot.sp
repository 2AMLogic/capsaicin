* The pinned sky130 RF p-channel FETs `rf_pfet_01v8` at the `tt` corner and 125 C: the instances of `pinned_sky130_rf_pfet_01v8.sp` at another temperature, 95 C above the `tnom` of 30 C of the card.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin and
* evaluates the bin's expressions and geometry terms. Channel current and conductances use
* the docs/models.md tolerance and floors.
* The forward body bias of x5, x12 and x23 is -0.5 V, where the junction carries 0.29 uA on x5 and
* 0.47 uA on x12. The junction currents and conductances are held beside the channel quantities.
* observe: @m.x1.msky130_fd_pr__rf_pfet_01v8_bm02[vth] @m.x1.msky130_fd_pr__rf_pfet_01v8_bm02[vgsteff] @m.x1.msky130_fd_pr__rf_pfet_01v8_bm02[vdsat] @m.x1.msky130_fd_pr__rf_pfet_01v8_bm02[vdseff] @m.x1.msky130_fd_pr__rf_pfet_01v8_bm02[isub] @m.x1.msky130_fd_pr__rf_pfet_01v8_bm02[id] @m.x1.msky130_fd_pr__rf_pfet_01v8_bm02[gm] @m.x1.msky130_fd_pr__rf_pfet_01v8_bm02[gds] @m.x1.msky130_fd_pr__rf_pfet_01v8_bm02[gmbs] @m.x1.msky130_fd_pr__rf_pfet_01v8_bm02[ibs] @m.x1.msky130_fd_pr__rf_pfet_01v8_bm02[ibd] @m.x1.msky130_fd_pr__rf_pfet_01v8_bm02[gbs] @m.x1.msky130_fd_pr__rf_pfet_01v8_bm02[gbd] @m.x2.msky130_fd_pr__rf_pfet_01v8_bm04[vth] @m.x2.msky130_fd_pr__rf_pfet_01v8_bm04[vgsteff] @m.x2.msky130_fd_pr__rf_pfet_01v8_bm04[vdsat] @m.x2.msky130_fd_pr__rf_pfet_01v8_bm04[vdseff] @m.x2.msky130_fd_pr__rf_pfet_01v8_bm04[isub] @m.x2.msky130_fd_pr__rf_pfet_01v8_bm04[id] @m.x2.msky130_fd_pr__rf_pfet_01v8_bm04[gm] @m.x2.msky130_fd_pr__rf_pfet_01v8_bm04[gds] @m.x2.msky130_fd_pr__rf_pfet_01v8_bm04[gmbs] @m.x2.msky130_fd_pr__rf_pfet_01v8_bm04[ibs] @m.x2.msky130_fd_pr__rf_pfet_01v8_bm04[ibd] @m.x2.msky130_fd_pr__rf_pfet_01v8_bm04[gbs] @m.x2.msky130_fd_pr__rf_pfet_01v8_bm04[gbd] @m.x3.msky130_fd_pr__rf_pfet_01v8_bm02[vth] @m.x3.msky130_fd_pr__rf_pfet_01v8_bm02[vgsteff] @m.x3.msky130_fd_pr__rf_pfet_01v8_bm02[vdsat] @m.x3.msky130_fd_pr__rf_pfet_01v8_bm02[vdseff] @m.x3.msky130_fd_pr__rf_pfet_01v8_bm02[isub] @m.x3.msky130_fd_pr__rf_pfet_01v8_bm02[id] @m.x3.msky130_fd_pr__rf_pfet_01v8_bm02[gm] @m.x3.msky130_fd_pr__rf_pfet_01v8_bm02[gds] @m.x3.msky130_fd_pr__rf_pfet_01v8_bm02[gmbs] @m.x3.msky130_fd_pr__rf_pfet_01v8_bm02[ibs] @m.x3.msky130_fd_pr__rf_pfet_01v8_bm02[ibd] @m.x3.msky130_fd_pr__rf_pfet_01v8_bm02[gbs] @m.x3.msky130_fd_pr__rf_pfet_01v8_bm02[gbd] @m.x4.msky130_fd_pr__rf_pfet_01v8_bm04[vth] @m.x4.msky130_fd_pr__rf_pfet_01v8_bm04[vgsteff] @m.x4.msky130_fd_pr__rf_pfet_01v8_bm04[vdsat] @m.x4.msky130_fd_pr__rf_pfet_01v8_bm04[vdseff] @m.x4.msky130_fd_pr__rf_pfet_01v8_bm04[isub] @m.x4.msky130_fd_pr__rf_pfet_01v8_bm04[id] @m.x4.msky130_fd_pr__rf_pfet_01v8_bm04[gm] @m.x4.msky130_fd_pr__rf_pfet_01v8_bm04[gds] @m.x4.msky130_fd_pr__rf_pfet_01v8_bm04[gmbs] @m.x4.msky130_fd_pr__rf_pfet_01v8_bm04[ibs] @m.x4.msky130_fd_pr__rf_pfet_01v8_bm04[ibd] @m.x4.msky130_fd_pr__rf_pfet_01v8_bm04[gbs] @m.x4.msky130_fd_pr__rf_pfet_01v8_bm04[gbd] @m.x5.msky130_fd_pr__rf_pfet_01v8_bm02[vth] @m.x5.msky130_fd_pr__rf_pfet_01v8_bm02[vgsteff] @m.x5.msky130_fd_pr__rf_pfet_01v8_bm02[vdsat] @m.x5.msky130_fd_pr__rf_pfet_01v8_bm02[vdseff] @m.x5.msky130_fd_pr__rf_pfet_01v8_bm02[isub] @m.x5.msky130_fd_pr__rf_pfet_01v8_bm02[id] @m.x5.msky130_fd_pr__rf_pfet_01v8_bm02[gm] @m.x5.msky130_fd_pr__rf_pfet_01v8_bm02[gds] @m.x5.msky130_fd_pr__rf_pfet_01v8_bm02[gmbs] @m.x5.msky130_fd_pr__rf_pfet_01v8_bm02[ibs] @m.x5.msky130_fd_pr__rf_pfet_01v8_bm02[ibd] @m.x5.msky130_fd_pr__rf_pfet_01v8_bm02[gbs] @m.x5.msky130_fd_pr__rf_pfet_01v8_bm02[gbd] @m.x6.msky130_fd_pr__rf_pfet_01v8_bm04[vth] @m.x6.msky130_fd_pr__rf_pfet_01v8_bm04[vgsteff] @m.x6.msky130_fd_pr__rf_pfet_01v8_bm04[vdsat] @m.x6.msky130_fd_pr__rf_pfet_01v8_bm04[vdseff] @m.x6.msky130_fd_pr__rf_pfet_01v8_bm04[isub] @m.x6.msky130_fd_pr__rf_pfet_01v8_bm04[id] @m.x6.msky130_fd_pr__rf_pfet_01v8_bm04[gm] @m.x6.msky130_fd_pr__rf_pfet_01v8_bm04[gds] @m.x6.msky130_fd_pr__rf_pfet_01v8_bm04[gmbs] @m.x6.msky130_fd_pr__rf_pfet_01v8_bm04[ibs] @m.x6.msky130_fd_pr__rf_pfet_01v8_bm04[ibd] @m.x6.msky130_fd_pr__rf_pfet_01v8_bm04[gbs] @m.x6.msky130_fd_pr__rf_pfet_01v8_bm04[gbd] @m.x7.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[vth] @m.x7.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[vgsteff] @m.x7.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[vdsat] @m.x7.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[vdseff] @m.x7.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[isub] @m.x7.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[id] @m.x7.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[gm] @m.x7.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[gds] @m.x7.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[gmbs] @m.x7.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[ibs] @m.x7.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[ibd] @m.x7.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[gbs] @m.x7.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[gbd] @m.x8.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[vth] @m.x8.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[vgsteff] @m.x8.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[vdsat] @m.x8.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[vdseff] @m.x8.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[isub] @m.x8.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[id] @m.x8.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[gm] @m.x8.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[gds] @m.x8.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[gmbs] @m.x8.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[ibs] @m.x8.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[ibd] @m.x8.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[gbs] @m.x8.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[gbd] @m.x9.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[vth] @m.x9.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[vgsteff] @m.x9.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[vdsat] @m.x9.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[vdseff] @m.x9.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[isub] @m.x9.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[id] @m.x9.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[gm] @m.x9.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[gds] @m.x9.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[gmbs] @m.x9.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[ibs] @m.x9.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[ibd] @m.x9.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[gbs] @m.x9.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[gbd] @m.x10.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[vth] @m.x10.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[vgsteff] @m.x10.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[vdsat] @m.x10.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[vdseff] @m.x10.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[isub] @m.x10.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[id] @m.x10.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[gm] @m.x10.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[gds] @m.x10.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[gmbs] @m.x10.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[ibs] @m.x10.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[ibd] @m.x10.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[gbs] @m.x10.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[gbd] @m.x11.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[vth] @m.x11.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[vgsteff] @m.x11.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[vdsat] @m.x11.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[vdseff] @m.x11.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[isub] @m.x11.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[id] @m.x11.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[gm] @m.x11.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[gds] @m.x11.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[gmbs] @m.x11.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[ibs] @m.x11.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[ibd] @m.x11.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[gbs] @m.x11.msky130_fd_pr__rf_pfet_01v8_bm02w3p00[gbd] @m.x12.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[vth] @m.x12.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[vgsteff] @m.x12.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[vdsat] @m.x12.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[vdseff] @m.x12.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[isub] @m.x12.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[id] @m.x12.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[gm] @m.x12.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[gds] @m.x12.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[gmbs] @m.x12.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[ibs] @m.x12.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[ibd] @m.x12.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[gbs] @m.x12.msky130_fd_pr__rf_pfet_01v8_bm04w3p00[gbd] @m.x13.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[vth] @m.x13.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[vgsteff] @m.x13.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[vdsat] @m.x13.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[vdseff] @m.x13.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[isub] @m.x13.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[id] @m.x13.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[gm] @m.x13.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[gds] @m.x13.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[gmbs] @m.x13.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[ibs] @m.x13.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[ibd] @m.x13.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[gbs] @m.x13.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[gbd] @m.x14.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[vth] @m.x14.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[vgsteff] @m.x14.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[vdsat] @m.x14.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[vdseff] @m.x14.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[isub] @m.x14.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[id] @m.x14.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[gm] @m.x14.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[gds] @m.x14.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[gmbs] @m.x14.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[ibs] @m.x14.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[ibd] @m.x14.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[gbs] @m.x14.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[gbd] @m.x15.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[vth] @m.x15.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[vgsteff] @m.x15.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[vdsat] @m.x15.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[vdseff] @m.x15.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[isub] @m.x15.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[id] @m.x15.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[gm] @m.x15.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[gds] @m.x15.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[gmbs] @m.x15.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[ibs] @m.x15.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[ibd] @m.x15.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[gbs] @m.x15.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[gbd] @m.x16.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[vth] @m.x16.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[vgsteff] @m.x16.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[vdsat] @m.x16.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[vdseff] @m.x16.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[isub] @m.x16.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[id] @m.x16.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[gm] @m.x16.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[gds] @m.x16.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[gmbs] @m.x16.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[ibs] @m.x16.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[ibd] @m.x16.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[gbs] @m.x16.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[gbd] @m.x17.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[vth] @m.x17.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[vgsteff] @m.x17.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[vdsat] @m.x17.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[vdseff] @m.x17.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[isub] @m.x17.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[id] @m.x17.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[gm] @m.x17.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[gds] @m.x17.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[gmbs] @m.x17.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[ibs] @m.x17.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[ibd] @m.x17.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[gbs] @m.x17.msky130_fd_pr__rf_pfet_01v8_bm02w5p00[gbd] @m.x18.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[vth] @m.x18.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[vgsteff] @m.x18.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[vdsat] @m.x18.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[vdseff] @m.x18.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[isub] @m.x18.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[id] @m.x18.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[gm] @m.x18.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[gds] @m.x18.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[gmbs] @m.x18.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[ibs] @m.x18.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[ibd] @m.x18.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[gbs] @m.x18.msky130_fd_pr__rf_pfet_01v8_bm04w5p00[gbd] @m.x19.msky130_fd_pr__rf_pfet_01v8_bm02[vth] @m.x19.msky130_fd_pr__rf_pfet_01v8_bm02[vgsteff] @m.x19.msky130_fd_pr__rf_pfet_01v8_bm02[vdsat] @m.x19.msky130_fd_pr__rf_pfet_01v8_bm02[vdseff] @m.x19.msky130_fd_pr__rf_pfet_01v8_bm02[isub] @m.x19.msky130_fd_pr__rf_pfet_01v8_bm02[id] @m.x19.msky130_fd_pr__rf_pfet_01v8_bm02[gm] @m.x19.msky130_fd_pr__rf_pfet_01v8_bm02[gds] @m.x19.msky130_fd_pr__rf_pfet_01v8_bm02[gmbs] @m.x19.msky130_fd_pr__rf_pfet_01v8_bm02[ibs] @m.x19.msky130_fd_pr__rf_pfet_01v8_bm02[ibd] @m.x19.msky130_fd_pr__rf_pfet_01v8_bm02[gbs] @m.x19.msky130_fd_pr__rf_pfet_01v8_bm02[gbd] @m.x20.msky130_fd_pr__rf_pfet_01v8_bm02[vth] @m.x20.msky130_fd_pr__rf_pfet_01v8_bm02[vgsteff] @m.x20.msky130_fd_pr__rf_pfet_01v8_bm02[vdsat] @m.x20.msky130_fd_pr__rf_pfet_01v8_bm02[vdseff] @m.x20.msky130_fd_pr__rf_pfet_01v8_bm02[isub] @m.x20.msky130_fd_pr__rf_pfet_01v8_bm02[id] @m.x20.msky130_fd_pr__rf_pfet_01v8_bm02[gm] @m.x20.msky130_fd_pr__rf_pfet_01v8_bm02[gds] @m.x20.msky130_fd_pr__rf_pfet_01v8_bm02[gmbs] @m.x20.msky130_fd_pr__rf_pfet_01v8_bm02[ibs] @m.x20.msky130_fd_pr__rf_pfet_01v8_bm02[ibd] @m.x20.msky130_fd_pr__rf_pfet_01v8_bm02[gbs] @m.x20.msky130_fd_pr__rf_pfet_01v8_bm02[gbd] @m.x21.msky130_fd_pr__rf_pfet_01v8_bm02[vth] @m.x21.msky130_fd_pr__rf_pfet_01v8_bm02[vgsteff] @m.x21.msky130_fd_pr__rf_pfet_01v8_bm02[vdsat] @m.x21.msky130_fd_pr__rf_pfet_01v8_bm02[vdseff] @m.x21.msky130_fd_pr__rf_pfet_01v8_bm02[isub] @m.x21.msky130_fd_pr__rf_pfet_01v8_bm02[id] @m.x21.msky130_fd_pr__rf_pfet_01v8_bm02[gm] @m.x21.msky130_fd_pr__rf_pfet_01v8_bm02[gds] @m.x21.msky130_fd_pr__rf_pfet_01v8_bm02[gmbs] @m.x21.msky130_fd_pr__rf_pfet_01v8_bm02[ibs] @m.x21.msky130_fd_pr__rf_pfet_01v8_bm02[ibd] @m.x21.msky130_fd_pr__rf_pfet_01v8_bm02[gbs] @m.x21.msky130_fd_pr__rf_pfet_01v8_bm02[gbd] @m.x22.msky130_fd_pr__rf_pfet_01v8_bm02[vth] @m.x22.msky130_fd_pr__rf_pfet_01v8_bm02[vgsteff] @m.x22.msky130_fd_pr__rf_pfet_01v8_bm02[vdsat] @m.x22.msky130_fd_pr__rf_pfet_01v8_bm02[vdseff] @m.x22.msky130_fd_pr__rf_pfet_01v8_bm02[isub] @m.x22.msky130_fd_pr__rf_pfet_01v8_bm02[id] @m.x22.msky130_fd_pr__rf_pfet_01v8_bm02[gm] @m.x22.msky130_fd_pr__rf_pfet_01v8_bm02[gds] @m.x22.msky130_fd_pr__rf_pfet_01v8_bm02[gmbs] @m.x22.msky130_fd_pr__rf_pfet_01v8_bm02[ibs] @m.x22.msky130_fd_pr__rf_pfet_01v8_bm02[ibd] @m.x22.msky130_fd_pr__rf_pfet_01v8_bm02[gbs] @m.x22.msky130_fd_pr__rf_pfet_01v8_bm02[gbd] @m.x23.msky130_fd_pr__rf_pfet_01v8_bm02[vth] @m.x23.msky130_fd_pr__rf_pfet_01v8_bm02[vgsteff] @m.x23.msky130_fd_pr__rf_pfet_01v8_bm02[vdsat] @m.x23.msky130_fd_pr__rf_pfet_01v8_bm02[vdseff] @m.x23.msky130_fd_pr__rf_pfet_01v8_bm02[isub] @m.x23.msky130_fd_pr__rf_pfet_01v8_bm02[id] @m.x23.msky130_fd_pr__rf_pfet_01v8_bm02[gm] @m.x23.msky130_fd_pr__rf_pfet_01v8_bm02[gds] @m.x23.msky130_fd_pr__rf_pfet_01v8_bm02[gmbs] @m.x23.msky130_fd_pr__rf_pfet_01v8_bm02[ibs] @m.x23.msky130_fd_pr__rf_pfet_01v8_bm02[ibd] @m.x23.msky130_fd_pr__rf_pfet_01v8_bm02[gbs] @m.x23.msky130_fd_pr__rf_pfet_01v8_bm02[gbd] @m.x24.msky130_fd_pr__rf_pfet_01v8_bm02[vth] @m.x24.msky130_fd_pr__rf_pfet_01v8_bm02[vgsteff] @m.x24.msky130_fd_pr__rf_pfet_01v8_bm02[vdsat] @m.x24.msky130_fd_pr__rf_pfet_01v8_bm02[vdseff] @m.x24.msky130_fd_pr__rf_pfet_01v8_bm02[isub] @m.x24.msky130_fd_pr__rf_pfet_01v8_bm02[id] @m.x24.msky130_fd_pr__rf_pfet_01v8_bm02[gm] @m.x24.msky130_fd_pr__rf_pfet_01v8_bm02[gds] @m.x24.msky130_fd_pr__rf_pfet_01v8_bm02[gmbs] @m.x24.msky130_fd_pr__rf_pfet_01v8_bm02[ibs] @m.x24.msky130_fd_pr__rf_pfet_01v8_bm02[ibd] @m.x24.msky130_fd_pr__rf_pfet_01v8_bm02[gbs] @m.x24.msky130_fd_pr__rf_pfet_01v8_bm02[gbd] @m.x25.msky130_fd_pr__rf_pfet_01v8_bm02[vth] @m.x25.msky130_fd_pr__rf_pfet_01v8_bm02[vgsteff] @m.x25.msky130_fd_pr__rf_pfet_01v8_bm02[vdsat] @m.x25.msky130_fd_pr__rf_pfet_01v8_bm02[vdseff] @m.x25.msky130_fd_pr__rf_pfet_01v8_bm02[isub] @m.x25.msky130_fd_pr__rf_pfet_01v8_bm02[id] @m.x25.msky130_fd_pr__rf_pfet_01v8_bm02[gm] @m.x25.msky130_fd_pr__rf_pfet_01v8_bm02[gds] @m.x25.msky130_fd_pr__rf_pfet_01v8_bm02[gmbs] @m.x25.msky130_fd_pr__rf_pfet_01v8_bm02[ibs] @m.x25.msky130_fd_pr__rf_pfet_01v8_bm02[ibd] @m.x25.msky130_fd_pr__rf_pfet_01v8_bm02[gbs] @m.x25.msky130_fd_pr__rf_pfet_01v8_bm02[gbd] @m.x26.msky130_fd_pr__rf_pfet_01v8_bm02[vth] @m.x26.msky130_fd_pr__rf_pfet_01v8_bm02[vgsteff] @m.x26.msky130_fd_pr__rf_pfet_01v8_bm02[vdsat] @m.x26.msky130_fd_pr__rf_pfet_01v8_bm02[vdseff] @m.x26.msky130_fd_pr__rf_pfet_01v8_bm02[isub] @m.x26.msky130_fd_pr__rf_pfet_01v8_bm02[id] @m.x26.msky130_fd_pr__rf_pfet_01v8_bm02[gm] @m.x26.msky130_fd_pr__rf_pfet_01v8_bm02[gds] @m.x26.msky130_fd_pr__rf_pfet_01v8_bm02[gmbs] @m.x26.msky130_fd_pr__rf_pfet_01v8_bm02[ibs] @m.x26.msky130_fd_pr__rf_pfet_01v8_bm02[ibd] @m.x26.msky130_fd_pr__rf_pfet_01v8_bm02[gbs] @m.x26.msky130_fd_pr__rf_pfet_01v8_bm02[gbd] @m.x27.msky130_fd_pr__rf_pfet_01v8_bm02[vth] @m.x27.msky130_fd_pr__rf_pfet_01v8_bm02[vgsteff] @m.x27.msky130_fd_pr__rf_pfet_01v8_bm02[vdsat] @m.x27.msky130_fd_pr__rf_pfet_01v8_bm02[vdseff] @m.x27.msky130_fd_pr__rf_pfet_01v8_bm02[isub] @m.x27.msky130_fd_pr__rf_pfet_01v8_bm02[id] @m.x27.msky130_fd_pr__rf_pfet_01v8_bm02[gm] @m.x27.msky130_fd_pr__rf_pfet_01v8_bm02[gds] @m.x27.msky130_fd_pr__rf_pfet_01v8_bm02[gmbs] @m.x27.msky130_fd_pr__rf_pfet_01v8_bm02[ibs] @m.x27.msky130_fd_pr__rf_pfet_01v8_bm02[ibd] @m.x27.msky130_fd_pr__rf_pfet_01v8_bm02[gbs] @m.x27.msky130_fd_pr__rf_pfet_01v8_bm02[gbd] @m.x28.msky130_fd_pr__rf_pfet_01v8_bm02[vth] @m.x28.msky130_fd_pr__rf_pfet_01v8_bm02[vgsteff] @m.x28.msky130_fd_pr__rf_pfet_01v8_bm02[vdsat] @m.x28.msky130_fd_pr__rf_pfet_01v8_bm02[vdseff] @m.x28.msky130_fd_pr__rf_pfet_01v8_bm02[isub] @m.x28.msky130_fd_pr__rf_pfet_01v8_bm02[id] @m.x28.msky130_fd_pr__rf_pfet_01v8_bm02[gm] @m.x28.msky130_fd_pr__rf_pfet_01v8_bm02[gds] @m.x28.msky130_fd_pr__rf_pfet_01v8_bm02[gmbs] @m.x28.msky130_fd_pr__rf_pfet_01v8_bm02[ibs] @m.x28.msky130_fd_pr__rf_pfet_01v8_bm02[ibd] @m.x28.msky130_fd_pr__rf_pfet_01v8_bm02[gbs] @m.x28.msky130_fd_pr__rf_pfet_01v8_bm02[gbd]
* reltol: 1e-3
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 125
x1 d1 g1 0 b1 sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd1 d1 0 -0.05
vg1 g1 0 -1.8
vb1 b1 0 0.0
x2 d2 g2 0 b2 sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00
vd2 d2 0 -1.8
vg2 g2 0 -1.8
vb2 b2 0 0.0
x3 d3 g3 0 b3 sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.18 m=2 nrd=240.00 nrs=120.00
vd3 d3 0 -1.8
vg3 g3 0 -0.9
vb3 b3 0 0.0
x4 d4 g4 0 b4 sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.18 m=4 nrd=240.00 nrs=160.00
vd4 d4 0 -1.8
vg4 g4 0 -1.8
vb4 b4 0 0.9
x5 d5 g5 0 b5 sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.25 m=2 nrd=240.00 nrs=120.00
vd5 d5 0 -0.9
vg5 g5 0 -1.8
vb5 b5 0 -0.5
x6 d6 g6 0 b6 sky130_fd_pr__rf_pfet_01v8_bM04 ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.25 m=4 nrd=240.00 nrs=160.00
vd6 d6 0 -1.8
vg6 g6 0 0.0
vb6 b6 0 0.0
x7 d7 g7 0 b7 sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67
vd7 d7 0 -1.8
vg7 g7 0 -0.5
vb7 b7 0 0.0
x8 d8 g8 0 b8 sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89
vd8 d8 0 -0.05
vg8 g8 0 -1.8
vb8 b8 0 0.0
x9 d9 g9 0 b9 sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.18 m=2 nrd=133.33 nrs=66.67
vd9 d9 0 -1.8
vg9 g9 0 -1.8
vb9 b9 0 0.0
x10 d10 g10 0 b10 sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.18 m=4 nrd=133.33 nrs=88.89
vd10 d10 0 -1.8
vg10 g10 0 -0.9
vb10 b10 0 0.0
x11 d11 g11 0 b11 sky130_fd_pr__rf_pfet_01v8_bM02W3p00 ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.25 m=2 nrd=133.33 nrs=66.67
vd11 d11 0 -1.8
vg11 g11 0 -1.8
vb11 b11 0 0.9
x12 d12 g12 0 b12 sky130_fd_pr__rf_pfet_01v8_bM04W3p00 ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.25 m=4 nrd=133.33 nrs=88.89
vd12 d12 0 -0.9
vg12 g12 0 -1.8
vb12 b12 0 -0.5
x13 d13 g13 0 b13 sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00
vd13 d13 0 -1.8
vg13 g13 0 0.0
vb13 b13 0 0.0
x14 d14 g14 0 b14 sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33
vd14 d14 0 -1.8
vg14 g14 0 -0.5
vb14 b14 0 0.0
x15 d15 g15 0 b15 sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.18 m=2 nrd=80.00 nrs=40.00
vd15 d15 0 -0.05
vg15 g15 0 -1.8
vb15 b15 0 0.0
x16 d16 g16 0 b16 sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.18 m=4 nrd=80.00 nrs=53.33
vd16 d16 0 -1.8
vg16 g16 0 -1.8
vb16 b16 0 0.0
x17 d17 g17 0 b17 sky130_fd_pr__rf_pfet_01v8_bM02W5p00 ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.25 m=2 nrd=80.00 nrs=40.00
vd17 d17 0 -1.8
vg17 g17 0 -0.9
vb17 b17 0 0.0
x18 d18 g18 0 b18 sky130_fd_pr__rf_pfet_01v8_bM04W5p00 ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.25 m=4 nrd=80.00 nrs=53.33
vd18 d18 0 -1.8
vg18 g18 0 -1.8
vb18 b18 0 0.9
x19 d19 g19 0 b19 sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd19 d19 0 -0.05
vg19 g19 0 -1.8
vb19 b19 0 0.0
x20 d20 g20 0 b20 sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd20 d20 0 -1.8
vg20 g20 0 -1.8
vb20 b20 0 0.0
x21 d21 g21 0 b21 sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd21 d21 0 -1.8
vg21 g21 0 -0.9
vb21 b21 0 0.0
x22 d22 g22 0 b22 sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd22 d22 0 -1.8
vg22 g22 0 -1.8
vb22 b22 0 0.9
x23 d23 g23 0 b23 sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd23 d23 0 -0.9
vg23 g23 0 -1.8
vb23 b23 0 -0.5
x24 d24 g24 0 b24 sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd24 d24 0 -1.8
vg24 g24 0 0.0
vb24 b24 0 0.0
x25 d25 g25 0 b25 sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd25 d25 0 -1.8
vg25 g25 0 -0.5
vb25 b25 0 0.0
x26 d26 g26 0 b26 sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2
vd26 d26 0 -0.05
vg26 g26 0 -1.8
vb26 b26 0 0.0
x27 d27 g27 0 b27 sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00
vd27 d27 0 -1.8
vg27 g27 0 -1.8
vb27 b27 0 0.0
x28 d28 g28 0 b28 sky130_fd_pr__rf_pfet_01v8_bM02 ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=1 nrd=240.00 nrs=120.00
vd28 d28 0 -1.8
vg28 g28 0 -1.8
vb28 b28 0 0.0
.op
.end
