* The pinned sky130 RF n-channel FETs `rf_nfet_01v8_lvt` at the `tt` corner and -40 C:
* the `b` cores the library entry point carries (`..._bM02`, `..._bM02W3p00`, `..._bM02W5p00`,
* `..._bM02W5p00L0p18`, `..._bM02W5p00L0p25` and their `_bM04` counterparts; docs/bsim4.md, the
* external source/drain resistance), the counterpart of `pinned_sky130_rf_nfet_01v8.sp`. The
* instances are the calls of the ten cores at their eighteen sizes, with the cells' multipliers,
* `2` and `4`. The library writes no fixed-size cell of this device with diffusion squares, so
* the cores are taken without squares, at the oracle's fallback contacts; the cards write
* `rsw = rdw` per junction width of a finger and `rgatemod = 3`, whose gate-resistance network
* carries no direct current. The MOSFETs inside the cores are `msky130_fd_pr__rf_nfet_01v8_lvt_bM02`
* and its upper-case counterparts in the other cores, which the oracle prints in lower case, as
* the observe line has them. The biases cycle over the cells: linear and saturation bias, mid
* overdrive, reverse and forward body bias, the off state and subthreshold; the first core is
* then taken at all seven, and at `m = 1`. At -40 C the forward body bias is 0.5 V, where the body junctions conduct: the junction currents and conductances are held beside the channel quantities.
* Channel current and conductances use the
* docs/models.md tolerance and floors. The deck needs `CAPSAICIN_PDK_SKY130` and is skipped
* without it.
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp -40
* observe: @m.x1.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vth] @m.x1.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vgsteff] @m.x1.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdsat] @m.x1.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdseff] @m.x1.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[isub] @m.x1.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[id] @m.x1.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gm] @m.x1.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gds] @m.x1.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gmbs] @m.x1.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibs] @m.x1.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibd] @m.x1.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbs] @m.x1.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbd] @m.x2.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vth] @m.x2.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vgsteff] @m.x2.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdsat] @m.x2.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdseff] @m.x2.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[isub] @m.x2.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[id] @m.x2.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gm] @m.x2.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gds] @m.x2.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gmbs] @m.x2.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibs] @m.x2.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibd] @m.x2.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbs] @m.x2.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbd] @m.x3.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vth] @m.x3.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vgsteff] @m.x3.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdsat] @m.x3.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdseff] @m.x3.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[isub] @m.x3.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[id] @m.x3.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gm] @m.x3.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gds] @m.x3.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gmbs] @m.x3.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibs] @m.x3.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibd] @m.x3.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbs] @m.x3.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbd] @m.x4.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[vth] @m.x4.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[vgsteff] @m.x4.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[vdsat] @m.x4.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[vdseff] @m.x4.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[isub] @m.x4.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[id] @m.x4.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[gm] @m.x4.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[gds] @m.x4.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[gmbs] @m.x4.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[ibs] @m.x4.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[ibd] @m.x4.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[gbs] @m.x4.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[gbd] @m.x5.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[vth] @m.x5.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[vgsteff] @m.x5.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[vdsat] @m.x5.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[vdseff] @m.x5.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[isub] @m.x5.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[id] @m.x5.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[gm] @m.x5.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[gds] @m.x5.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[gmbs] @m.x5.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[ibs] @m.x5.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[ibd] @m.x5.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[gbs] @m.x5.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[gbd] @m.x6.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[vth] @m.x6.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[vgsteff] @m.x6.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[vdsat] @m.x6.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[vdseff] @m.x6.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[isub] @m.x6.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[id] @m.x6.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[gm] @m.x6.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[gds] @m.x6.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[gmbs] @m.x6.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[ibs] @m.x6.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[ibd] @m.x6.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[gbs] @m.x6.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w3p00[gbd] @m.x7.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[vth] @m.x7.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[vgsteff] @m.x7.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[vdsat] @m.x7.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[vdseff] @m.x7.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[isub] @m.x7.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[id] @m.x7.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[gm] @m.x7.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[gds] @m.x7.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[gmbs] @m.x7.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[ibs] @m.x7.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[ibd] @m.x7.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[gbs] @m.x7.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[gbd] @m.x8.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[vth] @m.x8.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[vgsteff] @m.x8.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[vdsat] @m.x8.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[vdseff] @m.x8.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[isub] @m.x8.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[id] @m.x8.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[gm] @m.x8.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[gds] @m.x8.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[gmbs] @m.x8.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[ibs] @m.x8.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[ibd] @m.x8.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[gbs] @m.x8.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[gbd] @m.x9.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[vth] @m.x9.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[vgsteff] @m.x9.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[vdsat] @m.x9.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[vdseff] @m.x9.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[isub] @m.x9.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[id] @m.x9.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[gm] @m.x9.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[gds] @m.x9.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[gmbs] @m.x9.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[ibs] @m.x9.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[ibd] @m.x9.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[gbs] @m.x9.msky130_fd_pr__rf_nfet_01v8_lvt_bm04[gbd] @m.x10.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[vth] @m.x10.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[vgsteff] @m.x10.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[vdsat] @m.x10.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[vdseff] @m.x10.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[isub] @m.x10.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[id] @m.x10.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[gm] @m.x10.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[gds] @m.x10.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[gmbs] @m.x10.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[ibs] @m.x10.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[ibd] @m.x10.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[gbs] @m.x10.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[gbd] @m.x11.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[vth] @m.x11.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[vgsteff] @m.x11.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[vdsat] @m.x11.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[vdseff] @m.x11.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[isub] @m.x11.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[id] @m.x11.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[gm] @m.x11.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[gds] @m.x11.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[gmbs] @m.x11.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[ibs] @m.x11.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[ibd] @m.x11.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[gbs] @m.x11.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[gbd] @m.x12.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[vth] @m.x12.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[vgsteff] @m.x12.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[vdsat] @m.x12.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[vdseff] @m.x12.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[isub] @m.x12.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[id] @m.x12.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[gm] @m.x12.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[gds] @m.x12.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[gmbs] @m.x12.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[ibs] @m.x12.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[ibd] @m.x12.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[gbs] @m.x12.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w3p00[gbd] @m.x13.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00[vth] @m.x13.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00[vgsteff] @m.x13.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00[vdsat] @m.x13.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00[vdseff] @m.x13.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00[isub] @m.x13.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00[id] @m.x13.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00[gm] @m.x13.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00[gds] @m.x13.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00[gmbs] @m.x13.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00[ibs] @m.x13.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00[ibd] @m.x13.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00[gbs] @m.x13.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00[gbd] @m.x14.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p18[vth] @m.x14.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p18[vgsteff] @m.x14.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p18[vdsat] @m.x14.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p18[vdseff] @m.x14.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p18[isub] @m.x14.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p18[id] @m.x14.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p18[gm] @m.x14.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p18[gds] @m.x14.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p18[gmbs] @m.x14.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p18[ibs] @m.x14.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p18[ibd] @m.x14.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p18[gbs] @m.x14.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p18[gbd] @m.x15.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p25[vth] @m.x15.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p25[vgsteff] @m.x15.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p25[vdsat] @m.x15.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p25[vdseff] @m.x15.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p25[isub] @m.x15.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p25[id] @m.x15.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p25[gm] @m.x15.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p25[gds] @m.x15.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p25[gmbs] @m.x15.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p25[ibs] @m.x15.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p25[ibd] @m.x15.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p25[gbs] @m.x15.msky130_fd_pr__rf_nfet_01v8_lvt_bm02w5p00l0p25[gbd] @m.x16.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00[vth] @m.x16.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00[vgsteff] @m.x16.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00[vdsat] @m.x16.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00[vdseff] @m.x16.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00[isub] @m.x16.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00[id] @m.x16.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00[gm] @m.x16.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00[gds] @m.x16.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00[gmbs] @m.x16.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00[ibs] @m.x16.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00[ibd] @m.x16.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00[gbs] @m.x16.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00[gbd] @m.x17.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p18[vth] @m.x17.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p18[vgsteff] @m.x17.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p18[vdsat] @m.x17.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p18[vdseff] @m.x17.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p18[isub] @m.x17.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p18[id] @m.x17.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p18[gm] @m.x17.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p18[gds] @m.x17.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p18[gmbs] @m.x17.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p18[ibs] @m.x17.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p18[ibd] @m.x17.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p18[gbs] @m.x17.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p18[gbd] @m.x18.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p25[vth] @m.x18.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p25[vgsteff] @m.x18.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p25[vdsat] @m.x18.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p25[vdseff] @m.x18.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p25[isub] @m.x18.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p25[id] @m.x18.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p25[gm] @m.x18.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p25[gds] @m.x18.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p25[gmbs] @m.x18.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p25[ibs] @m.x18.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p25[ibd] @m.x18.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p25[gbs] @m.x18.msky130_fd_pr__rf_nfet_01v8_lvt_bm04w5p00l0p25[gbd] @m.x19.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vth] @m.x19.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vgsteff] @m.x19.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdsat] @m.x19.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdseff] @m.x19.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[isub] @m.x19.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[id] @m.x19.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gm] @m.x19.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gds] @m.x19.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gmbs] @m.x19.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibs] @m.x19.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibd] @m.x19.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbs] @m.x19.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbd] @m.x20.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vth] @m.x20.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vgsteff] @m.x20.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdsat] @m.x20.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdseff] @m.x20.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[isub] @m.x20.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[id] @m.x20.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gm] @m.x20.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gds] @m.x20.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gmbs] @m.x20.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibs] @m.x20.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibd] @m.x20.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbs] @m.x20.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbd] @m.x21.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vth] @m.x21.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vgsteff] @m.x21.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdsat] @m.x21.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdseff] @m.x21.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[isub] @m.x21.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[id] @m.x21.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gm] @m.x21.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gds] @m.x21.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gmbs] @m.x21.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibs] @m.x21.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibd] @m.x21.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbs] @m.x21.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbd] @m.x22.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vth] @m.x22.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vgsteff] @m.x22.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdsat] @m.x22.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdseff] @m.x22.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[isub] @m.x22.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[id] @m.x22.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gm] @m.x22.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gds] @m.x22.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gmbs] @m.x22.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibs] @m.x22.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibd] @m.x22.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbs] @m.x22.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbd] @m.x23.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vth] @m.x23.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vgsteff] @m.x23.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdsat] @m.x23.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdseff] @m.x23.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[isub] @m.x23.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[id] @m.x23.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gm] @m.x23.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gds] @m.x23.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gmbs] @m.x23.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibs] @m.x23.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibd] @m.x23.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbs] @m.x23.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbd] @m.x24.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vth] @m.x24.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vgsteff] @m.x24.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdsat] @m.x24.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdseff] @m.x24.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[isub] @m.x24.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[id] @m.x24.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gm] @m.x24.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gds] @m.x24.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gmbs] @m.x24.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibs] @m.x24.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibd] @m.x24.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbs] @m.x24.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbd] @m.x25.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vth] @m.x25.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vgsteff] @m.x25.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdsat] @m.x25.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdseff] @m.x25.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[isub] @m.x25.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[id] @m.x25.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gm] @m.x25.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gds] @m.x25.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gmbs] @m.x25.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibs] @m.x25.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibd] @m.x25.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbs] @m.x25.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbd] @m.x26.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vth] @m.x26.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vgsteff] @m.x26.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdsat] @m.x26.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[vdseff] @m.x26.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[isub] @m.x26.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[id] @m.x26.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gm] @m.x26.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gds] @m.x26.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gmbs] @m.x26.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibs] @m.x26.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[ibd] @m.x26.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbs] @m.x26.msky130_fd_pr__rf_nfet_01v8_lvt_bm02[gbd]
* reltol: 1e-3
x1 d1 g1 0 b1 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
v1d d1 0 0.05
v1g g1 0 1.80
v1b b1 0 0.0
x2 d2 g2 0 b2 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.18 m=2
v2d d2 0 1.80
v2g g2 0 1.80
v2b b2 0 0.0
x3 d3 g3 0 b3 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.25 m=2
v3d d3 0 1.80
v3g g3 0 0.90
v3b b3 0 0.0
x4 d4 g4 0 b4 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.15 m=2
v4d d4 0 1.80
v4g g4 0 1.80
v4b b4 0 -0.90
x5 d5 g5 0 b5 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.18 m=2
v5d d5 0 0.90
v5g g5 0 1.80
v5b b5 0 0.5
x6 d6 g6 0 b6 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00 w=3.00 l=0.25 m=2
v6d d6 0 1.80
v6g g6 0 0.0
v6b b6 0 0.0
x7 d7 g7 0 b7 sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.15 m=4
v7d d7 0 1.80
v7g g7 0 0.50
v7b b7 0 0.0
x8 d8 g8 0 b8 sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.18 m=4
v8d d8 0 0.05
v8g g8 0 1.80
v8b b8 0 0.0
x9 d9 g9 0 b9 sky130_fd_pr__rf_nfet_01v8_lvt_bM04 w=1.65 l=0.25 m=4
v9d d9 0 1.80
v9g g9 0 1.80
v9b b9 0 0.0
x10 d10 g10 0 b10 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.15 m=4
v10d d10 0 1.80
v10g g10 0 0.90
v10b b10 0 0.0
x11 d11 g11 0 b11 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.18 m=4
v11d d11 0 1.80
v11g g11 0 1.80
v11b b11 0 -0.90
x12 d12 g12 0 b12 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00 w=3.00 l=0.25 m=4
v12d d12 0 0.90
v12g g12 0 1.80
v12b b12 0 0.5
x13 d13 g13 0 b13 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00 l=0.15 m=2
v13d d13 0 1.80
v13g g13 0 0.0
v13b b13 0 0.0
x14 d14 g14 0 b14 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18 m=2
v14d d14 0 1.80
v14g g14 0 0.50
v14b b14 0 0.0
x15 d15 g15 0 b15 sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25 m=2
v15d d15 0 0.05
v15g g15 0 1.80
v15b b15 0 0.0
x16 d16 g16 0 b16 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00 l=0.15 m=4
v16d d16 0 1.80
v16g g16 0 1.80
v16b b16 0 0.0
x17 d17 g17 0 b17 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18 m=4
v17d d17 0 1.80
v17g g17 0 0.90
v17b b17 0 0.0
x18 d18 g18 0 b18 sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25 m=4
v18d d18 0 1.80
v18g g18 0 1.80
v18b b18 0 -0.90
x19 d19 g19 0 b19 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
v19d d19 0 0.05
v19g g19 0 1.80
v19b b19 0 0.0
x20 d20 g20 0 b20 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
v20d d20 0 1.80
v20g g20 0 1.80
v20b b20 0 0.0
x21 d21 g21 0 b21 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
v21d d21 0 1.80
v21g g21 0 0.90
v21b b21 0 0.0
x22 d22 g22 0 b22 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
v22d d22 0 1.80
v22g g22 0 1.80
v22b b22 0 -0.90
x23 d23 g23 0 b23 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
v23d d23 0 0.90
v23g g23 0 1.80
v23b b23 0 0.5
x24 d24 g24 0 b24 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
v24d d24 0 1.80
v24g g24 0 0.0
v24b b24 0 0.0
x25 d25 g25 0 b25 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15 m=2
v25d d25 0 1.80
v25g g25 0 0.50
v25b b25 0 0.0
x26 d26 g26 0 b26 sky130_fd_pr__rf_nfet_01v8_lvt_bM02 w=1.65 l=0.15
v26d d26 0 1.80
v26g g26 0 1.80
v26b b26 0 0.0
.op
.end
