* Same corner, geometry and temperature as x7 in pinned_sky130_pfet_01v8_hvt_tt_cold.sp.
* Written while the DC core refused this point; every observable is now held to the oracle
* (docs/bsim4.md, the source and drain junction diodes). What follows records the probe.
* ngspice-47 id = 9.014721213550544e-9 A. Omitting the junction misses by 0.111% (tolerance 1e-3).
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
x7 d g 0 b sky130_fd_pr__pfet_01v8_hvt w=10 l=0.15
vd d 0 -0.9
vg g 0 -0.5
vb b 0 -0.514
.temp -40
* reltol: 2e-4
* observe: @m.x7.msky130_fd_pr__pfet_01v8_hvt[id] @m.x7.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x7.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x7.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x7.msky130_fd_pr__pfet_01v8_hvt[ibs] @m.x7.msky130_fd_pr__pfet_01v8_hvt[ibd] @m.x7.msky130_fd_pr__pfet_01v8_hvt[gbs] @m.x7.msky130_fd_pr__pfet_01v8_hvt[gbd]
.op
.end
